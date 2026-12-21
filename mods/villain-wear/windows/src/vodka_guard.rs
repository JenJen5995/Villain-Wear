//! Vodka crash-proofing, game side.
//!
//! 1. `validate_loose_file(path)`: pre-validates loose/custom file paths through `kernel32!CreateFileW`
//!    (`OPEN_EXISTING`) before handing them to the title's streaming system, preventing Vodka
//!    `OBJECT_PATH_NOT_FOUND` crashes.
//! 2. `install_process_end_guard()`: hooks `ntdll!NtTerminateProcess` (chainable over Vodka's own
//!    jump, adapted from `iMex6K/ExtendedShops` v1.1.2 `src/game/process_end.cpp`, GPL-3.0) so
//!    Vodka's abrupt exit marks clean process teardown instead of being miscounted as a crash.

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering::*};

use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetCurrentProcessId, GetProcessId};

use crate::hook::{self, Regs};
use crate::vodka_guard_logic::{self as vgl, NtPrologue};

const GENERIC_READ: u32 = 0x8000_0000;
const FILE_SHARE_READ_WRITE: u32 = 0x0000_0001 | 0x0000_0002;
const OPEN_EXISTING: u32 = 3;
const FILE_ATTRIBUTE_NORMAL: u32 = 0x0000_0080;

/// Set to `true` when `NtTerminateProcess` is observed targeting this process (clean exit).
pub static PROCESS_ENDING: AtomicBool = AtomicBool::new(false);
static TOLD: AtomicBool = AtomicBool::new(false);

type CreateFileWFn = unsafe extern "system" fn(
    *const u16,
    u32,
    u32,
    *const c_void,
    u32,
    u32,
    HANDLE,
) -> HANDLE;

/// Pre-validates that `path` is safe and openable via `kernel32!CreateFileW` before passing to streaming.
pub fn validate_loose_file(path: &str) -> bool {
    let Ok(wide) = vgl::to_safe_wide_path(path) else {
        return false;
    };
    let k32_name: Vec<u16> = "kernel32.dll\0".encode_utf16().collect();
    let k32 = unsafe { GetModuleHandleW(k32_name.as_ptr()) };
    if k32.is_null() {
        return false;
    }
    let Some(proc) = (unsafe { GetProcAddress(k32, b"CreateFileW\0".as_ptr()) }) else {
        return false;
    };
    let create_file_w: CreateFileWFn = unsafe { std::mem::transmute(proc) };
    let h = unsafe {
        create_file_w(
            wide.as_ptr(),
            GENERIC_READ,
            FILE_SHARE_READ_WRITE,
            std::ptr::null(),
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            std::ptr::null_mut(),
        )
    };
    if h == INVALID_HANDLE_VALUE || h.is_null() {
        return false;
    }
    unsafe { CloseHandle(h) };
    true
}

unsafe extern "win64" fn on_nt_terminate_process(regs: *mut Regs) {
    let handle = unsafe { (*regs).rcx as HANDLE };
    let exit_status = unsafe { (*regs).rdx as u32 };
    let is_self = handle == unsafe { GetCurrentProcess() }
        || (!handle.is_null() && unsafe { GetProcessId(handle) == GetCurrentProcessId() });
    if is_self && !TOLD.swap(true, AcqRel) {
        PROCESS_ENDING.store(true, Release);
        crate::gate_feed::SHUTDOWN.store(true, Relaxed);
        crate::log(&format!(
            "vodka_guard: clean NtTerminateProcess observed (status={exit_status:#x}); not a crash"
        ));
    }
}

/// Installs a chainable observer on `ntdll!NtTerminateProcess` so Vodka's abrupt process exit
/// is recorded as a clean shutdown rather than a crash.
pub fn install_process_end_guard() {
    let ntdll_name: Vec<u16> = "ntdll.dll\0".encode_utf16().collect();
    let ntdll = unsafe { GetModuleHandleW(ntdll_name.as_ptr()) };
    if ntdll.is_null() {
        crate::log("vodka_guard: ntdll.dll not found; process-end guard left off");
        return;
    }
    let Some(proc) = (unsafe { GetProcAddress(ntdll, b"NtTerminateProcess\0".as_ptr()) }) else {
        crate::log("vodka_guard: NtTerminateProcess not found; process-end guard left off");
        return;
    };
    let target = proc as usize;
    let mut head = [0u8; 16];
    if !crate::mem::bytes(target, &mut head) {
        return;
    }
    match vgl::classify_nt_terminate_prologue(&head) {
        NtPrologue::Unknown => {
            crate::log("vodka_guard: NtTerminateProcess prologue unrecognized; left untouched");
            return;
        }
        NtPrologue::SyscallStub | NtPrologue::ForeignJump => {}
    }
    match hook::hook_entry_chainable(target, &head[..8], on_nt_terminate_process, "vw_nt_terminate") {
        Ok((patch, chained)) => match hook::write_live(&[patch]) {
            Ok(_) => crate::log(&format!(
                "vodka_guard: NtTerminateProcess hooked{}",
                if chained { " (chained after runner/Vodka hook)" } else { "" }
            )),
            Err(e) => crate::log(&format!("vodka_guard: NtTerminateProcess write failed: {e}")),
        },
        Err(e) => crate::log(&format!("vodka_guard: NtTerminateProcess hook failed: {e}")),
    }
}
