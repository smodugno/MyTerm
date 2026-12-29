//! The transfer loop, and folder transfers (FTP_COMMANDER_R1 M1).
//!
//! Transfers run one at a time from the FIFO queue. A folder is one queue item that is *walked lazily*: one folder
//! listing at a time is held, and each regular file in it becomes a file transfer of its own (same temp-file,
//! verification, conflict and cleanup code as a single file), so a tree of any size is never capped by the
//! transfer queue and memory stays bounded by one listing plus the stack of folders still to visit.
//!
//! Rules of the walk: links are never followed (neither a link inside the tree nor a link that replaces a folder
//! while it is walked: every folder is checked to still be the real folder right before it is listed); sockets,
//! devices and pipes are skipped; names that can't exist on the other side are skipped and counted; the walk stops at
//! [`MAX_FOLDER_ENTRIES`] entries or [`MAX_FOLDER_DEPTH`] levels and says so. Empty folders are created. A target
//! folder that already exists is merged into (each file conflict is asked, "apply to all" covers the whole folder);
//! a target that is a file or a link is refused for that folder.
//!
//! A move copies each file, verifies it, commits it and only then removes the source file, and only if it is still
//! the file that was copied. Source folders are removed at the end, deepest first, and only when empty, so anything
//! that failed, was skipped or appeared meanwhile keeps its folder ("moved 41 of 44, 3 left in place").

use super::*;
use std::collections::{BinaryHeap, VecDeque};
use std::future::Future;
use std::pin::Pin;
use std::task::Poll;

/// One queued transfer waiting for the engine, with its priority and a FIFO tiebreaker.
#[derive(Debug)]
struct Queued {
    priority: u8,
    seq: u64,
    t: TransferRequest,
}

impl Ord for Queued {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        // Higher priority first; among equal priorities, earlier submission first.
        self.priority
            .cmp(&other.priority)
            .then_with(|| other.seq.cmp(&self.seq))
    }
}
impl PartialOrd for Queued {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl PartialEq for Queued {
    fn eq(&self, other: &Self) -> bool {
        self.priority == other.priority && self.seq == other.seq
    }
}
impl Eq for Queued {}

/// One transfer future running on the loop's task. Back ends like SFTP are not `Send`, so futures are polled
/// together here instead of being spawned.
struct Running<'a> {
    t: TransferRequest,
    fut: Pin<Box<dyn Future<Output = Result<Done, Stop>> + 'a>>,
}

/// A transfer held while paused: its request and the saved state needed to continue from an offset.
struct PausedReq {
    t: TransferRequest,
    work: Option<Box<Work>>,
}

enum Wake {
    Done(TransferRequest, Result<Done, Stop>),
    Queue(Option<TransferRequest>),
    Answer(Option<Answer>),
    Nothing,
}

/// Polls every running transfer once and returns the first that finished (removing it from `running`).
async fn any_done<'a>(running: &mut Vec<Running<'a>>) -> (TransferRequest, Result<Done, Stop>) {
    std::future::poll_fn(|cx| {
        for i in 0..running.len() {
            if let Poll::Ready(res) = running[i].fut.as_mut().poll(cx) {
                let r = running.swap_remove(i);
                return Poll::Ready((r.t, res));
            }
        }
        Poll::Pending
    })
    .await
}

/// Runs queued transfers until the queue closes (handle dropped or connection ended) and nothing waits for an answer.
pub(super) async fn run<'a, F: RemoteFs>(
    ctx: &Ctx<'a, F>,
    mut queue_rx: mpsc::Receiver<TransferRequest>,
    mut answer_rx: mpsc::Receiver<Answer>,
    ended: &std::cell::Cell<bool>,
) {
    let mut l = Loop {
        ctx: *ctx,
        ended,
        parked: HashMap::new(),
        early: HashMap::new(),
        // Transfers waiting for the engine, highest priority first (FIFO among equal priorities).
        pending: BinaryHeap::new(),
        seq: 0,
        rerun: VecDeque::new(),
        trees: HashMap::new(),
        walking: None,
        paused: HashMap::new(),
        resume_work: HashMap::new(),
        active: Vec::new(),
    };
    let mut running: Vec<Running<'a>> = Vec::new();
    let mut queue_open = true;
    let mut answers_open = true;
    loop {
        // Answers and requests that arrived while a transfer or a walk step ran.
        while answers_open {
            match answer_rx.try_recv() {
                Ok(a) => l.answer(a).await,
                Err(mpsc::error::TryRecvError::Empty) => break,
                Err(mpsc::error::TryRecvError::Disconnected) => answers_open = false,
            }
        }
        while queue_open {
            match queue_rx.try_recv() {
                Ok(t) => l.enqueue(t),
                Err(mpsc::error::TryRecvError::Empty) => break,
                Err(mpsc::error::TryRecvError::Disconnected) => queue_open = false,
            }
        }
        // Fill the available slots without blocking: answered transfers first, then the folder being walked, then
        // the highest-priority queued item (FIFO among equal priorities).
        let limit = if l.ctx.fs.caps().concurrent_ops {
            l.ctx.control.concurrency()
        } else {
            1
        };
        while running.len() < limit {
            let picked = if let Some(t) = l.rerun.pop_front() {
                Some(t)
            } else if let Some(t) = l.walk_next().await {
                Some(t)
            } else {
                l.pending.pop().map(|q| q.t)
            };
            let Some(t) = picked else { break };
            let id = t.id();
            if l.ctx.control.paused(id) {
                let report = t.folder().is_none();
                let name = t.name();
                let already = l.paused.contains_key(&id);
                l.paused.insert(id, PausedReq { t, work: None });
                if report && !already {
                    (l.ctx.notify)(Event::TransferPaused {
                        id,
                        name,
                        done: 0,
                        total: 0,
                    });
                }
                continue;
            }
            launch(&mut l, t, &mut running).await;
        }
        if !queue_open
            && running.is_empty()
            && ((l.parked.is_empty() && l.paused.is_empty()) || !answers_open)
        {
            break;
        }
        // Wait for a completion, a new request, or an answer. With nothing running, only the channels can wake us.
        let wake = if running.is_empty() {
            tokio::select! {
                t = queue_rx.recv(), if queue_open => Wake::Queue(t),
                a = answer_rx.recv(), if answers_open => Wake::Answer(a),
                else => Wake::Nothing,
            }
        } else {
            tokio::select! {
                (t, res) = any_done(&mut running) => Wake::Done(t, res),
                t = queue_rx.recv(), if queue_open => Wake::Queue(t),
                a = answer_rx.recv(), if answers_open => Wake::Answer(a),
                else => Wake::Nothing,
            }
        };
        match wake {
            Wake::Done(t, res) => {
                l.active.retain(|x| *x != t.id());
                l.completed(t, res).await;
            }
            Wake::Queue(Some(t)) => l.enqueue(t),
            Wake::Queue(None) => queue_open = false,
            Wake::Answer(Some(a)) => l.answer(a).await,
            Wake::Answer(None) => answers_open = false,
            Wake::Nothing => {}
        }
    }
    l.abandon().await;
}

