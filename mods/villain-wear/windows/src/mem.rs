//! Fault-safe memory reads, writes, and Win32 virtual memory queries for Villain Wear.

use std::ffi::c_void;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;

use windows_sys::Win32::System::Diagnostics::Debug::{ReadProcessMemory, WriteProcessMemory};
use windows_sys::Win32::System::Memory::{
    MEMORY_BASIC_INFORMATION, MEM_COMMIT, PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE,
    PAGE_EXECUTE_WRITECOPY, PAGE_GUARD, PAGE_NOACCESS, PAGE_READONLY, PAGE_READWRITE,
    PAGE_WRITECOPY, VirtualQuery,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetCurrentThreadId};

/// Readable-region cache (Kerosene 0.14.0 `metaped.cpp` `Regions` pattern) so hot script-thread
/// walkers read directly behind our VEH fault guard instead of issuing kernel `ReadProcessMemory`+`VirtualQuery`
/// syscalls per field when walking >48 heap allocations.
const REGION_CAP: usize = 256;
struct RegionCache {
    entries: [(usize, usize); REGION_CAP],
    len: usize,
    next: usize,
}

impl RegionCache {
    const fn new() -> Self {
        Self { entries: [(0, 0); REGION_CAP], len: 0, next: 0 }
    }

    fn contains(&self, lo: usize, hi: usize) -> bool {
        for &(a, b) in &self.entries[..self.len] {
            if lo >= a && hi <= b {
                return true;
            }
        }
        false
    }

    fn insert(&mut self, lo: usize, hi: usize) {
        for &(a, b) in &self.entries[..self.len] {
            if a == lo && b == hi {
                return;
            }
        }
        if self.len < REGION_CAP {
            self.entries[self.len] = (lo, hi);
            self.len += 1;
        } else {
            self.entries[self.next] = (lo, hi);
            self.next = (self.next + 1) % REGION_CAP;
        }
    }

    fn clear(&mut self) {
        self.len = 0;
        self.next = 0;
    }
}

static READ_REGIONS: Mutex<RegionCache> = Mutex::new(RegionCache::new());

pub fn bytes(address: usize, out: &mut [u8]) -> bool {
    if address < 0x1_0000 || address >= 0x7FFF_FFFF_0000 {
        return false;
    }
    if out.is_empty() {
        return true;
    }
    let Some(end) = address.checked_add(out.len()) else {
        return false;
    };
    let in_cache = READ_REGIONS.try_lock().is_ok_and(|g| g.contains(address, end));
    if in_cache {
        let ok = crate::guard::guarded(|| unsafe {
            std::ptr::copy_nonoverlapping(address as *const u8, out.as_mut_ptr(), out.len());
        })
        .is_ok();
        if ok {
            return true;
        }
        if let Ok(mut g) = READ_REGIONS.lock() {
            g.clear();
        }
    }
    let mut read = 0;
    let ok = unsafe {
        ReadProcessMemory(
            GetCurrentProcess(),
            address as *const c_void,
            out.as_mut_ptr().cast(),
            out.len(),
            &mut read,
        )
    };
    if ok != 0 && read == out.len() {
        if let Some((lo, hi, true, _)) = whole_region(address) {
            if end <= hi {
                if let Ok(mut g) = READ_REGIONS.try_lock() {
                    g.insert(lo, hi);
                }
            }
        }
        true
    } else {
        false
    }
}

pub fn u8(address: usize) -> Option<u8> {
    let mut b = [0; 1];
    bytes(address, &mut b).then(|| b[0])
}

pub fn u16(address: usize) -> Option<u16> {
    let mut b = [0; 2];
    bytes(address, &mut b).then(|| u16::from_le_bytes(b))
}

pub fn u32(address: usize) -> Option<u32> {
    let mut b = [0; 4];
    bytes(address, &mut b).then(|| u32::from_le_bytes(b))
}

pub fn u64(address: usize) -> Option<u64> {
    let mut b = [0; 8];
    bytes(address, &mut b).then(|| u64::from_le_bytes(b))
}

