//! ConPTY (pseudo-console) PTY path for Windows, with an [`Observer`] chain that sees every chunk of the child's
//! output before any VT parser does — mirroring `MyTerm-pty-tap` on Unix.
//!
//! This crate creates the pseudo-console directly via `CreatePseudoConsole` / `CreateProcessW`, wraps the anonymous
//! pipes in an observer-tap reader, and owns all handles (including the `HPCON` and the child process handle),
//! closing them on drop.
//!
//! [`EventedConpty`] plugs that PTY into `alacritty_terminal`'s `EventLoop` (its `EventedReadWrite`, `EventedPty` and
//! `OnResize` traits): a pump thread reads the output pipe in blocking mode, hands every chunk to the observer and
//! posts readiness to the event loop's IOCP poller. [`ConptySession`] is the simple blocking/non-blocking API used by
//! integration tests that launch a real Windows shell and check OSC 7, session logging and cold-tier capture on the
//! raw bytes.

#![allow(clippy::upper_case_acronyms, non_snake_case)]

use std::io::{self, Read, Write};
use std::os::raw::c_void;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::ExitStatus;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, mpsc};
use std::thread::JoinHandle;

use alacritty_terminal::event::{OnResize, WindowSize};
use alacritty_terminal::tty::{
    ChildEvent, EventedPty, EventedReadWrite, PTY_CHILD_EVENT_TOKEN, PTY_READ_WRITE_TOKEN,
};
use polling::os::iocp::{CompletionPacket, PollerIocpExt};
use polling::{Event, PollMode, Poller};

type HANDLE = *mut c_void;
type HPCON = *mut c_void;
type BOOL = i32;
type HRESULT = i32;

const S_OK: HRESULT = 0;
const INFINITE: u32 = 0xFFFFFFFF;
const STILL_ACTIVE: u32 = 259;

const EXTENDED_STARTUPINFO_PRESENT: u32 = 0x00080000;
const CREATE_UNICODE_ENVIRONMENT: u32 = 0x00000400;
const STARTF_USESTDHANDLES: u32 = 0x00000100;
/// PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE = 0x00020016 (windows-sys: 131094).
const PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE: usize = 0x00020016;
const PIPE_NOWAIT: u32 = 0x00000001;
const ERROR_NO_DATA: u32 = 232;
const DUPLICATE_SAME_ACCESS: u32 = 0x00000002;

/// Bytes that may wait in the pump buffer before the pump stops reading until the event loop drains them.
const MAX_PUMP_BUFFER: usize = 2 * 1024 * 1024;

#[repr(C)]
#[derive(Clone, Copy)]
struct COORD {
    X: i16,
    Y: i16,
}

#[repr(C)]
struct SECURITY_ATTRIBUTES {
    n_length: u32,
    lp_security_descriptor: *mut c_void,
    b_inherit_handle: i32,
}

#[repr(C)]
struct STARTUPINFOW {
    cb: u32,
    lp_reserved: *mut u16,
    lp_desktop: *mut u16,
    lp_title: *mut u16,
    dw_x: u32,
    dw_y: u32,
    dw_x_size: u32,
    dw_y_size: u32,
    dw_x_count_chars: u32,
    dw_y_count_chars: u32,
    dw_fill_attribute: u32,
    dw_flags: u32,
    w_show_window: u16,
    cb_reserved2: u16,
    lp_reserved2: *mut u8,
    h_std_input: HANDLE,
    h_std_output: HANDLE,
    h_std_error: HANDLE,
}

#[repr(C)]
struct STARTUPINFOEXW {
    startup_info: STARTUPINFOW,
    lp_attribute_list: *mut c_void,
}

#[repr(C)]
struct PROCESS_INFORMATION {
    h_process: HANDLE,
    h_thread: HANDLE,
    dw_process_id: u32,
    dw_thread_id: u32,
}