/// Starts `t` in its own future, unless it is a top-level entry that names a folder (then the walk starts instead).
async fn launch<'a, 'c, F: RemoteFs>(
    l: &mut Loop<'c, 'a, F>,
    t: TransferRequest,
    running: &mut Vec<Running<'a>>,
) {
    let ctx = l.ctx;
    let id = t.id();
    if t.folder().is_none() && !l.resume_work.contains_key(&id) {
        match l.folder_root(&t).await {
            Ok(true) if matches!(t, TransferRequest::Upload { direct: true, .. }) => {
                l.finished(
                    t,
                    Err(Stop::Failed(
                        "in-place writes are chosen per file, never for a folder".into(),
                    )),
                )
                .await;
                return;
            }
            Ok(true) => {
                l.start_tree(t).await;
                return;
            }
            Ok(false) => {}
            Err(message) => {
                l.finished(t, Err(Stop::Failed(message))).await;
                return;
            }
        }
    }
    let resume = l.resume_work.remove(&id);
    let fut: Pin<Box<dyn Future<Output = Result<Done, Stop>> + 'a>> =
        Box::pin(run_transfer(ctx, t.clone(), resume));
    l.active.push(id);
    running.push(Running { t, fut });
}

/// Runs one file transfer (with bounded retries for a top-level file) and its post-transfer bandwidth wait.
async fn run_transfer<'a, F: RemoteFs>(
    ctx: Ctx<'a, F>,
    t: TransferRequest,
    resume: Option<Box<Work>>,
) -> Result<Done, Stop> {
    let id = t.id();
    let first = one_transfer(&ctx, &t, resume).await;
    let retryable = t.folder().is_none();
    // A plain file may be retried a bounded number of times with exponential backoff (XFER-001).
    // Parked edit questions are never retried.
    let mut attempts = ctx.control.attempts_of(id);
    let mut result = first;
    while retryable
        && matches!(&result, Err(Stop::Failed(_) | Stop::FailedKeep(_)))
        && ctx.control.should_retry(attempts)
    {
        attempts = ctx.control.bump_attempts(id);
        let mut left = ctx.control.backoff(attempts);
        while !left.is_zero() {
            if ctx.control.stopped(id) {
                return Err(Stop::Cancelled);
            }
            if ctx.control.paused(id) {
                return Err(Stop::Paused(Box::new(Paused {
                    offset: 0,
                    total: 0,
                    work: None,
                })));
            }
            let step = left.min(Duration::from_millis(50));
            tokio::time::sleep(step).await;
            left -= step;
        }
        if ctx.control.stopped(id) {
            result = Err(Stop::Cancelled);
            break;
        }
        if ctx.control.paused(id) {
            return Err(Stop::Paused(Box::new(Paused {
                offset: 0,
                total: 0,
                work: None,
            })));
        }
        result = one_transfer(&ctx, &t, None).await;
    }
    // The byte/s budget is a wait after the file (concurrency 1): keep it interruptible by a cancel.
    if let Ok(done) = &result
        && let Some(delay) = ctx.control.bandwidth_delay(done.bytes)
    {
        pace(ctx.control, id, delay).await;
    }
    result
}

/// Runs one file transfer. Files of a folder report their progress under the folder's id.
async fn one_transfer<F: RemoteFs>(
    ctx: &Ctx<'_, F>,
    t: &TransferRequest,
    resume: Option<Box<Work>>,
) -> Result<Done, Stop> {
    let name = t.name();
    let folder = t.folder();
    let local_ctx = Ctx {
        report_to: folder,
        ..*ctx
    };
    let ctx = &local_ctx;
    let strict = folder.is_some();
    match t {
        TransferRequest::Download {
            id,
            remote,
            local_dir,
            answer,
            ..
        } => download(ctx, remote, local_dir, *id, &name, *answer, strict, resume).await,
        TransferRequest::Upload {
            id,
            local,
            remote_dir,
            answer,
            direct,
            ..
        } => {
            let kind = match (strict, *direct) {
                (true, _) => UploadKind::InFolder,
                (false, true) => UploadKind::InPlace,
                (false, false) => UploadKind::File,
            };
            upload(ctx, local, remote_dir, *id, &name, *answer, kind, resume).await
        }
        TransferRequest::EditDownload {
            id,
            remote,
            local_file,
        } => edit::download_edit(ctx, remote, local_file, *id, &name).await,
        TransferRequest::EditUpload {
            id,
            local,
            baseline,
            approvals,
        } => edit::upload_edit(ctx, local, baseline, approvals, *id, &name).await,
    }
}

/// Removes the temporary file left by a paused transfer, if it can be removed safely.
async fn cleanup<F: RemoteFs>(ctx: &Ctx<'_, F>, work: &Work) {
    match work {
        Work::Download(w) => remove_local_part(&w.part, w.ident).await,
        Work::Upload(w) => {
            if let Some(p) = &w.part {
                let _ = tokio::time::timeout(CLEANUP_WAIT, ctx.fs.remove(p)).await;
            }
        }
    }
}

