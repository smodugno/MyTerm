//! Deterministic XFER-001 tests over a local mock back end: concurrency slots, pause/resume, cancel of a paused
//! transfer, priority and the shared byte budget. No `tokio::spawn`: the transfer loop and the test script run
//! together on the test's own task with `tokio::join!`.

use super::*;
use crate::remote::{DirEntry, ErrorKind, Kind};
use crate::tree;
use std::future::Future;
use std::io::{Seek as _, SeekFrom};
use std::path::Path;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::task::{Context, Poll};
use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt, ReadBuf};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

// ---------------------------------------------------------------------------------------------------------------
// Temp folders
// ---------------------------------------------------------------------------------------------------------------

fn scratch(tag: &str) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("mx-xfer-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create scratch dir");
    dir
}

struct Cleanup(PathBuf);

impl Drop for Cleanup {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Mock back end
// ---------------------------------------------------------------------------------------------------------------

fn io_err(e: std::io::Error) -> FsError {
    let kind = if e.kind() == std::io::ErrorKind::NotFound {
        ErrorKind::NotFound
    } else {
        ErrorKind::Other
    };
    FsError::new(kind, e.to_string())
}

fn meta_of(m: &std::fs::Metadata) -> Meta {
    let ft = m.file_type();
    let kind = if ft.is_dir() {
        Kind::Dir
    } else if ft.is_symlink() {
        Kind::Symlink
    } else if ft.is_file() {
        Kind::File
    } else {
        Kind::Other
    };
    Meta {
        kind,
        size: Some(m.len()),
        mtime: mtime_secs(m),
        permissions: None,
        uid: None,
        gid: None,
    }
}

/// Counts an open reader/handle as in flight (for the peak) and holds one permit until it is dropped.
struct Occupied {
    in_flight: Arc<AtomicUsize>,
    _permit: OwnedSemaphorePermit,
}

impl Drop for Occupied {
    fn drop(&mut self) {
        self.in_flight.fetch_sub(1, Ordering::SeqCst);
    }
}

pub(super) struct TestFs {
    root: PathBuf,
    permits: Arc<Semaphore>,
    in_flight: Arc<AtomicUsize>,
    peak: Arc<AtomicUsize>,
    read_offsets: Arc<Mutex<Vec<u64>>>,
    write_offsets: Arc<Mutex<Vec<u64>>>,
    probe: Arc<Mutex<Option<mpsc::UnboundedSender<()>>>>,
    bytes: Arc<AtomicU64>,
    resumable: bool,
    concurrent_ops: bool,
    plant_on_create_temp: Mutex<Option<(String, Vec<u8>)>>,
    yield_on_remove: AtomicBool,
}

impl TestFs {
    fn new(tag: &str, permits: usize, resumable: bool) -> TestFs {
        TestFs {
            root: scratch(&format!("fs-{tag}")),
            permits: Arc::new(Semaphore::new(permits)),
            in_flight: Arc::new(AtomicUsize::new(0)),
            peak: Arc::new(AtomicUsize::new(0)),
            read_offsets: Arc::new(Mutex::new(Vec::new())),
            write_offsets: Arc::new(Mutex::new(Vec::new())),
            probe: Arc::new(Mutex::new(None)),
            bytes: Arc::new(AtomicU64::new(0)),
            resumable,
            concurrent_ops: true,
            plant_on_create_temp: Mutex::new(None),
            yield_on_remove: AtomicBool::new(false),
        }
    }

    fn root(&self) -> &Path {
        &self.root
    }

    fn local(&self, path: &str) -> PathBuf {
        let rel = path.trim_start_matches('/');
        if rel.is_empty() {
            self.root.clone()
        } else {
            self.root.join(rel)
        }
    }

    async fn acquire(&self) -> Occupied {
        let now = self.in_flight.fetch_add(1, Ordering::SeqCst) + 1;
        self.peak.fetch_max(now, Ordering::SeqCst);
        let permit = self
            .permits
            .clone()
            .acquire_owned()
            .await
            .expect("semaphore is never closed");
        Occupied {
            in_flight: self.in_flight.clone(),
            _permit: permit,
        }
    }

    fn record_read(&self, offset: u64) {
        if self.resumable {
            self.read_offsets.lock().unwrap().push(offset);
        }
    }

    fn record_write(&self, offset: u64) {
        if self.resumable {
            self.write_offsets.lock().unwrap().push(offset);
        }
    }

    fn reader(&self, file: std::fs::File, slot: Occupied) -> TestReader {
        TestReader {
            inner: tokio::fs::File::from_std(file),
            probe: self.probe.lock().unwrap().clone(),
            armed: true,
            bytes: self.bytes.clone(),
            _slot: slot,
        }
    }

    fn handle(&self, file: std::fs::File, slot: Occupied) -> TestHandle {
        TestHandle {
            inner: tokio::fs::File::from_std(file),
            probe: self.probe.lock().unwrap().clone(),
            armed: true,
            bytes: self.bytes.clone(),
            _slot: slot,
        }
    }
}

impl Drop for TestFs {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

pub(super) struct TestReader {
    inner: tokio::fs::File,
    probe: Option<mpsc::UnboundedSender<()>>,
    armed: bool,
    bytes: Arc<AtomicU64>,
    _slot: Occupied,
}

impl AsyncRead for TestReader {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        let this = self.get_mut();
        if this.armed {
            this.armed = false;
            if let Some(probe) = &this.probe {
                let _ = probe.send(());
            }
            cx.waker().wake_by_ref();
            return Poll::Pending;
        }
        let before = buf.filled().len();
        let r = Pin::new(&mut this.inner).poll_read(cx, buf);
        if let Poll::Ready(Ok(())) = &r {
            let n = buf.filled().len() - before;
            if n > 0 {
                this.bytes.fetch_add(n as u64, Ordering::SeqCst);
                this.armed = true;
            }
        }
        r
    }
}

pub(super) struct TestHandle {
    inner: tokio::fs::File,
    probe: Option<mpsc::UnboundedSender<()>>,
    armed: bool,
    bytes: Arc<AtomicU64>,
    _slot: Occupied,
}

impl AsyncWrite for TestHandle {
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<std::io::Result<usize>> {
        let this = self.get_mut();
        if this.armed {
            this.armed = false;
            if let Some(probe) = &this.probe {
                let _ = probe.send(());
            }
            cx.waker().wake_by_ref();
            return Poll::Pending;
        }
        let r = Pin::new(&mut this.inner).poll_write(cx, buf);
        if let Poll::Ready(Ok(n)) = &r
            && *n > 0
        {
            this.bytes.fetch_add(*n as u64, Ordering::SeqCst);
            this.armed = true;
        }
        r
    }

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.get_mut().inner).poll_flush(cx)
    }

    fn poll_shutdown(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.get_mut().inner).poll_shutdown(cx)
    }
}