unsafe extern "system" {
    fn LoadLibraryW(lp_lib_file_name: *const u16) -> *mut c_void;
    fn GetProcAddress(h_module: *mut c_void, lp_proc_name: *const i8) -> *mut c_void;
    fn CreatePipe(
        h_read_pipe: *mut HANDLE,
        h_write_pipe: *mut HANDLE,
        lp_pipe_attributes: *const SECURITY_ATTRIBUTES,
        n_size: u32,
    ) -> BOOL;
    fn SetHandleInformation(h_object: HANDLE, dw_mask: u32, dw_flags: u32) -> BOOL;
    fn CloseHandle(h_object: HANDLE) -> BOOL;
    fn CreatePseudoConsole(
        dw_size: COORD,
        h_input: HANDLE,
        h_output: HANDLE,
        dw_flags: u32,
        ph_pc: *mut HPCON,
    ) -> HRESULT;
    fn ResizePseudoConsole(h_pc: HPCON, dw_size: COORD) -> HRESULT;
    fn ClosePseudoConsole(h_pc: HPCON);
    fn SetNamedPipeHandleState(
        h_named_pipe: HANDLE,
        lp_mode: *mut u32,
        lp_max_collection_count: *mut u32,
        lp_collect_data_timeout: *mut u32,
    ) -> BOOL;
    fn CreateProcessW(
        lp_application_name: *const u16,
        lp_command_line: *mut u16,
        lp_process_attributes: *const SECURITY_ATTRIBUTES,
        lp_thread_attributes: *const SECURITY_ATTRIBUTES,
        b_inherit_handles: BOOL,
        dw_creation_flags: u32,
        lp_environment: *mut c_void,
        lp_current_directory: *const u16,
        lp_startup_info: *const STARTUPINFOEXW,
        lp_process_information: *mut PROCESS_INFORMATION,
    ) -> BOOL;
    fn ReadFile(
        h_file: HANDLE,
        lp_buffer: *mut u8,
        n_number_of_bytes_to_read: u32,
        lp_number_of_bytes_read: *mut u32,
        lp_overlapped: *mut c_void,
    ) -> BOOL;
    fn WriteFile(
        h_file: HANDLE,
        lp_buffer: *const u8,
        n_number_of_bytes_to_write: u32,
        lp_number_of_bytes_written: *mut u32,
        lp_overlapped: *mut c_void,
    ) -> BOOL;
    fn WaitForSingleObject(h_handle: HANDLE, dw_milliseconds: u32) -> u32;
    fn GetExitCodeProcess(h_process: HANDLE, lp_exit_code: *mut u32) -> BOOL;
    fn GetCurrentProcess() -> HANDLE;
    fn DuplicateHandle(
        h_source_process_handle: HANDLE,
        h_source_handle: HANDLE,
        h_target_process_handle: HANDLE,
        lp_target_handle: *mut HANDLE,
        dw_desired_access: u32,
        b_inherit_handle: BOOL,
        dw_options: u32,
    ) -> BOOL;
    fn InitializeProcThreadAttributeList(
        lp_attribute_list: *mut c_void,
        dw_attribute_count: u32,
        dw_flags: u32,
        lp_size: *mut usize,
    ) -> BOOL;
    fn UpdateProcThreadAttribute(
        lp_attribute_list: *mut c_void,
        dw_flags: u32,
        attribute: *mut c_void,
        lp_value: *mut c_void,
        cb_size: usize,
        lp_previous_value: *mut c_void,
        lp_return_size: *mut c_void,
    ) -> BOOL;
}

type CreatePseudoConsoleFn =
    unsafe extern "system" fn(COORD, HANDLE, HANDLE, u32, *mut HPCON) -> HRESULT;
type ResizePseudoConsoleFn = unsafe extern "system" fn(HPCON, COORD) -> HRESULT;
type ClosePseudoConsoleFn = unsafe extern "system" fn(HPCON);

struct ConptyApi {
    create: CreatePseudoConsoleFn,
    resize: ResizePseudoConsoleFn,
    close: ClosePseudoConsoleFn,
}

impl ConptyApi {
    fn new() -> io::Result<Self> {
        unsafe {
            let conpty_dll: Vec<u16> = std::ffi::OsStr::new("conpty.dll")
                .encode_wide()
                .chain(Some(0))
                .collect();
            let hmodule = LoadLibraryW(conpty_dll.as_ptr());
            if hmodule.is_null() {
                return Ok(Self {
                    create: CreatePseudoConsole,
                    resize: ResizePseudoConsole,
                    close: ClosePseudoConsole,
                });
            }
            let create = GetProcAddress(hmodule, c"CreatePseudoConsole".as_ptr());
            let resize = GetProcAddress(hmodule, c"ResizePseudoConsole".as_ptr());
            let close = GetProcAddress(hmodule, c"ClosePseudoConsole".as_ptr());
            if create.is_null() || resize.is_null() || close.is_null() {
                return Ok(Self {
                    create: CreatePseudoConsole,
                    resize: ResizePseudoConsole,
                    close: ClosePseudoConsole,
                });
            }
            Ok(Self {
                create: std::mem::transmute::<*mut c_void, CreatePseudoConsoleFn>(create),
                resize: std::mem::transmute::<*mut c_void, ResizePseudoConsoleFn>(resize),
                close: std::mem::transmute::<*mut c_void, ClosePseudoConsoleFn>(close),
            })
        }
    }
}

/// RAII pseudoconsole handle.
struct Conpty {
    handle: HPCON,
    api: ConptyApi,
}

// The ConPTY handle can be used from another thread (it is only closed on drop).
unsafe impl Send for Conpty {}

impl Conpty {
    fn resize(&self, cols: u16, rows: u16) -> io::Result<()> {
        let size = COORD {
            X: cols.max(2) as i16,
            Y: rows.max(1) as i16,
        };
        let result = unsafe { (self.api.resize)(self.handle, size) };
        if result != S_OK {
            return Err(io::Error::other(format!(
                "ResizePseudoConsole failed: 0x{:08X}",
                result
            )));
        }
        Ok(())
    }
}

impl Drop for Conpty {
    fn drop(&mut self) {
        // Blocks until the output pipe is drained: the pump thread keeps reading while this runs (see
        // `EventedConpty::drop`), so it must never be dropped while the pipe is unread.
        unsafe { (self.api.close)(self.handle) }
    }
}

/// How to start the shell inside the pseudo-console.
#[derive(Debug, Clone)]
pub struct ConptyOptions {
    /// Program and, if given, its arguments are joined into one command line with Windows quoting rules.
    pub program: String,
    pub args: Vec<String>,
    pub cwd: Option<PathBuf>,
    /// Environment overrides; the rest of the current process environment is inherited.
    pub env: Vec<(String, String)>,
    pub cols: u16,
    pub rows: u16,
}

impl Default for ConptyOptions {
    fn default() -> Self {
        Self {
            program: "powershell".into(),
            args: Vec::new(),
            cwd: None,
            env: Vec::new(),
            cols: 80,
            rows: 24,
        }
    }
}