fn prot_rw(prot: u32) -> (bool, bool) {
    if prot & (PAGE_GUARD | PAGE_NOACCESS) != 0 {
        return (false, false);
    }
    let base = prot & 0xFF;
    let r = matches!(
        base,
        PAGE_READONLY
            | PAGE_READWRITE
            | PAGE_WRITECOPY
            | PAGE_EXECUTE_READ
            | PAGE_EXECUTE_READWRITE
            | PAGE_EXECUTE_WRITECOPY
    );
    let w = matches!(
        base,
        PAGE_READWRITE | PAGE_WRITECOPY | PAGE_EXECUTE_READWRITE | PAGE_EXECUTE_WRITECOPY
    );
    (r, w)
}

/// Process virtual memory mappings cache: sorted disjoint `(start, end, readable, writable)`.
/// Lazily populated via O(1) `VirtualQuery(address)` on demand instead of walking the entire
/// 47-bit Windows address space on the game's script thread (which caused 200-300 ms stalls
/// every 1 s under Vodka).
pub struct Vmas {
    entries: Mutex<Vec<(usize, usize, bool, bool)>>,
}

impl Vmas {
    /// Creates an empty on-demand VMA cache (0 syscalls up front).
    pub fn read() -> Option<Self> {
        Some(Self { entries: Mutex::new(Vec::with_capacity(64)) })
    }

    fn scan_all() -> Vec<(usize, usize, bool, bool)> {
        let mut out = Vec::new();
        let mut addr: usize = 0x1_0000;
        let mut mbi: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
        let sz = std::mem::size_of::<MEMORY_BASIC_INFORMATION>();
        while unsafe { VirtualQuery(addr as *const c_void, &mut mbi, sz) } == sz {
            let lo = mbi.BaseAddress as usize;
            let hi = lo.saturating_add(mbi.RegionSize);
            if hi <= addr {
                break;
            }
            if mbi.State == MEM_COMMIT && lo >= 0x1_0000 {
                let (r, w) = prot_rw(mbi.Protect);
                if r {
                    out.push((lo, hi, r, w));
                }
            }
            addr = hi;
            if addr >= 0x7FFF_FFFF_0000 {
                break;
            }
        }
        out.sort_unstable_by_key(|v| v.0);
        out
    }

    pub fn of(&self, address: usize) -> Option<(usize, usize, bool, bool)> {
        if address < 0x1_0000 || address >= 0x7FFF_FFFF_0000 {
            return None;
        }
        if let Ok(entries) = self.entries.lock() {
            let i = entries.partition_point(|v| v.0 <= address);
            if let Some(&v) = i.checked_sub(1).and_then(|idx| entries.get(idx)) {
                if address < v.1 {
                    return v.2.then_some(v);
                }
            }
        }
        let entry = whole_region(address)?;
        let (lo, _, r, _) = entry;
        if let Ok(mut entries) = self.entries.lock() {
            if entries.len() < 4096 {
                let i = entries.partition_point(|v| v.0 < lo);
                let dup = entries.get(i).is_some_and(|v| v.0 == lo)
                    || i.checked_sub(1).and_then(|p| entries.get(p)).is_some_and(|v| lo < v.1);
                if !dup {
                    entries.insert(i, entry);
                }
            }
        }
        r.then_some(entry)
    }
}

/// The region `address` lies in as `(start, end, readable, writable)`; uncommitted memory is neither.
/// `VirtualQuery` reports a region from the ASKED page on, not from its start, so a cache of its answers missed on every
/// lower page of a region it already knew. Asking again at the allocation's base gives the true start when the
/// allocation is one region up to `address` (the game's big resource heaps); else the first answer stands.
fn whole_region(address: usize) -> Option<(usize, usize, bool, bool)> {
    let query = |at: usize| {
        let mut mbi: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
        let sz = std::mem::size_of::<MEMORY_BASIC_INFORMATION>();
        if unsafe { VirtualQuery(at as *const c_void, &mut mbi, sz) } != sz {
            return None;
        }
        let lo = mbi.BaseAddress as usize;
        let hi = lo.saturating_add(mbi.RegionSize);
        if hi <= lo {
            return None;
        }
        let (r, w) = if mbi.State == MEM_COMMIT { prot_rw(mbi.Protect) } else { (false, false) };
        Some(((lo, hi, r, w), mbi.AllocationBase as usize))
    };
    let (part, base) = query(address)?;
    if part.2 && base >= 0x1_0000 && base < part.0 {
        if let Some((whole, _)) = query(base) {
            if whole.1 == part.1 && (whole.2, whole.3) == (part.2, part.3) {
                return Some(whole);
            }
        }
    }
    Some(part)
}