impl RemoteFs for TestFs {
    type Reader = TestReader;
    type Handle = TestHandle;

    fn caps(&self) -> Caps {
        Caps {
            exclusive_create: true,
            verify_by_handle: true,
            noclobber_commit: NoclobberCommit::Link,
            atomic_replace: true,
            hash: HashCap::None,
            exact_mtime: true,
            set_mtime: true,
            set_mode: true,
            lstat: true,
            concurrent_ops: self.concurrent_ops,
            utf8_names: true,
            in_place_new: false,
        }
    }

    async fn canonicalize(&self, path: &str) -> Result<String, FsError> {
        Ok(path.to_string())
    }

    async fn list(&self, path: &str) -> Result<Vec<DirEntry>, FsError> {
        let mut entries: Vec<(String, Meta)> = Vec::new();
        for e in std::fs::read_dir(self.local(path)).map_err(io_err)? {
            let e = e.map_err(io_err)?;
            let name = e.file_name().to_string_lossy().into_owned();
            let meta = std::fs::symlink_metadata(e.path()).map_err(io_err)?;
            entries.push((name, meta_of(&meta)));
        }
        entries.sort_by(|a, b| a.0.cmp(&b.0));
        Ok(entries
            .into_iter()
            .map(|(name, meta)| DirEntry { name, meta })
            .collect())
    }

    async fn stat(&self, path: &str) -> Result<Meta, FsError> {
        let m = std::fs::metadata(self.local(path)).map_err(io_err)?;
        Ok(meta_of(&m))
    }

    async fn lstat(&self, path: &str) -> Result<Meta, FsError> {
        let m = std::fs::symlink_metadata(self.local(path)).map_err(io_err)?;
        Ok(meta_of(&m))
    }

    async fn exists(&self, path: &str) -> Result<bool, FsError> {
        Ok(self.local(path).exists())
    }

    async fn open_read(&self, path: &str) -> Result<TestReader, FsError> {
        let slot = self.acquire().await;
        let file = std::fs::File::open(self.local(path)).map_err(io_err)?;
        self.record_read(0);
        Ok(self.reader(file, slot))
    }

    async fn open_read_at(&self, path: &str, offset: u64) -> Result<TestReader, FsError> {
        if !self.resumable {
            return Err(FsError::new(
                ErrorKind::Unsupported,
                "resuming a download from an offset is not supported by this connection",
            ));
        }
        let slot = self.acquire().await;
        let mut file = std::fs::File::open(self.local(path)).map_err(io_err)?;
        file.seek(SeekFrom::Start(offset)).map_err(io_err)?;
        self.record_read(offset);
        Ok(self.reader(file, slot))
    }

    async fn finish_read(&self, _reader: &mut TestReader) -> Result<(), FsError> {
        Ok(())
    }

    async fn create_temp(&self, path: &str) -> Result<TestHandle, FsError> {
        let slot = self.acquire().await;
        let file = std::fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(self.local(path))
            .map_err(io_err)?;
        let planted = self.plant_on_create_temp.lock().unwrap().take();
        if let Some((p, data)) = planted {
            std::fs::write(self.local(&p), data).map_err(io_err)?;
        }
        self.record_write(0);
        Ok(self.handle(file, slot))
    }

    async fn open_write_at(&self, path: &str, offset: u64) -> Result<TestHandle, FsError> {
        if !self.resumable {
            return Err(FsError::new(
                ErrorKind::Unsupported,
                "resuming an upload from an offset is not supported by this connection",
            ));
        }
        let slot = self.acquire().await;
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .open(self.local(path))
            .map_err(io_err)?;
        file.seek(SeekFrom::Start(offset)).map_err(io_err)?;
        self.record_write(offset);
        Ok(self.handle(file, slot))
    }

    fn can_resume(&self) -> bool {
        self.resumable
    }

    async fn create_direct(
        &self,
        path: &str,
        _size: u64,
        _mode: Option<u32>,
    ) -> Result<TestHandle, FsError> {
        let slot = self.acquire().await;
        let file = std::fs::OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open(self.local(path))
            .map_err(io_err)?;
        self.record_write(0);
        Ok(self.handle(file, slot))
    }

    async fn finish(&self, handle: &mut TestHandle) -> Result<u64, FsError> {
        let m = handle.inner.metadata().await.map_err(io_err)?;
        Ok(m.len())
    }

    async fn seal(
        &self,
        handle: &mut TestHandle,
        _path: &str,
        _seal: Seal,
    ) -> Result<bool, FsError> {
        handle.inner.flush().await.map_err(io_err)?;
        handle.inner.sync_all().await.map_err(io_err)?;
        Ok(false)
    }

    async fn abort(&self, handle: &mut TestHandle) {
        let _ = handle.inner.shutdown().await;
    }

    async fn commit_free(&self, from: &str, to: &str) -> Result<bool, FsError> {
        std::fs::hard_link(self.local(from), self.local(to)).map_err(io_err)?;
        Ok(true)
    }

    async fn commit_replace(&self, from: &str, to: &str) -> Result<bool, FsError> {
        std::fs::rename(self.local(from), self.local(to)).map_err(io_err)?;
        Ok(true)
    }

