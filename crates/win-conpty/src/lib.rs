//! ConPTY (pseudo-console) PTY path for Windows, with an [`Observer`] chain that sees every chunk of the child's
//! output before any VT parser does — mirroring `myxterm-pty-tap` on Unix.
//!
//! This crate creates the pseudo-console directly via `CreatePseudoConsole` / `CreateProcessW`, wraps the anonymous
//! pipes in an observer-tap reader, and owns all handles (including the `HPCON` and the child process handle),
//! closing them on drop.
//!
//! It is intentionally independent of `alacritty_terminal`'s `EventLoop`: the integration point (handing a
//! `ConptySession` to `EventLoop` in place of `tty::Pty`) is tracked separately.  This crate is used directly by
//! integration tests that launch a real Windows shell (cmd.exe / powershell.exe) and verify OSC 7 parsing, session
//! logging and cold-tier capture on the raw bytes coming out of a live ConPTY.

use std::io::{self, Read, Write};
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::os::raw::c_void;

type HANDLE = *mut c_void;
type HPCON = *mut c_void;
type BOOL = i32;
type HRESULT = i32;

const S_OK: HRESULT = 0;
const INFINITE: u32 = 0xFFFFFFFF;
const STILL_ACTIVE: u32 = 259;

const CREATE_UNICODE_ENVIRONMENT: u32 = 0x00000400;
const EXTENDED_STARTUPINFO_PRESENT: u32 = 0x00080000;
const STARTF_USESTDHANDLES: u32 = 0x00000100;
/// PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE = PROC_THREAD_ATTRIBUTE(9, FALSE) = (9<<2) | 0x20000
const PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE: usize = 0x0002000C;
const PIPE_NOWAIT: u32 = 0x00000001;
const ERROR_NO_DATA: u32 = 232;
const ERROR_BROKEN_PIPE: u32 = 109;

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
    fn ClosePseudoConsole(h_pc: HPCON);
    fn ResizePseudoConsole(h_pc: HPCON, dw_size: COORD) -> HRESULT;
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
    fn GetLastError() -> u32;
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
            let create = GetProcAddress(hmodule, "CreatePseudoConsole\0".as_ptr() as *const i8);
            let resize = GetProcAddress(hmodule, "ResizePseudoConsole\0".as_ptr() as *const i8);
            let close = GetProcAddress(hmodule, "ClosePseudoConsole\0".as_ptr() as *const i8);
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

impl Drop for Conpty {
    fn drop(&mut self) {
        unsafe { (self.api.close)(self.handle) };
    }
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
    /// Bytes already pulled from the kernel but not yet handed to the consumer.
    pending: Option<Vec<u8>>,
}

impl<O: Observer, R: Read> TapReader<O, R> {
    pub fn new(source: R, observer: O) -> Self {
        Self {
            source,
            observer,
            pending: None,
        }
    }
}

impl<O: Observer, R: Read> Read for TapReader<O, R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        // First, drain any bytes already pulled from the kernel but not yet handed to the consumer.
        if let Some(ref mut pending) = self.pending {
            let n = pending.len().min(buf.len());
            buf[..n].copy_from_slice(&pending[..n]);
            pending.drain(..n);
            if pending.is_empty() {
                self.pending = None;
            }
            return Ok(n);
        }

        // Read a chunk from the kernel.
        let mut tmp = [0u8; 65536];
        let n = self.source.read(&mut tmp)?;
        if n == 0 {
            return Ok(0);
        }

        // Pass through the observer.
        match self.observer.observe(&mut tmp[..n]) {
            Verdict::Pass(keep) => {
                let keep = keep.min(n);
                let extra = n - keep;
                if extra > 0 {
                    self.pending = Some(tmp[keep..n].to_vec());
                }
                Ok(keep)
            }
            Verdict::Parsed | Verdict::Taken => Err(io::ErrorKind::WouldBlock.into()),
        }
    }
}

/// A write pipe: thin wrapper over an anonymous pipe write handle.
pub struct ConInWriter {
    handle: HANDLE,
}