const SNAPSHOT_MAX_AGE_MS: u64 = 1000;
static SNAPSHOT: Mutex<Option<(Instant, Arc<Vmas>)>> = Mutex::new(None);

/// The shared snapshot, read again when it is older than `max_ms`.
/// On Windows `Vmas::of` lazily queries `VirtualQuery` on any uncached address, so newly streamed blocks are
/// discovered immediately without discarding the whole cache every 100 ms during retry passes (`max_ms == 0`
/// still forces a fresh cache for tests).
pub fn vmas_snapshot_within(max_ms: u64) -> Option<Arc<Vmas>> {
    let effective_ms = if max_ms == 0 { 0 } else { max_ms.max(SNAPSHOT_MAX_AGE_MS) };
    if let Some((at, v)) = SNAPSHOT.lock().ok().and_then(|g| g.clone()) {
        if Instant::now().duration_since(at).as_millis() < u128::from(effective_ms) {
            return Some(v);
        }
    }
    let fresh = Arc::new(Vmas::read()?);
    if let Ok(mut g) = SNAPSHOT.lock() {
        *g = Some((Instant::now(), fresh.clone()));
    }
    Some(fresh)
}

/// Tests: memory they just allocated is in the shared snapshot (the Linux backend's `read_snapshot_now`).
#[cfg(test)]
pub(crate) fn read_snapshot_now() {
    let _ = vmas_snapshot_within(0);
}

pub fn vmas_snapshot() -> Option<Arc<Vmas>> {
    let now = Instant::now();
    if let Some((at, v)) = SNAPSHOT.lock().ok().and_then(|g| g.clone()) {
        if now.duration_since(at).as_millis() < SNAPSHOT_MAX_AGE_MS as u128 {
            return Some(v);
        }
    }
    let fresh = Arc::new(Vmas::read()?);
    if let Ok(mut g) = SNAPSHOT.lock() {
        *g = Some((Instant::now(), fresh.clone()));
    }
    Some(fresh)
}

pub fn vma_of(address: usize) -> Option<(usize, usize, bool, bool)> {
    if address < 0x1_0000 {
        return None;
    }
    let mut mbi: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
    let sz = std::mem::size_of::<MEMORY_BASIC_INFORMATION>();
    if unsafe { VirtualQuery(address as *const c_void, &mut mbi, sz) } != sz || mbi.State != MEM_COMMIT {
        return None;
    }
    let lo = mbi.BaseAddress as usize;
    let hi = lo.saturating_add(mbi.RegionSize);
    let (r, w) = prot_rw(mbi.Protect);
    Some((lo, hi, r, w))
}

pub fn vmas(writable_only: bool) -> Vec<(usize, usize)> {
    Vmas::scan_all()
        .into_iter()
        .filter(|&(_, _, r, w)| r && (!writable_only || w))
        .map(|(lo, hi, _, _)| (lo, hi))
        .collect()
}

pub fn is_readable(address: usize, len: usize) -> bool {
    if address < 0x1_0000 || len == 0 {
        return false;
    }
    let Some((_, hi, r, _)) = vma_of(address) else {
        return false;
    };
    r && address.saturating_add(len) <= hi
}

pub fn is_writable(address: usize, len: usize) -> bool {
    if address < 0x1_0000 || len == 0 {
        return false;
    }
    let Some((_, hi, _, w)) = vma_of(address) else {
        return false;
    };
    w && address.saturating_add(len) <= hi
}

pub fn write_bytes(address: usize, data: &[u8]) -> bool {
    if data.is_empty() {
        return true;
    }
    if !is_writable(address, data.len()) {
        return false;
    }
    let mut written = 0;
    let ok = unsafe {
        WriteProcessMemory(
            GetCurrentProcess(),
            address as *mut c_void,
            data.as_ptr().cast(),
            data.len(),
            &mut written,
        )
    };
    ok != 0 && written == data.len()
}

pub fn write_bytes_in(vmas: &Vmas, address: usize, data: &[u8]) -> bool {
    if data.is_empty() {
        return true;
    }
    let Some((_, hi, _, w)) = vmas.of(address) else {
        return false;
    };
    if !w || address.saturating_add(data.len()) > hi {
        return false;
    }
    let mut written = 0;
    let ok = unsafe {
        WriteProcessMemory(
            GetCurrentProcess(),
            address as *mut c_void,
            data.as_ptr().cast(),
            data.len(),
            &mut written,
        )
    };
    ok != 0 && written == data.len()
}