    async fn rename(&self, from: &str, to: &str) -> Result<(), FsError> {
        std::fs::rename(self.local(from), self.local(to)).map_err(io_err)
    }

    async fn remove(&self, path: &str) -> Result<(), FsError> {
        if self.yield_on_remove.load(Ordering::SeqCst) {
            tokio::task::yield_now().await;
        }
        std::fs::remove_file(self.local(path)).map_err(io_err)
    }

    async fn rmdir(&self, path: &str) -> Result<(), FsError> {
        std::fs::remove_dir(self.local(path)).map_err(io_err)
    }

    async fn mkdir(&self, path: &str) -> Result<(), FsError> {
        std::fs::create_dir(self.local(path)).map_err(io_err)
    }

    async fn set_mode(&self, _path: &str, _mode: u32) -> Result<(), FsError> {
        Ok(())
    }

    fn hash<'s>(
        &'s self,
        _path: &'s str,
    ) -> Result<impl Future<Output = Result<String, NoHash>> + 's, NoHash> {
        let r: Result<std::future::Ready<Result<String, NoHash>>, NoHash> =
            Err(NoHash::Unavailable("test fs".into()));
        r
    }

    fn transferring(&self, _on: bool) {}

    async fn close(&self) {}
}

// ---------------------------------------------------------------------------------------------------------------
// Test harness helpers
// ---------------------------------------------------------------------------------------------------------------

#[allow(clippy::type_complexity)]
fn setup(
    tag: &str,
    permits: usize,
    resumable: bool,
    concurrency: usize,
) -> (
    TestFs,
    Control,
    mpsc::Sender<TransferRequest>,
    mpsc::Receiver<TransferRequest>,
    mpsc::Sender<Answer>,
    mpsc::Receiver<Answer>,
    mpsc::UnboundedReceiver<Event>,
    Box<dyn Fn(Event) + Send + Sync>,
    std::cell::Cell<bool>,
) {
    let fs = TestFs::new(tag, permits, resumable);
    let control = Control::default();
    control.concurrency.store(concurrency, Ordering::Relaxed);
    control.checksum.store(false, Ordering::Relaxed);
    let (req_tx, req_rx) = mpsc::channel(64);
    let (ans_tx, ans_rx) = mpsc::channel(64);
    let (ev_tx, ev_rx) = mpsc::unbounded_channel::<Event>();
    let notify: Box<dyn Fn(Event) + Send + Sync> = Box::new(move |e: Event| {
        let _ = ev_tx.send(e);
    });
    (
        fs,
        control,
        req_tx,
        req_rx,
        ans_tx,
        ans_rx,
        ev_rx,
        notify,
        std::cell::Cell::new(false),
    )
}

async fn next_event(ev_rx: &mut mpsc::UnboundedReceiver<Event>) -> Event {
    tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            match ev_rx.recv().await {
                Some(
                    Event::TransferProgress { .. }
                    | Event::FolderProgress { .. }
                    | Event::RemoteHost { .. },
                ) => {}
                Some(e) => return e,
                None => panic!("event channel closed"),
            }
        }
    })
    .await
    .expect("timed out waiting for an event")
}

async fn wait_until(mut cond: impl FnMut() -> bool, what: &str) {
    tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            if cond() {
                break;
            }
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("timed out waiting for {what}"));
}

fn download_req(id: u64, remote: &str, local_dir: &Path) -> TransferRequest {
    TransferRequest::Download {
        id,
        remote: remote.into(),
        local_dir: local_dir.to_path_buf(),
        answer: None,
        mode: Mode::Copy,
        folder: None,
    }
}

fn upload_req(id: u64, local: &Path, remote_dir: &str) -> TransferRequest {
    TransferRequest::Upload {
        id,
        local: local.to_path_buf(),
        remote_dir: remote_dir.into(),
        answer: None,
        mode: Mode::Copy,
        folder: None,
        direct: false,
    }
}

fn pattern(len: usize, salt: u8) -> Vec<u8> {
    (0..len)
        .map(|i| (i as u8).wrapping_mul(31).wrapping_add(salt))
        .collect()
}

fn entries(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    v.sort();
    v
}

fn record_probe(fs: &TestFs) -> mpsc::UnboundedReceiver<()> {
    let (tx, rx) = mpsc::unbounded_channel();
    *fs.probe.lock().unwrap() = Some(tx);
    rx
}

async fn wait_probe(rx: &mut mpsc::UnboundedReceiver<()>) {
    tokio::time::timeout(Duration::from_secs(10), rx.recv())
        .await
        .expect("timed out waiting for the back end")
        .expect("probe channel closed");
}

/// Waits until one chunk has already moved and the next read/write is about to start: pausing then always reports a
/// non-zero offset, never a pause observed on the very first poll.
async fn wait_moved(rx: &mut mpsc::UnboundedReceiver<()>) {
    wait_probe(rx).await;
    wait_probe(rx).await;
}

/// Collects `TransferResumed` / `TransferNotice` until `TransferDone`; returns `(resumed, notice)`.
async fn finish_resumed(
    ev_rx: &mut mpsc::UnboundedReceiver<Event>,
    id: u64,
) -> (bool, Option<String>) {
    let mut resumed = false;
    let mut notice = None;
    loop {
        match next_event(ev_rx).await {
            Event::TransferResumed { id: got, note, .. } => {
                assert_eq!(got, id);
                assert!(note.is_none(), "unexpected note: {note:?}");
                resumed = true;
            }
            Event::TransferNotice {
                id: got, message, ..
            } => {
                assert_eq!(got, id);
                notice = Some(message);
            }
            Event::TransferDone { id: got, .. } => {
                assert_eq!(got, id);
                break;
            }
            other => panic!("unexpected event {other:?}"),
        }
    }
    (resumed, notice)
}

// ---------------------------------------------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------------------------------------------