/// How a paused transfer ends when cancelled: an in-place write may have left the target incomplete.
fn cancel_stop(work: &Option<Box<Work>>) -> Stop {
    match work.as_deref() {
        Some(Work::Upload(w)) if w.part.is_none() => Stop::Failed(format!(
            "cancelled; {} was being written in place and may now be incomplete",
            w.target
        )),
        _ => Stop::Cancelled,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queued_orders_by_priority_then_submission() {
        let mk = |prio: u8, seq: u64, id: u64| Queued {
            priority: prio,
            seq,
            t: TransferRequest::Upload {
                id,
                local: PathBuf::from("/x"),
                remote_dir: "/remote".into(),
                answer: None,
                mode: Mode::Copy,
                folder: None,
                direct: false,
            },
        };
        let mut heap = BinaryHeap::new();
        heap.push(mk(0, 1, 1)); // first submitted, low priority
        heap.push(mk(255, 2, 2)); // high priority, submitted second
        heap.push(mk(0, 3, 3)); // low priority, submitted third
        assert_eq!(
            heap.pop().map(|q| q.t.id()),
            Some(2),
            "priority beats order"
        );
        assert_eq!(heap.pop().map(|q| q.t.id()), Some(1), "then FIFO among low");
        assert_eq!(heap.pop().map(|q| q.t.id()), Some(3));

        let mut fifo = BinaryHeap::new();
        fifo.push(mk(0, 1, 1));
        fifo.push(mk(0, 2, 2));
        fifo.push(mk(0, 3, 3));
        assert_eq!(
            fifo.pop().map(|q| q.t.id()),
            Some(1),
            "equal priority stays FIFO"
        );
        assert_eq!(fifo.pop().map(|q| q.t.id()), Some(2));
        assert_eq!(fifo.pop().map(|q| q.t.id()), Some(3));
    }
}

/// One slice of a paced wait: short enough that a cancel or a closed tab (REG-057) ends the wait at once.
const PACE_SLICE: Duration = Duration::from_millis(50);

/// Sleeps `delay` in slices and stops early when `id` is cancelled, its folder is cancelled, or the handle is gone.
/// A budget larger than the file needs still waits the full time; only a cancel shortens it.
async fn pace(control: &Control, id: u64, delay: Duration) {
    let mut left = delay;
    while !left.is_zero() && !control.stopped(id) {
        let step = left.min(PACE_SLICE);
        tokio::time::sleep(step).await;
        left -= step;
    }
}

/// One folder of a walk: its path on both sides.
#[derive(Debug, Clone)]
struct DirPair {
    remote: String,
    local: PathBuf,
    depth: usize,
}

#[derive(Debug)]
enum Item {
    File(String),
    Dir(String),
}

/// A folder transfer in progress.
struct Tree {
    name: String,
    upload: bool,
    mode: Mode,
    /// Where it lands, for the summary.
    at: String,
    /// The folder being expanded and the entries of it not handed out yet.
    cursor: Option<(DirPair, VecDeque<Item>)>,
    /// Folders still to list (depth first).
    pending: Vec<DirPair>,
    /// Source folders visited, in walk order (a move removes them in reverse: children before parents).
    visited: Vec<DirPair>,
    walked: u64,
    walk_done: bool,
    /// Files handed out so far.
    seen: u64,
    summary: FolderSummary,
}

impl Tree {
    fn error(&mut self, message: String) {
        self.summary.failed += 1;
        self.note(message);
    }

    fn note(&mut self, message: String) {
        if self.summary.errors.len() < MAX_FOLDER_ERRORS {
            self.summary.errors.push(message);
        }
    }

    /// Ends the walk early (cancel, limit, connection gone); files already handed out still finish or fail.
    fn stop_walk(&mut self) {
        self.cursor = None;
        self.pending.clear();
        self.walk_done = true;
    }
}

/// What a parked transfer's question showed: an answer applies only to exactly that.
#[derive(Debug)]
enum Shown {
    /// A conflict: the (size, mtime) of the existing file.
    Conflict((u64, Option<u32>)),
    /// An edit upload's question.
    Edit(EditShown),
}

struct Loop<'c, 'a, F> {
    ctx: Ctx<'a, F>,
    ended: &'c std::cell::Cell<bool>,
    /// Transfers waiting for an answer (they wait aside, the queue keeps moving), with what the question showed.
    parked: HashMap<u64, (TransferRequest, Shown)>,
    /// Answers that arrived while the transfer was still cleaning up before it parked.
    early: HashMap<u64, Answer>,
    /// Transfers waiting for the engine, highest priority first (FIFO among equal priorities).
    pending: BinaryHeap<Queued>,
    seq: u64,
    /// Answered ones, run before anything new.
    rerun: VecDeque<TransferRequest>,
    trees: HashMap<u64, Tree>,
    /// The folder transfer being walked. While it walks, nothing new is taken from the queue (FIFO).
    walking: Option<u64>,
    /// Transfers held while paused (queued, or stopped mid-transfer) with the state needed to resume.
    paused: HashMap<u64, PausedReq>,
    /// Saved work for a resumed transfer, passed to its next launch.
    resume_work: HashMap<u64, Box<Work>>,
    /// Ids of transfers currently polled in the running futures.
    active: Vec<u64>,
}

impl<F: RemoteFs> Loop<'_, '_, F> {
    async fn resolve_conflict(&mut self, id: u64, choice: ConflictChoice, apply_all: bool) {
        let control = self.ctx.control;
        if !matches!(self.parked.get(&id), Some((_, Shown::Conflict(_)))) {
            return;
        }
        let Some((mut t, Shown::Conflict(shown))) = self.parked.remove(&id) else {
            return;
        };
        if apply_all {
            control.remember(id, choice);
            // The rest of the batch that is already waiting takes the same answer.
            let batch = control.batch_of(id);
            let same: Vec<u64> = self
                .parked
                .iter()
                .filter(|(other, (o, _))| !o.is_edit() && control.batch_of(**other) == batch)
                .map(|(other, _)| *other)
                .collect();
            for other in same {
                if let Some((o, _)) = self.parked.remove(&other) {
                    self.rerun.push_back(o);
                }
            }
        }
        t.set_answer(Some((choice, shown)));
        self.rerun.push_front(t);
    }

    async fn answer_edit(&mut self, id: u64, answer: EditAnswer) {
        match self.parked.remove(&id) {
            Some((t, Shown::Edit(_))) if answer == EditAnswer::Keep => {
                self.finished(
                    t,
                    Err(Stop::Skipped(
                        "kept your copy; nothing was written on the server".into(),
                    )),
                )
                .await;
            }
            Some((mut t, Shown::Edit(shown))) => {
                let approved = match &mut t {
                    TransferRequest::EditUpload { approvals, .. } => approvals.approve(&shown),
                    _ => false,
                };
                if approved {
                    self.rerun.push_front(t);
                } else {
                    // Retargeted: only "keep" ends it.
                    self.parked.insert(id, (t, Shown::Edit(shown)));
                }
            }
            Some(other) => {
                self.parked.insert(id, other);
            }
            None => {}
        }
    }

    async fn answer(&mut self, a: Answer) {
        let control = self.ctx.control;
        match a {
            Answer::Cancel(id) => {
                if let Some((t, _)) = self.parked.remove(&id) {
                    self.finished(t, Err(Stop::Cancelled)).await;
                } else if let Some(p) = self.paused.remove(&id) {
                    self.cancel_paused(p).await;
                } else if self.trees.contains_key(&id) {
                    // The folder: its waiting questions go away now; a running file stops before its next chunk.
                    let children: Vec<u64> = self
                        .parked
                        .keys()
                        .copied()
                        .filter(|k| control.parent_of(*k) == Some(id))
                        .collect();
                    for child in children {
                        if let Some((t, _)) = self.parked.remove(&child) {
                            self.finished(t, Err(Stop::Cancelled)).await;
                        }
                    }
                    let mut queued = Vec::new();
                    self.rerun.retain(|t| {
                        let mine = t.folder() == Some(id);
                        if mine {
                            queued.push(t.clone());
                        }
                        !mine
                    });
                    for t in queued {
                        self.resume_work.remove(&t.id());
                        self.finished(t, Err(Stop::Cancelled)).await;
                    }
                    // Paused files of this folder: remove their temporary files and count them cancelled.
                    let paused_children: Vec<u64> = self
                        .paused
                        .keys()
                        .copied()
                        .filter(|k| control.parent_of(*k) == Some(id))
                        .collect();
                    for child in paused_children {
                        self.resume_work.remove(&child);
                        if let Some(p) = self.paused.remove(&child) {
                            self.cancel_paused(p).await;
                        }
                    }
                    if let Some(tree) = self.trees.get_mut(&id) {
                        tree.summary.cancelled = true;
                        tree.stop_walk();
                    }
                    if self.walking == Some(id) {
                        self.walking = None;
                    }
                    self.maybe_finish_tree(id).await;
                }
            }
            Answer::Resolve {
                id,
                choice,
                apply_all,
            } => {
                // Only conflict questions take conflict answers: an edit question never does (R1 M1).
                if matches!(self.parked.get(&id), Some((_, Shown::Conflict(_)))) {
                    self.resolve_conflict(id, choice, apply_all).await;
                } else if self.active.contains(&id) {
                    self.early.insert(
                        id,
                        Answer::Resolve {
                            id,
                            choice,
                            apply_all,
                        },
                    );
                }
            }
            Answer::Edit { id, answer } => {
                if self.parked.contains_key(&id) {
                    self.answer_edit(id, answer).await;
                } else if self.active.contains(&id) {
                    self.early.insert(id, Answer::Edit { id, answer });
                }
            }
            Answer::Pause(id) => {
                let tree = self
                    .trees
                    .get(&id)
                    .map(|t| (t.name.clone(), t.summary.bytes));
                if let Some((name, done)) = tree {
                    (self.ctx.notify)(Event::TransferPaused {
                        id,
                        name,
                        done,
                        total: 0,
                    });
                    return;
                }
                let found = if let Some((mut t, _)) = self.parked.remove(&id) {
                    t.set_answer(None);
                    Some(t)
                } else if let Some(pos) = self.rerun.iter().position(|t| t.id() == id) {
                    self.rerun.remove(pos)
                } else {
                    let mut taken = None;
                    self.pending.retain(|q| {
                        if q.t.id() == id && taken.is_none() {
                            taken = Some(q.t.clone());
                            false
                        } else {
                            true
                        }
                    });
                    taken
                };
                if let Some(t) = found {
                    let name = t.name();
                    self.paused.insert(id, PausedReq { t, work: None });
                    (self.ctx.notify)(Event::TransferPaused {
                        id,
                        name,
                        done: 0,
                        total: 0,
                    });
                }
            }
            Answer::Resume(id) => {
                let tree = self.trees.get(&id).map(|t| t.name.clone());
                if let Some(name) = tree {
                    (self.ctx.notify)(Event::TransferResumed {
                        id,
                        name,
                        note: None,
                    });
                    let children: Vec<u64> = self
                        .paused
                        .keys()
                        .copied()
                        .filter(|k| control.parent_of(*k) == Some(id))
                        .collect();
                    for k in children {
                        if let Some(p) = self.paused.remove(&k) {
                            if let Some(w) = p.work {
                                self.resume_work.insert(k, w);
                            }
                            self.rerun.push_back(p.t);
                        }
                    }
                    return;
                }
                if let Some(p) = self.paused.remove(&id) {
                    let name = p.t.name();
                    (self.ctx.notify)(Event::TransferResumed {
                        id,
                        name,
                        note: None,
                    });
                    if let Some(w) = p.work {
                        self.resume_work.insert(id, w);
                    }
                    self.rerun.push_front(p.t);
                }
            }
        }
    }

    fn enqueue(&mut self, t: TransferRequest) {
        let priority = self.ctx.control.priority(t.id());
        self.seq += 1;
        self.pending.push(Queued {
            priority,
            seq: self.seq,
            t,
        });
    }

    async fn completed(&mut self, t: TransferRequest, res: Result<Done, Stop>) {
        let id = t.id();
        match res {
            Err(Stop::Park(shown)) => {
                let mut t = t;
                t.set_answer(None);
                self.parked.insert(id, (t, Shown::Conflict(shown)));
                if let Some(a) = self.early.remove(&id) {
                    self.answer(a).await;
                }
            }
            Err(Stop::Ask(shown)) => {
                self.parked.insert(id, (t, Shown::Edit(*shown)));
                if let Some(a) = self.early.remove(&id) {
                    self.answer(a).await;
                }
            }
            Err(Stop::Paused(p)) => {
                self.early.remove(&id);
                if t.folder().is_none() {
                    (self.ctx.notify)(Event::TransferPaused {
                        id,
                        done: p.offset,
                        total: p.total,
                        name: t.name(),
                    });
                }
                self.paused.insert(
                    id,
                    PausedReq {
                        t,
                        work: p.work.map(Box::new),
                    },
                );
            }
            other => {
                self.early.remove(&id);
                self.finished(t, other).await
            }
        }
    }

    async fn cancel_paused(&mut self, p: PausedReq) {
        let stop = cancel_stop(&p.work);
        let ctx = self.ctx;
        if let Some(w) = &p.work {
            cleanup(&ctx, w.as_ref()).await;
        }
        self.finished(p.t, Err(stop)).await;
    }

    /// Whether a top-level request names a folder (`Ok(true)`), a file (`Ok(false)`), or a link to a folder (refused:
    /// folder copies never follow links).
    async fn folder_root(&self, t: &TransferRequest) -> Result<bool, String> {
        match t {
            // Edit transfers are single files and check what they name themselves.
            TransferRequest::EditDownload { .. } | TransferRequest::EditUpload { .. } => Ok(false),
            TransferRequest::Download { remote, .. } => {
                let Ok(m) = self.ctx.fs.lstat(remote).await else {
                    return Ok(false); // the file transfer reports the error
                };
                if m.is_symlink() {
                    let follows_to_dir = self.ctx.fs.stat(remote).await.is_ok_and(|m| m.is_dir());
                    return if follows_to_dir {
                        Err(format!(
                            "{remote} is a link to a folder; links are not followed when copying folders (open it and copy what is inside)"
                        ))
                    } else {
                        Ok(false)
                    };
                }
                Ok(m.is_dir())
            }
            TransferRequest::Upload { local, .. } => {
                let Ok(m) = tokio::fs::symlink_metadata(local).await else {
                    return Ok(false);
                };
                if m.file_type().is_symlink() {
                    return if tokio::fs::metadata(local).await.is_ok_and(|m| m.is_dir()) {
                        Err(format!(
                            "{} is a link to a folder; links are not followed when copying folders (open it and copy what is inside)",
                            local.display()
                        ))
                    } else {
                        Ok(false)
                    };
                }
                Ok(m.is_dir())
            }
        }
    }

    async fn start_tree(&mut self, t: TransferRequest) {
        let ctx = self.ctx;
        let id = t.id();
        let name = t.name();
        let upload = matches!(t, TransferRequest::Upload { .. });
        let root: Result<(DirPair, bool), String> = match &t {
            TransferRequest::Download {
                remote, local_dir, ..
            } => {
                async {
                    let canon = ctx
                        .fs
                        .canonicalize(remote)
                        .await
                        .map_err(|e| format!("{remote}: {e}"))?;
                    let local = local_name(&name)
                        .map(|n| local_dir.join(n))
                        .ok_or_else(|| {
                            format!("“{name}” can't be a folder name on this computer")
                        })?;
                    let created = ensure_local_dir(&local).await?;
                    Ok((
                        DirPair {
                            remote: canon,
                            local,
                            depth: 0,
                        },
                        created,
                    ))
                }
                .await
            }
            TransferRequest::Upload {
                local, remote_dir, ..
            } => {
                async {
                    let remote = join_remote(remote_dir, &name)
                        .ok_or_else(|| format!("“{name}” isn't a valid name on the server"))?;
                    let created = ensure_remote_dir(ctx.fs, &remote).await?;
                    Ok((
                        DirPair {
                            remote,
                            local: local.clone(),
                            depth: 0,
                        },
                        created,
                    ))
                }
                .await
            }
            TransferRequest::EditDownload { .. } | TransferRequest::EditUpload { .. } => {
                Err("an edit transfer is never a folder".into())
            }
        };
        let (pair, _created) = match root {
            Ok(r) => r,
            Err(message) => {
                self.finished(t, Err(Stop::Failed(message))).await;
                return;
            }
        };
        let at = if upload {
            pair.remote.clone()
        } else {
            pair.local.display().to_string()
        };
        let tree = Tree {
            name,
            upload,
            mode: t.mode(),
            at,
            cursor: None,
            pending: vec![pair],
            visited: Vec::new(),
            walked: 0,
            walk_done: false,
            seen: 0,
            summary: FolderSummary {
                folders: 1,
                ..FolderSummary::default()
            },
        };
        self.trees.insert(id, tree);
        self.walking = Some(id);
    }

    /// The walking folder's next file transfer, expanding folders as needed. `None` when no folder is walking (or the
    /// walk just ended).
    async fn walk_next(&mut self) -> Option<TransferRequest> {
        let ctx = self.ctx;
        let tid = self.walking?;
        if ctx.control.paused(tid) {
            return None;
        }
        loop {
            let ended = self.ended.get();
            let Some(tree) = self.trees.get_mut(&tid) else {
                self.walking = None;
                return None;
            };
            if ended || ctx.control.stopped(tid) {
                if ended {
                    tree.summary.stopped = Some("the SSH connection ended".into());
                } else {
                    tree.summary.cancelled = true;
                }
                tree.stop_walk();
                self.walking = None;
                self.maybe_finish_tree(tid).await;
                return None;
            }
            if let Some((pair, items)) = tree.cursor.as_mut() {
                let Some(item) = items.pop_front() else {
                    tree.cursor = None;
                    continue;
                };
                let pair = pair.clone();
                match item {
                    Item::File(name) => {
                        let child = ctx.control.register_child(tid);
                        tree.seen += 1;
                        let (mode, upload) = (tree.mode, tree.upload);
                        return Some(if upload {
                            TransferRequest::Upload {
                                id: child,
                                local: pair.local.join(&name),
                                remote_dir: pair.remote,
                                answer: None,
                                mode,
                                folder: Some(tid),
                                direct: false,
                            }
                        } else {
                            match join_remote(&pair.remote, &name) {
                                Some(remote) => TransferRequest::Download {
                                    id: child,
                                    remote,
                                    local_dir: pair.local,
                                    answer: None,
                                    mode,
                                    folder: Some(tid),
                                },
                                None => {
                                    ctx.control.finish(child);
                                    tree.summary.names_skipped += 1;
                                    continue;
                                }
                            }
                        });
                    }
                    Item::Dir(name) => {
                        if pair.depth + 1 > MAX_FOLDER_DEPTH {
                            tree.summary.stopped = Some(format!(
                                "folders nested deeper than {MAX_FOLDER_DEPTH} levels were not copied"
                            ));
                            continue;
                        }
                        let made = if tree.upload {
                            match join_remote(&pair.remote, &name) {
                                Some(remote) => {
                                    ensure_remote_dir(ctx.fs, &remote).await.map(|_| DirPair {
                                        remote,
                                        local: pair.local.join(&name),
                                        depth: pair.depth + 1,
                                    })
                                }
                                None => Err(format!("“{name}” isn't a valid name on the server")),
                            }
                        } else {
                            match (join_remote(&pair.remote, &name), local_name(&name)) {
                                (Some(remote), Some(local)) => {
                                    let local = pair.local.join(local);
                                    ensure_local_dir(&local).await.map(|_| DirPair {
                                        remote,
                                        local,
                                        depth: pair.depth + 1,
                                    })
                                }
                                _ => {
                                    Err(format!("“{name}” can't be a folder name on this computer"))
                                }
                            }
                        };
                        match made {
                            Ok(child) => {
                                tree.summary.folders += 1;
                                tree.pending.push(child);
                            }
                            Err(e) => tree.error(e),
                        }
                        continue;
                    }
                }
            }
            let Some(dir) = tree.pending.pop() else {
                tree.walk_done = true;
                self.walking = None;
                self.maybe_finish_tree(tid).await;
                return None;
            };
            let listed = if tree.upload {
                list_local_dir(&dir.local).await
            } else {
                list_remote_dir(ctx.fs, &dir.remote).await
            };
            match listed {
                Ok(listing) => {
                    tree.summary.links_skipped += listing.links;
                    tree.summary.special_skipped += listing.special;
                    tree.summary.names_skipped += listing.bad_names;
                    tree.walked += listing.links + listing.special + listing.bad_names;
                    let mut items = VecDeque::with_capacity(listing.items.len());
                    for item in listing.items {
                        tree.walked += 1;
                        if tree.walked > MAX_FOLDER_ENTRIES {
                            tree.summary.stopped = Some(format!(
                                "more than {MAX_FOLDER_ENTRIES} items; the rest was not copied"
                            ));
                            break;
                        }
                        items.push_back(item);
                    }
                    let over = tree.walked > MAX_FOLDER_ENTRIES;
                    tree.visited.push(dir.clone());
                    tree.cursor = Some((dir, items));
                    if over {
                        tree.pending.clear();
                    }
                }
                Err(e) => tree.error(e),
            }
        }
    }

    /// A transfer ended: report it (top level) or count it into its folder.
    async fn finished(&mut self, t: TransferRequest, result: Result<Done, Stop>) {
        let ctx = self.ctx;
        let (id, name) = (t.id(), t.name());
        let notify = ctx.notify;
        let Some(parent) = t.folder() else {
            ctx.control.finish(id);
            notify(match result {
                Ok(Done {
                    at,
                    verified,
                    edit: Some(baseline),
                    ..
                }) if matches!(t, TransferRequest::EditDownload { .. }) => Event::EditDownloaded {
                    id,
                    name,
                    local: at,
                    baseline,
                    verified,
                },
                Ok(Done {
                    verified,
                    commit,
                    edit: Some(baseline),
                    ..
                }) => Event::EditUploaded {
                    id,
                    name,
                    baseline,
                    verified,
                    commit,
                },
                Ok(done) => {
                    let source = if t.mode() == Mode::Move {
                        remove_source(ctx.fs, &t, done.source).await
                    } else {
                        SourceAfter::Kept
                    };
                    Event::TransferDone {
                        id,
                        name,
                        local_or_remote: done.at,
                        bytes: done.bytes,
                        verified: done.verified,
                        commit: done.commit,
                        source,
                    }
                }
                Err(Stop::Cancelled) => Event::TransferCancelled { id, name },
                Err(Stop::Skipped(reason)) => Event::TransferSkipped { id, name, reason },
                Err(Stop::Failed(message) | Stop::FailedKeep(message)) => {
                    Event::TransferFailed { id, name, message }
                }
                Err(Stop::NeedsDirect { target, reason }) => Event::NeedsDirectWrite {
                    id,
                    name,
                    target,
                    reason,
                },
                Err(Stop::Paused(_)) => {
                    unreachable!("paused transfers are handled by completed")
                }
                Err(Stop::Park(_) | Stop::Ask(_)) => {
                    unreachable!("parked transfers are not finished")
                }
            });
            return;
        };
        let moved = match &result {
            Ok(done) if t.mode() == Mode::Move => {
                Some(remove_source(ctx.fs, &t, done.source).await)
            }
            _ => None,
        };
        ctx.control.finish(id);
        let Some(tree) = self.trees.get_mut(&parent) else {
            return;
        };
        match result {
            Ok(done) => {
                tree.summary.files += 1;
                tree.summary.bytes += done.bytes;
                match moved {
                    Some(SourceAfter::Removed) => bump_moved(&mut tree.summary, true),
                    Some(SourceAfter::KeptBecause(why)) => {
                        bump_moved(&mut tree.summary, false);
                        tree.note(format!("{name}: copied, source kept: {why}"));
                    }
                    _ => {}
                }
            }
            Err(stop) => {
                // A move leaves the source of every file that didn't arrive where it is.
                if tree.mode == Mode::Move {
                    bump_moved(&mut tree.summary, false);
                }
                match stop {
                    Stop::Cancelled => tree.summary.cancelled = true,
                    Stop::Skipped(_) => tree.summary.skipped += 1,
                    Stop::Failed(m) | Stop::FailedKeep(m) => tree.error(format!("{name}: {m}")),
                    Stop::NeedsDirect { reason, .. } => tree.error(format!(
                        "{name}: {reason}; nothing was written (in-place writes are chosen per file)"
                    )),

                    Stop::Paused(_) => {
                        unreachable!("paused transfers are handled by completed")
                    }
                    Stop::Park(_) | Stop::Ask(_) => {
                        unreachable!("parked transfers are not finished")
                    }
                }
            }
        }
        let s = &tree.summary;
        notify(Event::FolderProgress {
            id: parent,
            name: tree.name.clone(),
            files_done: s.files + s.skipped + s.failed,
            files_seen: tree.seen,
            bytes_done: s.bytes,
        });
        self.maybe_finish_tree(parent).await;
    }

    /// Reports a folder transfer once its walk is over and none of its files waits or runs.
    async fn maybe_finish_tree(&mut self, tid: u64) {
        let control = self.ctx.control;
        let Some(tree) = self.trees.get(&tid) else {
            return;
        };
        if !tree.walk_done || self.walking == Some(tid) {
            return;
        }
        let busy = self
            .parked
            .keys()
            .any(|k| control.parent_of(*k) == Some(tid))
            || self.rerun.iter().any(|t| t.folder() == Some(tid))
            || self
                .paused
                .keys()
                .any(|k| control.parent_of(*k) == Some(tid))
            || self
                .active
                .iter()
                .any(|k| control.parent_of(*k) == Some(tid));
        if busy {
            return;
        }
        let Some(mut tree) = self.trees.remove(&tid) else {
            return;
        };
        if tree.mode == Mode::Move && !tree.summary.cancelled {
            // Deepest first; a folder that still holds anything (failed, skipped, links, new files) stays.
            let visited = std::mem::take(&mut tree.visited);
            for dir in visited.iter().rev() {
                let removed = if tree.upload {
                    remove_local_dir(&dir.local).await
                } else {
                    remove_remote_dir(self.ctx.fs, &dir.remote).await
                };
                bump_moved(&mut tree.summary, removed);
            }
        }
        control.finish(tid);
        (self.ctx.notify)(Event::FolderDone {
            id: tid,
            name: tree.name,
            upload: tree.upload,
            at: tree.at,
            summary: tree.summary,
        });
    }

    /// The handle or the connection is gone: nobody can answer the questions still waiting.
    async fn abandon(&mut self) {
        self.early.clear();
        let parked: Vec<TransferRequest> = self.parked.drain().map(|(_, (t, _))| t).collect();
        for t in parked {
            self.finished(
                t,
                Err(Stop::Failed(
                    "the connection ended before the question was answered; nothing was written"
                        .into(),
                )),
            )
            .await;
        }
        let rest: Vec<TransferRequest> = self.rerun.drain(..).collect();
        for t in rest {
            self.finished(t, Err(Stop::Failed("the connection ended".into())))
                .await;
        }
        let paused: Vec<PausedReq> = self.paused.drain().map(|(_, p)| p).collect();
        let ctx = self.ctx;
        for p in paused {
            if let Some(w) = &p.work {
                cleanup(&ctx, w.as_ref()).await;
            }
            self.finished(p.t, Err(Stop::Failed("the connection ended".into())))
                .await;
        }
        self.resume_work.clear();
        self.walking = None;
        let ids: Vec<u64> = self.trees.keys().copied().collect();
        for id in ids {
            if let Some(tree) = self.trees.get_mut(&id) {
                tree.stop_walk();
                if tree.summary.stopped.is_none() && !tree.summary.cancelled {
                    tree.summary.stopped = Some("the connection ended".into());
                }
            }
            self.maybe_finish_tree(id).await;
        }
    }
}

fn bump_moved(s: &mut FolderSummary, removed: bool) {
    let (r, l) = s.moved.unwrap_or((0, 0));
    s.moved = Some(if removed { (r + 1, l) } else { (r, l + 1) });
}

/// A folder, created if missing. `Ok(true)` = created, `Ok(false)` = it was already there (merged into). A file or a
/// link with that name is refused: nothing is written through a link.
async fn ensure_local_dir(path: &Path) -> Result<bool, String> {
    match tokio::fs::create_dir(path).await {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            match tokio::fs::symlink_metadata(path).await {
                Ok(m) if m.file_type().is_dir() => Ok(false),
                Ok(m) if m.file_type().is_symlink() => Err(format!(
                    "{} is a link; nothing was copied into it",
                    path.display()
                )),
                Ok(_) => Err(format!(
                    "a file named {} is in the way; that folder was not copied",
                    path.display()
                )),
                Err(e) => Err(format!("{}: {e}", path.display())),
            }
        }
        Err(e) => Err(format!("couldn't create {}: {e}", path.display())),
    }
}