/// Quotes one argument with the standard Windows C runtime rules (same as alacritty's command line builder).
fn push_escaped_arg(cmd: &mut String, arg: &str) {
    let arg_bytes = arg.as_bytes();
    let quote = arg_bytes.iter().any(|c| *c == b' ' || *c == b'\t') || arg_bytes.is_empty();
    if quote {
        cmd.push('"');
    }
    let mut backslashes: usize = 0;
    for x in arg.chars() {
        if x == '\\' {
            backslashes += 1;
        } else {
            if x == '"' {
                cmd.extend((0..=backslashes).map(|_| '\\'));
            }
            backslashes = 0;
            cmd.push(x);
        }
    }
    if quote {
        cmd.extend((0..backslashes).map(|_| '\\'));
        cmd.push('"');
    }
}

fn build_cmdline(program: &str, args: &[String]) -> String {
    let mut cmd = String::new();
    cmd.push_str(program);
    for arg in args {
        cmd.push(' ');
        push_escaped_arg(&mut cmd, arg);
    }
    cmd
}

/// Builds a Windows environment block (custom entries first, then the inherited environment without duplicates).
/// `None` when there are no overrides: the child simply inherits the parent's environment.
fn environment_block(env: &[(String, String)]) -> Option<Vec<u16>> {
    if env.is_empty() {
        return None;
    }
    let mut block = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut push = |key: &std::ffi::OsStr, value: &std::ffi::OsStr| {
        block.extend(key.encode_wide());
        block.push('=' as u16);
        block.extend(value.encode_wide());
        block.push(0);
    };
    for (key, value) in env {
        let key_os = std::ffi::OsStr::new(key);
        if seen.insert(key_os.to_ascii_uppercase()) {
            push(key_os, std::ffi::OsStr::new(value));
        }
    }
    for (key, value) in std::env::vars_os() {
        if seen.insert(key.to_ascii_uppercase()) {
            push(&key, &value);
        }
    }
    block.push(0);
    Some(block)
}

/// Sees the PTY output, chunk by chunk, in stream order, exactly once, before any VT parser does.
///
/// Contract: cheap, must not block, must not allocate per byte.
pub trait Observer: Send + 'static {
    /// What became of one chunk:
    /// - [`Verdict::Pass`]`(n)`: the consumer gets the first `n` bytes; the observer may have rewritten them in place.
    /// - [`Verdict::Parsed`]: the observer parsed the chunk itself; nothing goes to the consumer.
    /// - [`Verdict::Taken`]: nothing for any consumer; the read yields `WouldBlock` at once.
    fn observe(&mut self, bytes: &mut [u8]) -> Verdict;
    /// Called once per read call that parsed bytes, before it returns.
    fn consumed(&mut self) {}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Pass(usize),
    Parsed,
    Taken,
}

/// A read pipe that passes every chunk through an [`Observer`] before returning bytes to the caller.
pub struct TapReader<O, R> {
    source: R,
    observer: O,
}

impl<O: Observer, R: Read> TapReader<O, R> {
    pub fn new(source: R, observer: O) -> Self {
        Self { source, observer }
    }
}

impl<O: Observer, R: Read> Read for TapReader<O, R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        // Read a chunk from the kernel, at most as many bytes as the caller can take.
        let mut tmp = [0u8; 65536];
        let cap = buf.len().min(tmp.len());
        if cap == 0 {
            return Ok(0);
        }
        let n = self.source.read(&mut tmp[..cap])?;
        if n == 0 {
            return Ok(0);
        }

        // Pass through the observer: the consumer gets the first `keep` bytes of the chunk.
        match self.observer.observe(&mut tmp[..n]) {
            Verdict::Pass(keep) => {
                let keep = keep.min(n);
                buf[..keep].copy_from_slice(&tmp[..keep]);
                Ok(keep)
            }
            Verdict::Parsed => {
                self.observer.consumed();
                Err(io::ErrorKind::WouldBlock.into())
            }
            Verdict::Taken => Err(io::ErrorKind::WouldBlock.into()),
        }
    }
}

/// A write pipe: thin wrapper over an anonymous pipe write handle.
pub struct ConInWriter {
    handle: HANDLE,
}

// The pipe handle is owned by this writer and closed on drop; it is safe to move between threads.
unsafe impl Send for ConInWriter {}

impl ConInWriter {
    pub fn new(handle: HANDLE) -> Self {
        Self { handle }
    }
}

impl Drop for ConInWriter {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe {
                CloseHandle(self.handle);
            }
        }
    }
}

impl Write for ConInWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        unsafe {
            let mut written: u32 = 0;
            let rc = WriteFile(
                self.handle,
                buf.as_ptr(),
                buf.len() as u32,
                &mut written,
                std::ptr::null_mut(),
            );
            if rc == 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(written as usize)
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Read for ConInWriter {
    fn read(&mut self, _buf: &mut [u8]) -> io::Result<usize> {
        Err(io::ErrorKind::InvalidInput.into())
    }
}

/// A read pipe: thin wrapper over an anonymous pipe read handle.
pub struct ConOutReader {
    handle: HANDLE,
}

// The pipe handle is owned by this reader and closed on drop; it is safe to move between threads.
unsafe impl Send for ConOutReader {}

impl ConOutReader {
    pub fn new(handle: HANDLE) -> Self {
        Self { handle }
    }
}

impl Drop for ConOutReader {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe {
                CloseHandle(self.handle);
            }
        }
    }
}