#[tokio::test]
async fn concurrency_limit_is_respected_and_n_runs() {
    let (fs, control, req_tx, req_rx, ans_tx, ans_rx, mut ev_rx, notify, ended) =
        setup("limit", 0, true, 2);
    let local = scratch("limit-local");
    let _cleanup = Cleanup(local.clone());
    let mut expected = Vec::new();
    for i in 1..=4u64 {
        let data = pattern(64 * 1024, i as u8 * 7);
        std::fs::write(fs.root().join(format!("f{i}.bin")), &data).unwrap();
        expected.push((format!("f{i}.bin"), data));
        control.register(i, 0);
    }
    let ctx = Ctx {
        fs: &fs,
        options: Options::default(),
        notify: &*notify,
        control: &control,
        report_to: None,
    };
    let engine = tree::run(&ctx, req_rx, ans_rx, &ended);
    let script = {
        let fs = &fs;
        async move {
            for i in 1..=4u64 {
                req_tx
                    .send(download_req(i, &format!("/f{i}.bin"), &local))
                    .await
                    .unwrap();
            }
            wait_until(
                || fs.in_flight.load(Ordering::SeqCst) == 2,
                "two downloads in flight",
            )
            .await;
            fs.permits.add_permits(2);
            assert_eq!(fs.peak.load(Ordering::SeqCst), 2);
            fs.permits.add_permits(4);
            let mut done = Vec::new();
            while done.len() < 4 {
                match next_event(&mut ev_rx).await {
                    Event::TransferDone { id, .. } => done.push(id),
                    other => panic!("unexpected event {other:?}"),
                }
            }
            done.sort_unstable();
            assert_eq!(done, vec![1, 2, 3, 4]);
            assert_eq!(fs.peak.load(Ordering::SeqCst), 2);
            for (name, data) in &expected {
                assert_eq!(&std::fs::read(local.join(name)).unwrap(), data, "{name}");
            }
            drop(req_tx);
            drop(ans_tx);
        }
    };
    tokio::join!(engine, script);
}

#[tokio::test]
async fn serial_backend_ignores_concurrency() {
    let (mut fs, control, req_tx, req_rx, ans_tx, ans_rx, mut ev_rx, notify, ended) =
        setup("serial", 10, true, 4);
    fs.concurrent_ops = false;
    let local = scratch("serial-local");
    let _cleanup = Cleanup(local.clone());
    let mut expected = Vec::new();
    for i in 1..=3u64 {
        let data = pattern(64 * 1024, i as u8 + 1);
        std::fs::write(fs.root().join(format!("s{i}.bin")), &data).unwrap();
        expected.push((format!("s{i}.bin"), data));
        control.register(i, 0);
    }
    let ctx = Ctx {
        fs: &fs,
        options: Options::default(),
        notify: &*notify,
        control: &control,
        report_to: None,
    };
    let engine = tree::run(&ctx, req_rx, ans_rx, &ended);
    let script = {
        let fs = &fs;
        async move {
            for i in 1..=3u64 {
                req_tx
                    .send(download_req(i, &format!("/s{i}.bin"), &local))
                    .await
                    .unwrap();
            }
            let mut done = Vec::new();
            while done.len() < 3 {
                match next_event(&mut ev_rx).await {
                    Event::TransferDone { id, .. } => done.push(id),
                    other => panic!("unexpected event {other:?}"),
                }
            }
            assert_eq!(done.len(), 3);
            assert_eq!(fs.peak.load(Ordering::SeqCst), 1);
            for (name, data) in &expected {
                assert_eq!(&std::fs::read(local.join(name)).unwrap(), data, "{name}");
            }
            drop(req_tx);
            drop(ans_tx);
        }
    };
    tokio::join!(engine, script);
}

#[tokio::test]
async fn priority_when_a_slot_frees() {
    let (fs, control, req_tx, req_rx, ans_tx, ans_rx, mut ev_rx, notify, ended) =
        setup("prio", 10, true, 1);
    let local = scratch("prio-local");
    let _cleanup = Cleanup(local.clone());
    for i in 1..=3u64 {
        std::fs::write(
            fs.root().join(format!("p{i}.bin")),
            pattern(64 * 1024, i as u8),
        )
        .unwrap();
        control.register(i, 0);
    }
    control.set_priority(2, 255);
    let ctx = Ctx {
        fs: &fs,
        options: Options::default(),
        notify: &*notify,
        control: &control,
        report_to: None,
    };
    let engine = tree::run(&ctx, req_rx, ans_rx, &ended);
    let script = async move {
        for i in 1..=3u64 {
            req_tx
                .send(download_req(i, &format!("/p{i}.bin"), &local))
                .await
                .unwrap();
        }
        let mut order = Vec::new();
        while order.len() < 3 {
            match next_event(&mut ev_rx).await {
                Event::TransferDone { id, .. } => order.push(id),
                other => panic!("unexpected event {other:?}"),
            }
        }
        assert_eq!(order, vec![2, 1, 3]);
        drop(req_tx);
        drop(ans_tx);
    };
    tokio::join!(engine, script);
}