/// Remote counterpart of [`ensure_local_dir`].
async fn ensure_remote_dir<F: RemoteFs>(fs: &F, path: &str) -> Result<bool, String> {
    if let Ok(m) = fs.lstat(path).await {
        return if m.is_symlink() {
            Err(format!("{path} is a link; nothing was copied into it"))
        } else if m.is_dir() {
            Ok(false)
        } else {
            Err(format!(
                "a file named {path} is in the way; that folder was not copied"
            ))
        };
    }
    match fs.mkdir(path).await {
        Ok(()) => Ok(true),
        Err(e) => match fs.lstat(path).await {
            // Created by someone else in the meantime: merge, unless it isn't a real folder.
            Ok(m) if m.is_dir() && !m.is_symlink() => Ok(false),
            _ => Err(format!("couldn't create {path}: {e}")),
        },
    }
}

struct Listing {
    items: Vec<Item>,
    links: u64,
    special: u64,
    bad_names: u64,
}

/// One remote folder's entries, after checking it is still the real folder the walk built the path for (not a link
/// swapped in: the walk only builds canonical paths, so a canonical path that differs means a link).
async fn list_remote_dir<F: RemoteFs>(fs: &F, path: &str) -> Result<Listing, String> {
    let m = fs.lstat(path).await.map_err(|e| format!("{path}: {e}"))?;
    let canon = fs
        .canonicalize(path)
        .await
        .map_err(|e| format!("{path}: {e}"))?;
    if !m.is_dir() || m.is_symlink() || canon != path {
        return Err(format!(
            "{path} is no longer the folder it was (a link?); not followed"
        ));
    }
    let mut out = Listing {
        items: Vec::new(),
        links: 0,
        special: 0,
        bad_names: 0,
    };
    for e in fs.list(path).await.map_err(|e| format!("{path}: {e}"))? {
        let name = e.name;
        if name == "." || name == ".." {
            continue;
        }
        if name.contains('/') || name.contains('\0') || name.is_empty() {
            out.bad_names += 1;
            continue;
        }
        let m = e.meta;
        if m.is_symlink() {
            out.links += 1;
        } else if m.is_dir() {
            out.items.push(Item::Dir(name));
        } else if m.is_regular() {
            out.items.push(Item::File(name));
        } else {
            out.special += 1;
        }
    }
    // Files first, then folders, each by name: a stable, predictable order.
    sort_items(&mut out.items);
    Ok(out)
}