impl Read for ConOutReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        unsafe {
            let mut read: u32 = 0;
            let rc = ReadFile(
                self.handle,
                buf.as_mut_ptr(),
                buf.len() as u32,
                &mut read,
                std::ptr::null_mut(),
            );
            if rc == 0 {
                let err = io::Error::last_os_error();
                if err.raw_os_error() == Some(ERROR_NO_DATA as i32) {
                    return Err(io::ErrorKind::WouldBlock.into());
                }
                return Err(err);
            }
            Ok(read as usize)
        }
    }
}

impl Write for ConOutReader {
    fn write(&mut self, _buf: &[u8]) -> io::Result<usize> {
        Err(io::ErrorKind::InvalidInput.into())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Opaque handle wrapper that is `Send` even though `HANDLE` (*mut c_void) is not.
/// Safe: the handle is owned by exactly one thread at a time, and closed on drop.
struct SendHandle(HANDLE);

unsafe impl Send for SendHandle {}

impl SendHandle {
    fn wait(&self) {
        unsafe {
            WaitForSingleObject(self.0, INFINITE);
        }
    }
    fn exit_code(&self) -> Option<i32> {
        unsafe {
            let mut code: u32 = 0;
            if GetExitCodeProcess(self.0, &mut code) == 0 {
                return None;
            }
            if code == STILL_ACTIVE {
                return None;
            }
            Some(code as i32)
        }
    }
}

impl Drop for SendHandle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                CloseHandle(self.0);
            }
        }
    }
}

fn duplicate_handle(handle: HANDLE) -> io::Result<HANDLE> {
    let mut dup: HANDLE = std::ptr::null_mut();
    let ok = unsafe {
        DuplicateHandle(
            GetCurrentProcess(),
            handle,
            GetCurrentProcess(),
            &mut dup,
            0,
            0,
            DUPLICATE_SAME_ACCESS,
        )
    };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(dup)
}

struct Interest {
    poller: Arc<Poller>,
    event: Event,
}

/// Watches the child process for exit on a dedicated thread (which waits on its own duplicate of the handle, so
/// closing ours never interrupts it). It wakes the event loop's poller when the child exits.
pub struct ChildExitWatcher {
    process_handle: HANDLE,
    rx: mpsc::Receiver<Option<i32>>,
    exited: Arc<AtomicBool>,
    interest: Arc<Mutex<Option<Interest>>>,
}

// The process handle is owned by this watcher and closed on drop.
unsafe impl Send for ChildExitWatcher {}

impl ChildExitWatcher {
    pub fn new(process_handle: HANDLE) -> io::Result<Self> {
        let dup = duplicate_handle(process_handle)?;
        let (tx, rx) = mpsc::channel();
        let exited = Arc::new(AtomicBool::new(false));
        let interest: Arc<Mutex<Option<Interest>>> = Arc::new(Mutex::new(None));
        let waiter = SendHandle(dup);
        let exited_thread = exited.clone();
        let interest_thread = interest.clone();
        std::thread::Builder::new()
            .name("MyTerm-conpty-child".into())
            .spawn(move || {
                waiter.wait();
                let code = waiter.exit_code();
                let _ = tx.send(code);
                exited_thread.store(true, Ordering::Release);
                let guard = interest_thread.lock().unwrap_or_else(|e| e.into_inner());
                if let Some(it) = guard.as_ref()
                    && it.event.readable
                {
                    it.poller.post(CompletionPacket::new(it.event)).ok();
                }
            })?;
        Ok(Self {
            process_handle,
            rx,
            exited,
            interest,
        })
    }

    /// Registers the event loop's poller/event for the child-exit notification.
    pub fn register(&self, poller: &Arc<Poller>, event: Event) {
        *self.interest.lock().unwrap_or_else(|e| e.into_inner()) = Some(Interest {
            poller: poller.clone(),
            event,
        });
    }

    pub fn deregister(&self) {
        *self.interest.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }

    pub fn exited(&self) -> bool {
        self.exited.load(Ordering::Acquire)
    }

    /// The child's exit code once it has exited, if the watcher has not handed it out yet.
    pub fn next_exit_code(&self) -> Option<Option<i32>> {
        match self.rx.try_recv() {
            Ok(code) => Some(code),
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => Some(None),
        }
    }

    /// Whether the child has exited (without consuming the exit code).
    pub fn try_event(&self) -> Option<Option<i32>> {
        if self.exited() { Some(None) } else { None }
    }
}

impl Drop for ChildExitWatcher {
    fn drop(&mut self) {
        *self.interest.lock().unwrap_or_else(|e| e.into_inner()) = None;
        if !self.process_handle.is_null() {
            unsafe {
                CloseHandle(self.process_handle);
            }
        }
    }
}

struct Parts<O> {
    conpty: Conpty,
    reader: TapReader<O, ConOutReader>,
    writer: ConInWriter,
    child_watcher: ChildExitWatcher,
}