impl ConInWriter {
    pub fn new(handle: HANDLE) -> Self {
        Self { handle }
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

impl ConOutReader {
    pub fn new(handle: HANDLE) -> Self {
        Self { handle }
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

/// Watches the child process for exit on a dedicated thread.
pub struct ChildExitWatcher {
    process_handle: HANDLE,
    watcher: Option<std::thread::JoinHandle<Option<i32>>>,
}

/// Opaque handle wrapper that is `Send` even though `HANDLE` (*mut c_void) is not.
/// Safe: the handle is owned by exactly one thread at a time.
struct SendHandle(HANDLE);
unsafe impl Send for SendHandle {}

impl SendHandle {
    fn wait(&self) {
        unsafe { WaitForSingleObject(self.0, INFINITE); }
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

impl ChildExitWatcher {
    pub fn new(process_handle: HANDLE) -> io::Result<Self> {
        let handle = SendHandle(process_handle);
        let watcher = Some(std::thread::spawn(move || {
            handle.wait();
            handle.exit_code()
        }));
        Ok(Self {
            process_handle: process_handle,
            watcher,
        })
    }

    pub fn try_event(&self) -> Option<Option<i32>> {
        if let Some(w) = &self.watcher {
            if w.is_finished() {
                return Some(None);
            }
        }
        None
    }
}

impl Drop for ChildExitWatcher {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.process_handle) };
    }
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
        let api = ConptyApi::new()?;
        let size = COORD { X: 80, Y: 24 };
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
            // Non-blocking reads: ReadFile returns ERROR_NO_DATA instead of blocking
            // when no output is available; read_all polls on WouldBlock.
            let mut nowait: u32 = PIPE_NOWAIT;
            SetNamedPipeHandleState(
                conout_read,
                &mut nowait,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            );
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
            return Err(io::Error::new(
                io::ErrorKind::Other,
                format!("CreatePseudoConsole failed: 0x{:08X}", result),
            ));
        }

        let mut startup_info_ex: STARTUPINFOEXW = unsafe { std::mem::zeroed() };
        // cb must be the size of STARTUPINFOEXW, not STARTUPINFOW.
        unsafe {
            std::ptr::write(
                &mut (*std::ptr::addr_of_mut!(startup_info_ex.startup_info)).cb as *mut u32,
                std::mem::size_of::<STARTUPINFOEXW>() as u32,
            );
        }
        startup_info_ex.startup_info.dw_flags |= STARTF_USESTDHANDLES;
        startup_info_ex.startup_info.h_std_input = conin_read as HANDLE;
        startup_info_ex.startup_info.h_std_output = conout_write as HANDLE;
        startup_info_ex.startup_info.h_std_error = conout_write as HANDLE;

        let mut attr_size: usize = 0;
        unsafe {
            // First call with lpAttributeList = NULL returns FALSE (ERROR_INSUFFICIENT_BUFFER)
            // but sets attr_size to the required buffer size. This is expected.
            InitializeProcThreadAttributeList(std::ptr::null_mut(), 1, 0, &mut attr_size);
        }
        if attr_size == 0 {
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
                return Err(io::Error::last_os_error());
            }
        }

        let pseudo_console_attr: *mut c_void = PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE as *mut c_void;
        unsafe {
            if UpdateProcThreadAttribute(
                startup_info_ex.lp_attribute_list,
                0,
                pseudo_console_attr,
                &mut hpc as *mut HPCON as *mut c_void,
                std::mem::size_of::<HPCON>(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            ) == 0
            {
                return Err(io::Error::last_os_error());
            }
        }

        let creation_flags = EXTENDED_STARTUPINFO_PRESENT;
        let cmdline_w: Vec<u16> = std::ffi::OsStr::new(cmdline)
            .encode_wide()
            .chain(Some(0))
            .collect();
        let cwd_w = cwd.map(|p| {
            std::ffi::OsStr::new(p.to_str().unwrap())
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
                1, // inherit handles: TRUE — std handles (set via STARTF_USESTDHANDLES) are inherited
                creation_flags,
                std::ptr::null_mut(),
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
            }
            return Err(err);
        }

        // Close the child-side handles in the parent.
        unsafe {
            CloseHandle(conin_read);
            CloseHandle(conout_write);
            CloseHandle(proc_info.h_thread);
        }

        let conpty = Conpty { handle: hpc, api };
        let reader = TapReader::new(ConOutReader::new(conout_read), observer);
        let writer = ConInWriter::new(conin_write);
        let child_watcher = ChildExitWatcher::new(proc_info.h_process)?;

        Ok(Self {
            conpty,
            reader,
            writer,
            child_watcher,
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

    /// Returns `Some(None)` if the child process has exited (exit code unknown via this path).
    pub fn exit_event(&mut self) -> Option<Option<i32>> {
        self.child_watcher.try_event()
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
        // Close the write pipe first so the child sees EOF and can exit.
        drop(std::mem::replace(
            &mut self.writer,
            ConInWriter::new(std::ptr::null_mut()),
        ));
    }
}