#[tokio::test]
async fn download_pause_stops_at_offset_and_resume_continues() {
    let (fs, control, req_tx, req_rx, ans_tx, ans_rx, mut ev_rx, notify, ended) =
        setup("dpause", 10, true, 1);
    let local = scratch("dpause-local");
    let _cleanup = Cleanup(local.clone());
    let big = pattern(1024 * 1024, 3);
    std::fs::write(fs.root().join("big.bin"), &big).unwrap();
    let mut probe_rx = record_probe(&fs);
    let ctx = Ctx {
        fs: &fs,
        options: Options::default(),
        notify: &*notify,
        control: &control,
        report_to: None,
    };
    let engine = tree::run(&ctx, req_rx, ans_rx, &ended);
    let script = {
        let control = &control;
        let fs = &fs;
        async move {
            let id = 1;
            control.register(id, 0);
            req_tx
                .send(download_req(id, "/big.bin", &local))
                .await
                .unwrap();
            wait_moved(&mut probe_rx).await;
            control.set_paused(id, true);
            ans_tx.send(Answer::Pause(id)).await.unwrap();
            let (done, total) = match next_event(&mut ev_rx).await {
                Event::TransferPaused {
                    id: got,
                    done,
                    total,
                    ..
                } => {
                    assert_eq!(got, id);
                    (done, total)
                }
                other => panic!("expected TransferPaused, got {other:?}"),
            };
            assert_eq!(total, 1024 * 1024);
            assert!(done > 0 && done < total, "done = {done}");
            assert_eq!(*fs.read_offsets.lock().unwrap(), vec![0]);
            assert!(!local.join("big.bin").exists());
            let names = entries(&local);
            assert_eq!(names.len(), 1, "local entries: {names:?}");
            assert!(is_temp_name(&names[0]), "not a temp file: {names:?}");

            control.set_paused(id, false);
            ans_tx.send(Answer::Resume(id)).await.unwrap();
            match next_event(&mut ev_rx).await {
                Event::TransferResumed { id: got, note, .. } => {
                    assert_eq!(got, id);
                    assert!(note.is_none());
                }
                other => panic!("expected TransferResumed, got {other:?}"),
            }
            match next_event(&mut ev_rx).await {
                Event::TransferDone { id: got, .. } => assert_eq!(got, id),
                other => panic!("expected TransferDone, got {other:?}"),
            }
            assert_eq!(*fs.read_offsets.lock().unwrap(), vec![0, done]);
            assert_eq!(std::fs::read(local.join("big.bin")).unwrap(), big);
            assert_eq!(entries(&local), vec!["big.bin".to_string()]);
            drop(req_tx);
            drop(ans_tx);
        }
    };
    tokio::join!(engine, script);
}

#[tokio::test]
async fn upload_pause_stops_at_offset_and_resume_continues() {
    let (fs, control, req_tx, req_rx, ans_tx, ans_rx, mut ev_rx, notify, ended) =
        setup("upause", 10, true, 1);
    let local = scratch("upause-local");
    let _cleanup = Cleanup(local.clone());
    let data = pattern(1024 * 1024, 11);
    let src = local.join("big.bin");
    std::fs::write(&src, &data).unwrap();
    let root = fs.root().to_path_buf();
    let mut probe_rx = record_probe(&fs);
    let ctx = Ctx {
        fs: &fs,
        options: Options::default(),
        notify: &*notify,
        control: &control,
        report_to: None,
    };
    let engine = tree::run(&ctx, req_rx, ans_rx, &ended);
    let script = {
        let control = &control;
        let fs = &fs;
        async move {
            let id = 1;
            control.register(id, 0);
            req_tx.send(upload_req(id, &src, "/")).await.unwrap();
            wait_moved(&mut probe_rx).await;
            control.set_paused(id, true);
            ans_tx.send(Answer::Pause(id)).await.unwrap();
            let (done, total) = match next_event(&mut ev_rx).await {
                Event::TransferPaused {
                    id: got,
                    done,
                    total,
                    ..
                } => {
                    assert_eq!(got, id);
                    (done, total)
                }
                other => panic!("expected TransferPaused, got {other:?}"),
            };
            assert_eq!(total, 1024 * 1024);
            assert!(done > 0 && done < total, "done = {done}");
            assert_eq!(*fs.write_offsets.lock().unwrap(), vec![0]);
            let names = entries(&root);
            assert_eq!(names.len(), 1, "remote entries: {names:?}");
            assert!(is_temp_name(&names[0]), "not a temp file: {names:?}");

            control.set_paused(id, false);
            ans_tx.send(Answer::Resume(id)).await.unwrap();
            match next_event(&mut ev_rx).await {
                Event::TransferResumed { id: got, note, .. } => {
                    assert_eq!(got, id);
                    assert!(note.is_none());
                }
                other => panic!("expected TransferResumed, got {other:?}"),
            }
            match next_event(&mut ev_rx).await {
                Event::TransferDone { id: got, .. } => assert_eq!(got, id),
                other => panic!("expected TransferDone, got {other:?}"),
            }
            assert_eq!(*fs.write_offsets.lock().unwrap(), vec![0, done]);
            assert_eq!(std::fs::read(root.join("big.bin")).unwrap(), data);
            assert_eq!(entries(&root), vec!["big.bin".to_string()]);
            drop(req_tx);
            drop(ans_tx);
        }
    };
    tokio::join!(engine, script);
}

#[tokio::test]
async fn download_resume_after_source_changed_restarts_from_zero() {
    let (fs, control, req_tx, req_rx, ans_tx, ans_rx, mut ev_rx, notify, ended) =
        setup("changed", 10, true, 1);
    let local = scratch("changed-local");
    let _cleanup = Cleanup(local.clone());
    let original = pattern(1024 * 1024, 3);
    let remote = fs.root().join("big.bin");
    std::fs::write(&remote, &original).unwrap();
    let mut probe_rx = record_probe(&fs);
    let ctx = Ctx {
        fs: &fs,
        options: Options::default(),
        notify: &*notify,
        control: &control,
        report_to: None,
    };
    let engine = tree::run(&ctx, req_rx, ans_rx, &ended);
    let script = {
        let control = &control;
        let fs = &fs;
        async move {
            let id = 1;
            control.register(id, 0);
            req_tx
                .send(download_req(id, "/big.bin", &local))
                .await
                .unwrap();
            wait_moved(&mut probe_rx).await;
            control.set_paused(id, true);
            ans_tx.send(Answer::Pause(id)).await.unwrap();
            match next_event(&mut ev_rx).await {
                Event::TransferPaused {
                    id: got,
                    done,
                    total,
                    ..
                } => {
                    assert_eq!(got, id);
                    assert_eq!(total, 1024 * 1024);
                    assert!(done > 0 && done < total, "done = {done}");
                }
                other => panic!("expected TransferPaused, got {other:?}"),
            }
            // Different content (and length, so the change is seen whatever the timestamp resolution).
            let replacement = pattern(700 * 1024, 99);
            std::fs::write(&remote, &replacement).unwrap();
            control.set_paused(id, false);
            ans_tx.send(Answer::Resume(id)).await.unwrap();
            let (resumed, notice) = finish_resumed(&mut ev_rx, id).await;
            assert!(resumed);
            let message = notice.expect("a notice about the restart");
            assert!(message.contains("source changed"), "{message}");
            assert_eq!(std::fs::read(local.join("big.bin")).unwrap(), replacement);
            let offsets = fs.read_offsets.lock().unwrap().clone();
            assert_eq!(offsets.last(), Some(&0), "{offsets:?}");
            assert!(offsets.iter().all(|&o| o == 0), "{offsets:?}");
            assert_eq!(entries(&local), vec!["big.bin".to_string()]);
            drop(req_tx);
            drop(ans_tx);
        }
    };
    tokio::join!(engine, script);
}