fn create_parts<O: Observer>(
    options: &ConptyOptions,
    raw_cmdline: Option<&str>,
    observer: O,
    nonblocking: bool,
) -> io::Result<Parts<O>> {
    let api = ConptyApi::new()?;
    let size = COORD {
        X: options.cols.max(2) as i16,
        Y: options.rows.max(1) as i16,
    };
    let mut hpc: HPCON = std::ptr::null_mut();

    // Anonymous pipes: conout (child writes, we read) and conin (we write, child reads).
    let mut conout_read: HANDLE = std::ptr::null_mut();
    let mut conout_write: HANDLE = std::ptr::null_mut();
    let mut conin_read: HANDLE = std::ptr::null_mut();
    let mut conin_write: HANDLE = std::ptr::null_mut();

    unsafe {
        let sa = SECURITY_ATTRIBUTES {
            n_length: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
            lp_security_descriptor: std::ptr::null_mut(),
            b_inherit_handle: 1,
        };
        if CreatePipe(&mut conout_read, &mut conout_write, &sa, 0) == 0 {
            return Err(io::Error::last_os_error());
        }
        if CreatePipe(&mut conin_read, &mut conin_write, &sa, 0) == 0 {
            CloseHandle(conout_read);
            CloseHandle(conout_write);
            return Err(io::Error::last_os_error());
        }
        // The child must not inherit the read end of conout nor the write end of conin.
        SetHandleInformation(conout_read, 1, 0);
        SetHandleInformation(conin_write, 1, 0);
        if nonblocking {
            // Non-blocking reads: ReadFile returns ERROR_NO_DATA instead of blocking when no output is
            // available; the test API polls on WouldBlock. The event-loop pump uses blocking reads.
            let mut nowait: u32 = PIPE_NOWAIT;
            SetNamedPipeHandleState(
                conout_read,
                &mut nowait,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            );
        }
    }

    let result = unsafe {
        (api.create)(
            size,
            conin_read as HANDLE,
            conout_write as HANDLE,
            0,
            &mut hpc as *mut _,
        )
    };
    if result != S_OK {
        unsafe {
            CloseHandle(conout_read);
            CloseHandle(conout_write);
            CloseHandle(conin_read);
            CloseHandle(conin_write);
        }
        return Err(io::Error::other(format!(
            "CreatePseudoConsole failed: 0x{:08X}",
            result
        )));
    }

    let mut startup_info_ex: STARTUPINFOEXW = unsafe { std::mem::zeroed() };
    // cb must be the size of STARTUPINFOEXW, not STARTUPINFOW.
    unsafe {
        std::ptr::write(
            &mut (*std::ptr::addr_of_mut!(startup_info_ex.startup_info)).cb as *mut u32,
            std::mem::size_of::<STARTUPINFOEXW>() as u32,
        );
    }
    // Microsoft Terminal / alacritty pattern: set the flag with all three std handles null, so the child
    // inherits none of this process's handles and opens CONIN$/CONOUT$ on its pseudoconsole.
    startup_info_ex.startup_info.dw_flags |= STARTF_USESTDHANDLES;

    let mut attr_size: usize = 0;
    unsafe {
        // First call with lpAttributeList = NULL returns FALSE (ERROR_INSUFFICIENT_BUFFER)
        // but sets attr_size to the required buffer size. This is expected.
        InitializeProcThreadAttributeList(std::ptr::null_mut(), 1, 0, &mut attr_size);
    }
    if attr_size == 0 {
        unsafe {
            CloseHandle(conout_read);
            CloseHandle(conout_write);
            CloseHandle(conin_read);
            CloseHandle(conin_write);
            (api.close)(hpc);
        }
        return Err(io::Error::last_os_error());
    }
    let mut attr_list: Box<[u8]> = vec![0; attr_size].into_boxed_slice();
    startup_info_ex.lp_attribute_list = attr_list.as_mut_ptr() as *mut _;
    // Second call initializes the allocated attribute list.
    unsafe {
        if InitializeProcThreadAttributeList(
            startup_info_ex.lp_attribute_list as *mut c_void,
            1,
            0,
            &mut attr_size,
        ) == 0
        {
            CloseHandle(conout_read);
            CloseHandle(conout_write);
            CloseHandle(conin_read);
            CloseHandle(conin_write);
            (api.close)(hpc);
            return Err(io::Error::last_os_error());
        }
    }

    let pseudo_console_attr: *mut c_void = PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE as *mut c_void;
    unsafe {
        if UpdateProcThreadAttribute(
            startup_info_ex.lp_attribute_list as *mut c_void,
            0,
            pseudo_console_attr,
            hpc as *mut c_void,
            std::mem::size_of::<HPCON>(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        ) == 0
        {
            CloseHandle(conout_read);
            CloseHandle(conout_write);
            CloseHandle(conin_read);
            CloseHandle(conin_write);
            (api.close)(hpc);
            return Err(io::Error::last_os_error());
        }
    }

    let cmdline = match raw_cmdline {
        Some(c) => c.to_string(),
        None => build_cmdline(&options.program, &options.args),
    };
    let mut creation_flags = EXTENDED_STARTUPINFO_PRESENT;
    let env_block = environment_block(&options.env);
    if env_block.is_some() {
        creation_flags |= CREATE_UNICODE_ENVIRONMENT;
    }
    let env_ptr = env_block
        .as_ref()
        .map_or(std::ptr::null_mut(), |b| b.as_ptr() as *mut c_void);
    let cmdline_w: Vec<u16> = std::ffi::OsStr::new(&cmdline)
        .encode_wide()
        .chain(Some(0))
        .collect();
    let cwd_w = options.cwd.as_deref().map(|p| {
        std::ffi::OsStr::new(p)
            .encode_wide()
            .chain(Some(0))
            .collect::<Vec<u16>>()
    });
    let cwd_ptr = cwd_w.as_deref().map_or(std::ptr::null(), |v| v.as_ptr());

    let mut proc_info: PROCESS_INFORMATION = unsafe { std::mem::zeroed() };
    let success = unsafe {
        CreateProcessW(
            std::ptr::null(),
            cmdline_w.as_ptr() as *mut u16,
            std::ptr::null(),
            std::ptr::null(),
            0, // no handles inherited: the child opens CONIN$/CONOUT$ on the pseudoconsole
            creation_flags,
            env_ptr,
            cwd_ptr,
            &startup_info_ex as *const STARTUPINFOEXW,
            &mut proc_info,
        )
    };
    if success == 0 {
        let err = io::Error::last_os_error();
        unsafe {
            CloseHandle(conout_read);
            CloseHandle(conout_write);
            CloseHandle(conin_read);
            CloseHandle(conin_write);
            CloseHandle(proc_info.h_thread);
            (api.close)(hpc);
        }
        return Err(err);
    }

    // Close the host-side copies of the handles handed to the pseudoconsole.
    unsafe {
        CloseHandle(conin_read);
        CloseHandle(conout_write);
        CloseHandle(proc_info.h_thread);
    }

    let conpty = Conpty { handle: hpc, api };
    let reader = TapReader::new(ConOutReader::new(conout_read), observer);
    let writer = ConInWriter::new(conin_write);
    let child_watcher = ChildExitWatcher::new(proc_info.h_process)?;

    Ok(Parts {
        conpty,
        reader,
        writer,
        child_watcher,
    })
}

/// A live ConPTY session: pseudoconsole, pipes, child process, observer chain.
pub struct ConptySession<O> {
    conpty: Conpty,
    reader: TapReader<O, ConOutReader>,
    writer: ConInWriter,
    child_watcher: ChildExitWatcher,
}

impl<O: Observer> ConptySession<O> {
    /// Creates a ConPTY session running `cmdline`, with `observer` seeing every output chunk before any parser.
    pub fn new(cmdline: &str, cwd: Option<&Path>, observer: O) -> io::Result<Self> {
        let options = ConptyOptions {
            program: cmdline.to_string(),
            cwd: cwd.map(Path::to_path_buf),
            ..ConptyOptions::default()
        };
        let parts = create_parts(&options, Some(cmdline), observer, true)?;
        Ok(Self {
            conpty: parts.conpty,
            reader: parts.reader,
            writer: parts.writer,
            child_watcher: parts.child_watcher,
        })
    }

    /// Writes input to the child process.
    pub fn write_input(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.writer.write(bytes)
    }

    /// Reads output from the child process through the observer chain.
    pub fn read_output(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.reader.read(buf)
    }

    /// Resizes the pseudo-console.
    pub fn resize(&mut self, cols: u16, rows: u16) -> io::Result<()> {
        self.conpty.resize(cols, rows)
    }

    /// Returns `Some(code)` once the child process has exited.
    pub fn exit_event(&mut self) -> Option<Option<i32>> {
        self.child_watcher.next_exit_code()
    }

    /// Returns a mutable reference to the inner reader (for advanced use).
    pub fn reader_mut(&mut self) -> &mut TapReader<O, ConOutReader> {
        &mut self.reader
    }

    /// Returns a mutable reference to the inner writer.
    pub fn writer_mut(&mut self) -> &mut ConInWriter {
        &mut self.writer
    }
}

impl<O> Drop for ConptySession<O> {
    fn drop(&mut self) {
        // Close the write pipe first so the child sees EOF and can exit. Closing the writer closes the pipe
        // handle; the placeholder has a null handle and closes nothing when the field drops.
        drop(std::mem::replace(
            &mut self.writer,
            ConInWriter::new(std::ptr::null_mut()),
        ));
    }
}

struct PumpState {
    data: Vec<u8>,
    pos: usize,
}

impl PumpState {
    fn pending(&self) -> usize {
        self.data.len() - self.pos
    }
}

struct ReaderShared {
    state: Mutex<PumpState>,
    space: Condvar,
    io: Mutex<Option<Interest>>,
    /// Set on drop: the pump stops buffering but keeps draining the pipe until the console closes it.
    stopped: AtomicBool,
}

impl ReaderShared {
    fn post(&self, readable: bool) {
        let guard = self.io.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(it) = guard.as_ref() {
            let send_event = if readable {
                it.event.readable
            } else {
                it.event.writable
            };
            if send_event {
                it.poller.post(CompletionPacket::new(it.event)).ok();
            }
        }
    }
}

impl Drop for ReaderShared {
    fn drop(&mut self) {
        // Nothing: the pump thread holds its own Arc.
    }
}

/// The event loop's view of the ConPTY output: bytes buffered by the pump thread, drained without blocking.
pub struct PumpReader {
    shared: Arc<ReaderShared>,
}

impl Read for PumpReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let mut state = self.shared.state.lock().unwrap_or_else(|e| e.into_inner());
        let pending = state.pending();
        if pending == 0 {
            // Nothing buffered now. The event loop treats `WouldBlock` as "caught up" and goes back to
            // waiting for a readiness event; the child's exit is signalled separately by ChildExitWatcher.
            return Err(io::ErrorKind::WouldBlock.into());
        }
        let n = pending.min(buf.len());
        buf[..n].copy_from_slice(&state.data[state.pos..state.pos + n]);
        state.pos += n;
        if state.pos == state.data.len() {
            state.data.clear();
            state.pos = 0;
        }
        self.shared.space.notify_one();
        Ok(n)
    }
}