pub fn current_tid() -> u32 {
    unsafe { GetCurrentThreadId() }
}

pub fn tick_ms() -> u64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_millis() as u64
}

/// Every range in use (committed or reserved), sorted: a fixed-address allocation fails on either.
pub fn mapped_ranges() -> Vec<(usize, usize)> {
    use windows_sys::Win32::System::Memory::MEM_FREE;
    let mut out = Vec::new();
    let mut addr: usize = 0x1_0000;
    let mut mbi: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
    let sz = std::mem::size_of::<MEMORY_BASIC_INFORMATION>();
    while unsafe { VirtualQuery(addr as *const c_void, &mut mbi, sz) } == sz {
        let lo = mbi.BaseAddress as usize;
        let hi = lo.saturating_add(mbi.RegionSize);
        if hi <= addr {
            break;
        }
        if mbi.State != MEM_FREE && lo >= 0x1_0000 {
            out.push((lo, hi));
        }
        addr = hi;
        if addr >= 0x7FFF_FFFF_0000 {
            break;
        }
    }
    out.sort_unstable();
    out
}

/// Commits `len` zeroed read-write bytes at exactly `at`, failing (and committing nothing) when anything is there.
pub fn alloc_fixed_rw(at: usize, len: usize) -> bool {
    use windows_sys::Win32::System::Memory::{VirtualAlloc, MEM_COMMIT, MEM_RESERVE, PAGE_READWRITE};
    // SAFETY: a fresh anonymous commit at an address nothing owns (the call fails otherwise).
    let p = unsafe { VirtualAlloc(at as *const c_void, len, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE) };
    p as usize == at
}

/// Makes `len` bytes at `at` (inside a block of ours) inaccessible, as a guard.
pub fn protect_none(at: usize, len: usize) {
    use windows_sys::Win32::System::Memory::{VirtualProtect, PAGE_NOACCESS};
    let mut old = 0u32;
    // SAFETY: the caller owns the range (a block from `alloc_fixed_rw`).
    unsafe { VirtualProtect(at as *const c_void, len, PAGE_NOACCESS, &mut old) };
}

#[cfg(test)]
mod region_tests {
    use super::*;
    use windows_sys::Win32::System::Memory::{MEM_RELEASE, MEM_RESERVE, VirtualAlloc, VirtualFree};

    const PAGES: usize = 1024;

    fn alloc() -> usize {
        let p = unsafe { VirtualAlloc(std::ptr::null(), PAGES * 0x1000, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE) } as usize;
        assert_ne!(p, 0);
        p
    }

    fn free(p: usize) {
        unsafe { VirtualFree(p as *mut c_void, 0, MEM_RELEASE) };
    }

    #[test]
    fn a_region_asked_from_its_top_down_is_one_cache_entry() {
        let p = alloc();
        let v = Vmas::read().unwrap();
        for i in (0..PAGES).rev() {
            assert_eq!(v.of(p + i * 0x1000 + 8), Some((p, p + PAGES * 0x1000, true, true)));
        }
        assert_eq!(v.entries.lock().unwrap().len(), 1, "each lower page used to add an entry and cost a query");
        free(p);
    }

    #[test]
    fn a_protected_page_splits_the_region_and_is_never_readable() {
        let p = alloc();
        protect_none(p + 0x10_000, 0x1000);
        let v = Vmas::read().unwrap();
        // above the hole first: its entry must not reach down over it
        assert_eq!(v.of(p + 0x12_000), Some((p + 0x12_000, p + PAGES * 0x1000, true, true)));
        assert_eq!(v.of(p + 0x10_008), None);
        assert_eq!(v.of(p + 0x8000), Some((p, p + 0x10_000, true, true)));
        let mut b = [0u8; 8];
        assert!(!bytes(p + 0x10_000, &mut b));
        assert!(!bytes(p + 0xFFFC, &mut b), "a read that runs into the hole fails");
        assert!(bytes(p + 0xFFF8, &mut b));
        free(p);
        assert_eq!(whole_region(p).map(|r| r.2), Some(false), "freed memory is not readable");
        assert_eq!(v.of(0x10), None);
    }
}