#[tokio::test]
async fn upload_resume_after_temp_removed_restarts_from_zero() {
    let (fs, control, req_tx, req_rx, ans_tx, ans_rx, mut ev_rx, notify, ended) =
        setup("notemp", 10, true, 1);
    let local = scratch("notemp-local");
    let _cleanup = Cleanup(local.clone());
    let data = pattern(1024 * 1024, 17);
    let src = local.join("big.bin");
    std::fs::write(&src, &data).unwrap();
    let root = fs.root().to_path_buf();
    let mut probe_rx = record_probe(&fs);
    let ctx = Ctx {
        fs: &fs,
        options: Options::default(),
        notify: &*notify,
        control: &control,
        report_to: None,
    };
    let engine = tree::run(&ctx, req_rx, ans_rx, &ended);
    let control = &control;
    let script = async move {
        let id = 1;
        control.register(id, 0);
        req_tx.send(upload_req(id, &src, "/")).await.unwrap();
        wait_moved(&mut probe_rx).await;
        control.set_paused(id, true);
        ans_tx.send(Answer::Pause(id)).await.unwrap();
        match next_event(&mut ev_rx).await {
            Event::TransferPaused {
                id: got,
                done,
                total,
                ..
            } => {
                assert_eq!(got, id);
                assert_eq!(total, 1024 * 1024);
                assert!(done > 0 && done < total, "done = {done}");
            }
            other => panic!("expected TransferPaused, got {other:?}"),
        }
        let names = entries(&root);
        assert_eq!(names.len(), 1, "remote entries: {names:?}");
        assert!(is_temp_name(&names[0]), "not a temp file: {names:?}");
        std::fs::remove_file(root.join(&names[0])).unwrap();

        control.set_paused(id, false);
        ans_tx.send(Answer::Resume(id)).await.unwrap();
        let (resumed, notice) = finish_resumed(&mut ev_rx, id).await;
        assert!(resumed);
        let message = notice.expect("a notice about the restart");
        assert!(message.contains("missing"), "{message}");
        assert_eq!(std::fs::read(root.join("big.bin")).unwrap(), data);
        assert_eq!(entries(&root), vec!["big.bin".to_string()]);
        drop(req_tx);
        drop(ans_tx);
    };
    tokio::join!(engine, script);
}

#[tokio::test]
async fn cancel_while_paused_removes_temp() {
    let (fs, control, req_tx, req_rx, ans_tx, ans_rx, mut ev_rx, notify, ended) =
        setup("cancel", 10, true, 1);
    let base = scratch("cancel-local");
    let _cleanup = Cleanup(base.clone());
    let dl_dir = base.join("dl");
    let up_dir = base.join("up");
    std::fs::create_dir_all(&dl_dir).unwrap();
    std::fs::create_dir_all(&up_dir).unwrap();
    std::fs::write(fs.root().join("big.bin"), pattern(1024 * 1024, 21)).unwrap();
    let up_src = up_dir.join("up.bin");
    std::fs::write(&up_src, pattern(1024 * 1024, 22)).unwrap();
    let root = fs.root().to_path_buf();
    let mut probe_rx = record_probe(&fs);
    let ctx = Ctx {
        fs: &fs,
        options: Options::default(),
        notify: &*notify,
        control: &control,
        report_to: None,
    };
    let engine = tree::run(&ctx, req_rx, ans_rx, &ended);
    let control = &control;
    let script = async move {
        // Download paused, then cancelled: its local temporary file is removed.
        let id = 1;
        control.register(id, 0);
        req_tx
            .send(download_req(id, "/big.bin", &dl_dir))
            .await
            .unwrap();
        wait_moved(&mut probe_rx).await;
        control.set_paused(id, true);
        ans_tx.send(Answer::Pause(id)).await.unwrap();
        match next_event(&mut ev_rx).await {
            Event::TransferPaused {
                id: got,
                done,
                total,
                ..
            } => {
                assert_eq!(got, id);
                assert_eq!(total, 1024 * 1024);
                assert!(done > 0 && done < total, "done = {done}");
            }
            other => panic!("expected TransferPaused, got {other:?}"),
        }
        control.cancel(id);
        ans_tx.send(Answer::Cancel(id)).await.unwrap();
        match next_event(&mut ev_rx).await {
            Event::TransferCancelled { id: got, .. } => assert_eq!(got, id),
            other => panic!("expected TransferCancelled, got {other:?}"),
        }
        assert!(entries(&dl_dir).is_empty(), "{:?}", entries(&dl_dir));

        // Upload paused, then cancelled: its remote temporary file is removed, nothing else is touched.
        let id = 2;
        control.register(id, 0);
        req_tx.send(upload_req(id, &up_src, "/")).await.unwrap();
        wait_moved(&mut probe_rx).await;
        control.set_paused(id, true);
        ans_tx.send(Answer::Pause(id)).await.unwrap();
        match next_event(&mut ev_rx).await {
            Event::TransferPaused {
                id: got,
                done,
                total,
                ..
            } => {
                assert_eq!(got, id);
                assert_eq!(total, 1024 * 1024);
                assert!(done > 0 && done < total, "done = {done}");
            }
            other => panic!("expected TransferPaused, got {other:?}"),
        }
        control.cancel(id);
        ans_tx.send(Answer::Cancel(id)).await.unwrap();
        match next_event(&mut ev_rx).await {
            Event::TransferCancelled { id: got, .. } => assert_eq!(got, id),
            other => panic!("expected TransferCancelled, got {other:?}"),
        }
        assert_eq!(entries(&root), vec!["big.bin".to_string()]);
        drop(req_tx);
        drop(ans_tx);
    };
    tokio::join!(engine, script);
}