fn pump_loop<O: Observer>(mut reader: TapReader<O, ConOutReader>, shared: Arc<ReaderShared>) {
    let mut buf = [0u8; 65536];
    loop {
        match reader.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                if shared.stopped.load(Ordering::Acquire) {
                    // Keep draining the pipe while the pseudoconsole closes (ClosePseudoConsole waits for it).
                    continue;
                }
                let mut state = shared.state.lock().unwrap_or_else(|e| e.into_inner());
                while !shared.stopped.load(Ordering::Acquire) && state.pending() >= MAX_PUMP_BUFFER
                {
                    state = shared.space.wait(state).unwrap_or_else(|e| e.into_inner());
                }
                if shared.stopped.load(Ordering::Acquire) {
                    continue;
                }
                state.data.extend_from_slice(&buf[..n]);
                drop(state);
                shared.post(true);
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                // The observer parsed the chunk itself (`Verdict::Parsed`); read the next one at once. The blocking
                // pipe never returns WouldBlock, so there is nothing to wait for.
                continue;
            }
            // Broken pipe / closed console: no more output can arrive.
            Err(_) => break,
        }
    }
}

/// The ConPTY PTY plugged into `alacritty_terminal`'s event loop: the pump thread feeds the observer and wakes
/// the event loop through its `polling` poller; input goes straight to the console's input pipe and resize calls
/// `ResizePseudoConsole`.
pub struct EventedConpty<O: Observer> {
    conpty: Option<Conpty>,
    shared: Arc<ReaderShared>,
    reader: PumpReader,
    pump: Option<JoinHandle<()>>,
    writer: ConInWriter,
    child: ChildExitWatcher,
    first_register: bool,
    _observer: std::marker::PhantomData<O>,
}