/// One local folder's entries (no link is followed: `file_type` of a directory entry is the link's own type).
async fn list_local_dir(path: &Path) -> Result<Listing, String> {
    let m = tokio::fs::symlink_metadata(path)
        .await
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if !m.file_type().is_dir() {
        return Err(format!(
            "{} is no longer the folder it was (a link?); not followed",
            path.display()
        ));
    }
    let mut rd = tokio::fs::read_dir(path)
        .await
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let mut out = Listing {
        items: Vec::new(),
        links: 0,
        special: 0,
        bad_names: 0,
    };
    loop {
        let e = match rd.next_entry().await {
            Ok(Some(e)) => e,
            Ok(None) => break,
            Err(e) => return Err(format!("{}: {e}", path.display())),
        };
        let Ok(name) = e.file_name().into_string() else {
            out.bad_names += 1; // not UTF-8: can't be named on the server without guessing
            continue;
        };
        if join_remote("/", &name).is_none() {
            out.bad_names += 1;
            continue;
        }
        match e.file_type().await {
            Ok(ft) if ft.is_symlink() => out.links += 1,
            Ok(ft) if ft.is_dir() => out.items.push(Item::Dir(name)),
            Ok(ft) if ft.is_file() => out.items.push(Item::File(name)),
            Ok(_) => out.special += 1,
            Err(_) => out.bad_names += 1,
        }
    }
    sort_items(&mut out.items);
    Ok(out)
}