#[tokio::test]
async fn paused_transfer_does_not_block_the_queue() {
    let (fs, control, req_tx, req_rx, ans_tx, ans_rx, mut ev_rx, notify, ended) =
        setup("block", 10, true, 1);
    let local = scratch("block-local");
    let _cleanup = Cleanup(local.clone());
    let big = pattern(1024 * 1024, 31);
    let small = pattern(64 * 1024, 32);
    std::fs::write(fs.root().join("big.bin"), &big).unwrap();
    std::fs::write(fs.root().join("small.bin"), &small).unwrap();
    let mut probe_rx = record_probe(&fs);
    let ctx = Ctx {
        fs: &fs,
        options: Options::default(),
        notify: &*notify,
        control: &control,
        report_to: None,
    };
    let engine = tree::run(&ctx, req_rx, ans_rx, &ended);
    let control = &control;
    let script = async move {
        let (a, b) = (1, 2);
        control.register(a, 0);
        control.register(b, 0);
        req_tx
            .send(download_req(a, "/big.bin", &local))
            .await
            .unwrap();
        wait_moved(&mut probe_rx).await;
        control.set_paused(a, true);
        ans_tx.send(Answer::Pause(a)).await.unwrap();
        match next_event(&mut ev_rx).await {
            Event::TransferPaused {
                id: got,
                done,
                total,
                ..
            } => {
                assert_eq!(got, a);
                assert_eq!(total, 1024 * 1024);
                assert!(done > 0 && done < total, "done = {done}");
            }
            other => panic!("expected TransferPaused, got {other:?}"),
        }
        req_tx
            .send(download_req(b, "/small.bin", &local))
            .await
            .unwrap();
        match next_event(&mut ev_rx).await {
            Event::TransferDone { id: got, .. } => assert_eq!(got, b, "B runs while A is paused"),
            other => panic!("expected TransferDone for B, got {other:?}"),
        }
        assert_eq!(std::fs::read(local.join("small.bin")).unwrap(), small);

        control.set_paused(a, false);
        ans_tx.send(Answer::Resume(a)).await.unwrap();
        let (resumed, notice) = finish_resumed(&mut ev_rx, a).await;
        assert!(resumed);
        assert!(notice.is_none(), "{notice:?}");
        assert_eq!(std::fs::read(local.join("big.bin")).unwrap(), big);
        assert_eq!(
            entries(&local),
            vec!["big.bin".to_string(), "small.bin".to_string()]
        );
        drop(req_tx);
        drop(ans_tx);
    };
    tokio::join!(engine, script);
}

#[tokio::test]
async fn queued_pause_waits_for_resume() {
    let (fs, control, req_tx, req_rx, ans_tx, ans_rx, mut ev_rx, notify, ended) =
        setup("queued", 10, true, 1);
    let local = scratch("queued-local");
    let _cleanup = Cleanup(local.clone());
    let big = pattern(1024 * 1024, 41);
    let small = pattern(64 * 1024, 42);
    std::fs::write(fs.root().join("big.bin"), &big).unwrap();
    std::fs::write(fs.root().join("small.bin"), &small).unwrap();
    let mut probe_rx = record_probe(&fs);
    let ctx = Ctx {
        fs: &fs,
        options: Options::default(),
        notify: &*notify,
        control: &control,
        report_to: None,
    };
    let engine = tree::run(&ctx, req_rx, ans_rx, &ended);
    let script = {
        let control = &control;
        let fs = &fs;
        async move {
            let (a, b) = (1, 2);
            control.register(a, 0);
            control.register(b, 0);
            req_tx
                .send(download_req(a, "/big.bin", &local))
                .await
                .unwrap();
            req_tx
                .send(download_req(b, "/small.bin", &local))
                .await
                .unwrap();
            wait_probe(&mut probe_rx).await;
            control.set_paused(b, true);
            ans_tx.send(Answer::Pause(b)).await.unwrap();
            let mut paused_b = false;
            let mut done_a = false;
            while !paused_b || !done_a {
                match next_event(&mut ev_rx).await {
                    Event::TransferPaused {
                        id: got,
                        done,
                        total,
                        ..
                    } => {
                        assert_eq!(got, b);
                        assert_eq!((done, total), (0, 0));
                        paused_b = true;
                    }
                    Event::TransferDone { id: got, .. } => {
                        assert_eq!(got, a);
                        done_a = true;
                    }
                    other => panic!("unexpected event {other:?}"),
                }
            }
            for _ in 0..20 {
                tokio::task::yield_now().await;
            }
            assert_eq!(
                fs.read_offsets.lock().unwrap().len(),
                1,
                "B must not have started while paused: {:?}",
                fs.read_offsets.lock().unwrap()
            );
            control.set_paused(b, false);
            ans_tx.send(Answer::Resume(b)).await.unwrap();
            let (resumed, notice) = finish_resumed(&mut ev_rx, b).await;
            assert!(resumed);
            assert!(notice.is_none(), "{notice:?}");
            assert_eq!(std::fs::read(local.join("big.bin")).unwrap(), big);
            assert_eq!(std::fs::read(local.join("small.bin")).unwrap(), small);
            assert_eq!(
                entries(&local),
                vec!["big.bin".to_string(), "small.bin".to_string()]
            );
            drop(req_tx);
            drop(ans_tx);
        }
    };
    tokio::join!(engine, script);
}