impl<O: Observer> EventedConpty<O> {
    /// Spawns `options` inside a new pseudo-console and connects its output to `observer`.
    pub fn spawn(options: &ConptyOptions, observer: O) -> io::Result<Self> {
        let parts = create_parts(options, None, observer, false)?;
        let shared = Arc::new(ReaderShared {
            state: Mutex::new(PumpState {
                data: Vec::new(),
                pos: 0,
            }),
            space: Condvar::new(),
            io: Mutex::new(None),
            stopped: AtomicBool::new(false),
        });
        let reader = PumpReader {
            shared: shared.clone(),
        };
        let pump_shared = shared.clone();
        let pump_reader = parts.reader;
        let pump = std::thread::Builder::new()
            .name("MyTerm-conpty-read".into())
            .spawn(move || pump_loop(pump_reader, pump_shared))?;
        Ok(Self {
            conpty: Some(parts.conpty),
            shared,
            reader,
            pump: Some(pump),
            writer: parts.writer,
            child: parts.child_watcher,
            first_register: true,
            _observer: std::marker::PhantomData,
        })
    }
}

impl<O: Observer> Drop for EventedConpty<O> {
    fn drop(&mut self) {
        // 1. Tell the pump to stop buffering, but keep draining the output pipe.
        self.shared.stopped.store(true, Ordering::Release);
        self.shared.space.notify_all();
        // 2. Close the pseudoconsole (kills the child and closes the console's write end of the output
        //    pipe). The pump is still reading, so ClosePseudoConsole can drain the pipe and return.
        drop(self.conpty.take());
        // 3. The pipe reaches EOF and the pump thread ends. Join it so the reader handle and the observer are
        //    released before the handles below close.
        if let Some(handle) = self.pump.take() {
            let _ = handle.join();
        }
        self.child.deregister();
    }
}

// The ConPTY handle is Send; the pump thread owns the observer and the reader; the remaining fields are Send.
unsafe impl<O: Observer> Send for EventedConpty<O> {}

impl<O: Observer> EventedReadWrite for EventedConpty<O> {
    type Reader = PumpReader;
    type Writer = ConInWriter;

    /// # Safety
    ///
    /// Same contract as alacritty's PTY: the registered source (our pipe handles, owned by `self` and by the
    /// pump thread) must outlive its registration in the poller. They live as long as `self` or the pump thread.
    unsafe fn register(
        &mut self,
        poll: &Arc<Poller>,
        interest: Event,
        _mode: PollMode,
    ) -> io::Result<()> {
        let mut io = interest;
        io.key = PTY_READ_WRITE_TOKEN;
        *self.shared.io.lock().unwrap_or_else(|e| e.into_inner()) = Some(Interest {
            poller: poll.clone(),
            event: io,
        });
        let mut child_event = interest;
        child_event.key = PTY_CHILD_EVENT_TOKEN;
        self.child.register(poll, child_event);

        let pending = self
            .shared
            .state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .pending();
        if io.readable && (pending > 0 || self.first_register) {
            self.first_register = false;
            poll.post(CompletionPacket::new(io)).ok();
        }
        // Input goes to the console's input pipe directly, so it is always ready to accept a write.
        if io.writable {
            poll.post(CompletionPacket::new(io)).ok();
        }
        if self.child.exited() {
            poll.post(CompletionPacket::new(child_event)).ok();
        }
        Ok(())
    }

