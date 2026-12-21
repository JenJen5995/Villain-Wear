//! Vodka crash-proofing pure logic: loose-file path validation & `NtTerminateProcess` prologue check.
//!
//! `NtTerminateProcess` syscall-stub / foreign-hook classification adapted from
//! `iMex6K/ExtendedShops` v1.1.2 (`src/game/process_end.cpp`, GPL-3.0).

/// Standard Windows 10/11 `ntdll!NtTerminateProcess` syscall stub prefix (`mov r10, rcx; mov eax, <ssn>`).
pub const NT_TERMINATE_STUB_HEAD: [u8; 4] = [0x4C, 0x8B, 0xD1, 0xB8];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NtPrologue {
    /// Clean Windows 10/11 syscall stub (`4C 8B D1 B8`).
    SyscallStub,
    /// Already hooked by a runner/loader such as Vodka (`E9 ...` or `FF 25 ...`).
    ForeignJump,
    /// Unrecognized prologue: leave untouched.
    Unknown,
}

/// Classifies the first bytes of `ntdll!NtTerminateProcess`.
pub fn classify_nt_terminate_prologue(head: &[u8]) -> NtPrologue {
    if head.len() >= 4 && head[..4] == NT_TERMINATE_STUB_HEAD {
        NtPrologue::SyscallStub
    } else if head.len() >= 2 && (head[0] == 0xE9 || (head[0] == 0xFF && head[1] == 0x25)) {
        NtPrologue::ForeignJump
    } else {
        NtPrologue::Unknown
    }
}

/// Validates and converts a loose file path to a NUL-terminated UTF-16 buffer for `CreateFileW`.
/// Rejects empty paths, embedded NULs, parent-directory traversal (`..`), and paths > 32,000 chars.
pub fn to_safe_wide_path(path: &str) -> Result<Vec<u16>, &'static str> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Err("empty path");
    }
    if trimmed.len() > 32_000 {
        return Err("path too long");
    }
    if trimmed.contains('\0') {
        return Err("embedded NUL byte");
    }
    for comp in trimmed.split(['/', '\\']) {
        if comp == ".." {
            return Err("parent directory traversal rejected");
        }
    }
    let normalized = trimmed.replace('/', "\\");
    let mut wide: Vec<u16> = normalized.encode_utf16().collect();
    wide.push(0);
    Ok(wide)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_nt_terminate_prologues() {
        assert_eq!(classify_nt_terminate_prologue(&[0x4C, 0x8B, 0xD1, 0xB8, 0x2C, 0x00]), NtPrologue::SyscallStub);
        assert_eq!(classify_nt_terminate_prologue(&[0xE9, 0x11, 0x22, 0x33, 0x44]), NtPrologue::ForeignJump);
        assert_eq!(classify_nt_terminate_prologue(&[0xFF, 0x25, 0x00, 0x00, 0x00, 0x00]), NtPrologue::ForeignJump);
        assert_eq!(classify_nt_terminate_prologue(&[0x90, 0x90, 0x90, 0x90]), NtPrologue::Unknown);
    }

    #[test]
    fn validates_and_encodes_safe_wide_paths() {
        let w = to_safe_wide_path("mods/stream/hair_fx1.zdd").unwrap();
        assert_eq!(*w.last().unwrap(), 0);
        let s = String::from_utf16_lossy(&w[..w.len() - 1]);
        assert_eq!(s, r"mods\stream\hair_fx1.zdd");

        assert!(to_safe_wide_path("").is_err());
        assert!(to_safe_wide_path("../secret.zdd").is_err());
        assert!(to_safe_wide_path("foo\0bar").is_err());
    }
}