#[tokio::test]
async fn resume_on_backend_without_offsets_restarts_from_zero() {
    let (fs, control, req_tx, req_rx, ans_tx, ans_rx, mut ev_rx, notify, ended) =
        setup("nooffset", 10, false, 1);
    let local = scratch("nooffset-local");
    let _cleanup = Cleanup(local.clone());
    let data = pattern(1024 * 1024, 51);
    std::fs::write(fs.root().join("big.bin"), &data).unwrap();
    let mut probe_rx = record_probe(&fs);
    let ctx = Ctx {
        fs: &fs,
        options: Options::default(),
        notify: &*notify,
        control: &control,
        report_to: None,
    };
    let engine = tree::run(&ctx, req_rx, ans_rx, &ended);
    let script = {
        let control = &control;
        let fs = &fs;
        async move {
            let id = 1;
            control.register(id, 0);
            req_tx
                .send(download_req(id, "/big.bin", &local))
                .await
                .unwrap();
            wait_moved(&mut probe_rx).await;
            control.set_paused(id, true);
            ans_tx.send(Answer::Pause(id)).await.unwrap();
            match next_event(&mut ev_rx).await {
                Event::TransferPaused {
                    id: got,
                    done,
                    total,
                    ..
                } => {
                    assert_eq!(got, id);
                    assert_eq!(total, 1024 * 1024);
                    assert!(done > 0 && done < total, "done = {done}");
                }
                other => panic!("expected TransferPaused, got {other:?}"),
            }
            control.set_paused(id, false);
            ans_tx.send(Answer::Resume(id)).await.unwrap();
            let (resumed, notice) = finish_resumed(&mut ev_rx, id).await;
            assert!(resumed);
            let message = notice.expect("a notice about the restart");
            assert!(message.contains("can't resume from an offset"), "{message}");
            assert_eq!(std::fs::read(local.join("big.bin")).unwrap(), data);
            assert!(fs.read_offsets.lock().unwrap().is_empty());
            assert_eq!(entries(&local), vec!["big.bin".to_string()]);
            drop(req_tx);
            drop(ans_tx);
        }
    };
    tokio::join!(engine, script);
}

#[tokio::test]
async fn bandwidth_is_shared_with_concurrency() {
    let (fs, control, req_tx, req_rx, ans_tx, ans_rx, mut ev_rx, notify, ended) =
        setup("bw", 10, true, 2);
    control.bandwidth_bps.store(4 << 20, Ordering::Relaxed);
    let local = scratch("bw-local");
    let _cleanup = Cleanup(local.clone());
    let d1 = pattern(512 * 1024, 61);
    let d2 = pattern(512 * 1024, 62);
    std::fs::write(fs.root().join("b1.bin"), &d1).unwrap();
    std::fs::write(fs.root().join("b2.bin"), &d2).unwrap();
    control.register(1, 0);
    control.register(2, 0);
    let ctx = Ctx {
        fs: &fs,
        options: Options::default(),
        notify: &*notify,
        control: &control,
        report_to: None,
    };
    let engine = tree::run(&ctx, req_rx, ans_rx, &ended);
    let script = async move {
        let started = std::time::Instant::now();
        req_tx
            .send(download_req(1, "/b1.bin", &local))
            .await
            .unwrap();
        req_tx
            .send(download_req(2, "/b2.bin", &local))
            .await
            .unwrap();
        let mut done = Vec::new();
        while done.len() < 2 {
            match next_event(&mut ev_rx).await {
                Event::TransferDone { id, .. } => done.push(id),
                other => panic!("unexpected event {other:?}"),
            }
        }
        let elapsed = started.elapsed();
        assert!(
            elapsed >= Duration::from_millis(200),
            "shared budget should take ~250 ms, took {elapsed:?}"
        );
        assert!(elapsed <= Duration::from_secs(5), "took {elapsed:?}");
        done.sort_unstable();
        assert_eq!(done, vec![1, 2]);
        assert_eq!(std::fs::read(local.join("b1.bin")).unwrap(), d1);
        assert_eq!(std::fs::read(local.join("b2.bin")).unwrap(), d2);
        drop(req_tx);
        drop(ans_tx);
    };
    tokio::join!(engine, script);
}

#[tokio::test]
async fn conflict_answer_before_parking_is_not_lost() {
    let (fs, control, req_tx, req_rx, ans_tx, ans_rx, mut ev_rx, notify, ended) =
        setup("parkrace", 10, true, 1);
    let local = scratch("parkrace-local");
    let _cleanup = Cleanup(local.clone());
    let local_file = local.join("late.txt");
    std::fs::write(&local_file, b"mine").unwrap();
    fs.yield_on_remove.store(true, Ordering::SeqCst);
    let ctx = Ctx {
        fs: &fs,
        options: Options::default(),
        notify: &*notify,
        control: &control,
        report_to: None,
    };
    let engine = tree::run(&ctx, req_rx, ans_rx, &ended);
    let script = {
        let fs = &fs;
        let control = &control;
        async move {
            for id in 1..=30u64 {
                let _ = std::fs::remove_file(fs.local("/late.txt"));
                *fs.plant_on_create_temp.lock().unwrap() =
                    Some(("/late.txt".into(), b"someone else's".to_vec()));
                control.register(id, 0);
                req_tx.send(upload_req(id, &local_file, "/")).await.unwrap();
                match next_event(&mut ev_rx).await {
                    Event::Conflict {
                        id: cid, target, ..
                    } => {
                        assert_eq!(cid, id);
                        assert_eq!(target, "/late.txt");
                    }
                    other => panic!("iteration {id}: expected Conflict, got {other:?}"),
                }
                // Sent while the failed attempt is still cleaning up its temporary file, before it parks.
                ans_tx
                    .send(Answer::Resolve {
                        id,
                        choice: ConflictChoice::Skip,
                        apply_all: false,
                    })
                    .await
                    .unwrap();
                match next_event(&mut ev_rx).await {
                    Event::TransferSkipped { id: eid, .. } => assert_eq!(eid, id),
                    other => panic!("iteration {id}: expected TransferSkipped, got {other:?}"),
                }
                assert_eq!(
                    std::fs::read(fs.local("/late.txt")).unwrap(),
                    b"someone else's"
                );
                assert_eq!(entries(fs.root()), vec!["late.txt".to_string()]);
            }
            drop(req_tx);
            drop(ans_tx);
        }
    };
    tokio::join!(engine, script);
}