    fn reregister(
        &mut self,
        poll: &Arc<Poller>,
        interest: Event,
        _mode: PollMode,
    ) -> io::Result<()> {
        let was_writable = self
            .shared
            .io
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
            .is_some_and(|it| it.event.writable);
        let mut io = interest;
        io.key = PTY_READ_WRITE_TOKEN;
        *self.shared.io.lock().unwrap_or_else(|e| e.into_inner()) = Some(Interest {
            poller: poll.clone(),
            event: io,
        });
        let mut child_event = interest;
        child_event.key = PTY_CHILD_EVENT_TOKEN;
        self.child.register(poll, child_event);

        let pending = self
            .shared
            .state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .pending();
        if io.readable && pending > 0 {
            poll.post(CompletionPacket::new(io)).ok();
        }
        if io.writable && !was_writable {
            poll.post(CompletionPacket::new(io)).ok();
        }
        Ok(())
    }

    fn deregister(&mut self, _poll: &Arc<Poller>) -> io::Result<()> {
        *self.shared.io.lock().unwrap_or_else(|e| e.into_inner()) = None;
        self.child.deregister();
        Ok(())
    }

    fn reader(&mut self) -> &mut PumpReader {
        &mut self.reader
    }

    fn writer(&mut self) -> &mut ConInWriter {
        &mut self.writer
    }
}

impl<O: Observer> EventedPty for EventedConpty<O> {
    fn next_child_event(&mut self) -> Option<ChildEvent> {
        self.child
            .next_exit_code()
            .map(|code| ChildEvent::Exited(code.map(|c| ExitStatus::from_raw(c as u32))))
    }
}

impl<O: Observer> OnResize for EventedConpty<O> {
    fn on_resize(&mut self, window_size: WindowSize) {
        if let Some(conpty) = &self.conpty {
            let _ = conpty.resize(window_size.num_cols, window_size.num_lines);
        }
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use std::io::Cursor;
    use std::sync::Mutex;

    struct Recorder(Arc<Mutex<Vec<u8>>>);

    impl Observer for Recorder {
        fn observe(&mut self, bytes: &mut [u8]) -> Verdict {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Verdict::Pass(bytes.len())
        }
    }

    #[test]
    fn tap_reader_hands_bytes_to_consumer_and_observer_in_order() {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let source = Cursor::new(b"hello world".to_vec());
        let mut reader = TapReader::new(source, Recorder(seen.clone()));
        let mut out = Vec::new();
        reader.read_to_end(&mut out).unwrap();
        assert_eq!(out, b"hello world");
        assert_eq!(*seen.lock().unwrap(), b"hello world");
    }

    #[test]
    fn tap_reader_keeps_bytes_taken_by_the_observer() {
        struct DropLastThree;
        impl Observer for DropLastThree {
            fn observe(&mut self, bytes: &mut [u8]) -> Verdict {
                Verdict::Pass(bytes.len().saturating_sub(3))
            }
        }
        let mut reader = TapReader::new(Cursor::new(b"0123456".to_vec()), DropLastThree);
        let mut out = Vec::new();
        reader.read_to_end(&mut out).unwrap();
        assert_eq!(out, b"0123");
    }

    #[test]
    fn tap_reader_parsed_chunk_calls_consumed_once_and_returns_wouldblock() {
        struct ParsesEverything(usize);
        impl Observer for ParsesEverything {
            fn observe(&mut self, _bytes: &mut [u8]) -> Verdict {
                Verdict::Parsed
            }
            fn consumed(&mut self) {
                self.0 += 1;
            }
        }
        // Two chunks available via a reader that yields them one at a time.
        struct Chunks(Vec<&'static [u8]>);
        impl Read for Chunks {
            fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
                if self.0.is_empty() {
                    return Ok(0);
                }
                let chunk = self.0.remove(0);
                buf[..chunk.len()].copy_from_slice(chunk);
                Ok(chunk.len())
            }
        }
        let mut reader = TapReader::new(Chunks(vec![b"one", b"two"]), ParsesEverything(0));
        let mut buf = [0u8; 16];
        for _ in 0..2 {
            let err = reader
                .read(&mut buf)
                .expect_err("parsed chunk yields WouldBlock");
            assert_eq!(err.kind(), io::ErrorKind::WouldBlock);
        }
        assert_eq!(reader.observer.0, 2, "consumed called once per parsed read");
        assert_eq!(reader.read(&mut buf).expect("EOF"), 0);
        assert_eq!(reader.observer.0, 2, "no consumed call for EOF");
    }

    #[test]
    fn cmdline_quotes_arguments_like_alacritty() {
        let cmd = build_cmdline(
            "powershell.exe",
            &["-NoProfile".into(), "Write-Host 'a b'".into(), "".into()],
        );
        assert_eq!(cmd, "powershell.exe -NoProfile \"Write-Host 'a b'\" \"\"");
        let cmd = build_cmdline("cmd.exe", &["/c".into(), "echo a\"b".into()]);
        assert_eq!(cmd, "cmd.exe /c \"echo a\\\"b\"");
    }

    #[test]
    fn environment_block_overrides_and_terminates() {
        assert!(environment_block(&[]).is_none());
        let block = environment_block(&[("MyTerm_TEST_ENV".into(), "hello".into())]).unwrap();
        // Ends with the double NUL that terminates the block.
        assert_eq!(&block[block.len() - 2..], &[0, 0]);
        let text = String::from_utf16_lossy(&block[..block.len() - 1]);
        assert!(text.split('\0').any(|e| e == "MyTerm_TEST_ENV=hello"));
        // The override appears once even though the process may also define it.
        assert_eq!(
            text.split('\0')
                .filter(|e| e.starts_with("MyTerm_TEST_ENV="))
                .count(),
            1
        );
    }
}