fn sort_items(items: &mut [Item]) {
    items.sort_by(|a, b| match (a, b) {
        (Item::File(x), Item::File(y)) | (Item::Dir(x), Item::Dir(y)) => x.cmp(y),
        (Item::File(_), Item::Dir(_)) => std::cmp::Ordering::Less,
        (Item::Dir(_), Item::File(_)) => std::cmp::Ordering::Greater,
    });
}

/// A move's last step for one file: remove the source, but only while it is still the regular file that was copied
/// (same size and modification time). Anything else keeps it and says why.
async fn remove_source<F: RemoteFs>(
    fs: &F,
    t: &TransferRequest,
    copied: (u64, Option<u32>),
) -> SourceAfter {
    match t {
        TransferRequest::Download { remote, .. } => match fs.lstat(remote).await {
            Ok(m) if m.is_symlink() => SourceAfter::KeptBecause(
                "it is a link; only the file it points to was copied".into(),
            ),
            Ok(m) if m.is_regular() && (m.size.unwrap_or(0), m.mtime) == copied => {
                match fs.remove(remote).await {
                    Ok(()) => SourceAfter::Removed,
                    Err(e) => SourceAfter::KeptBecause(format!("couldn't remove it: {e}")),
                }
            }
            Ok(_) => SourceAfter::KeptBecause("it changed after it was copied".into()),
            Err(e) => SourceAfter::KeptBecause(format!("couldn't check it: {e}")),
        },
        TransferRequest::Upload { local, .. } => match tokio::fs::symlink_metadata(local).await {
            Ok(m) if m.file_type().is_symlink() => SourceAfter::KeptBecause(
                "it is a link; only the file it points to was copied".into(),
            ),
            Ok(m) if m.file_type().is_file() && (m.len(), mtime_secs(&m)) == copied => {
                match tokio::fs::remove_file(local).await {
                    Ok(()) => SourceAfter::Removed,
                    Err(e) => SourceAfter::KeptBecause(format!("couldn't remove it: {e}")),
                }
            }
            Ok(_) => SourceAfter::KeptBecause("it changed after it was copied".into()),
            Err(e) => SourceAfter::KeptBecause(format!("couldn't check it: {e}")),
        },
        // Edit transfers are copies.
        TransferRequest::EditDownload { .. } | TransferRequest::EditUpload { .. } => {
            SourceAfter::Kept
        }
    }
}

/// Removes a source folder of a move if it is empty (and still a real folder). `true` when removed.
async fn remove_local_dir(path: &Path) -> bool {
    match tokio::fs::symlink_metadata(path).await {
        Ok(m) if m.file_type().is_dir() => tokio::fs::remove_dir(path).await.is_ok(),
        _ => false,
    }
}

async fn remove_remote_dir<F: RemoteFs>(fs: &F, path: &str) -> bool {
    match fs.lstat(path).await {
        Ok(m) if m.is_dir() && !m.is_symlink() => fs.rmdir(path).await.is_ok(),

        _ => false,
    }
}
