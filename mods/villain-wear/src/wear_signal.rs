//! Tells other mods that the player pressed Wear (or Reset) in the menu: a small block of memory at a fixed address,
//! the mark `VWWEAR01` and a count that goes up by one a press.
//!
//! Why: Contractor puts a disguise back on when the game dresses the lead again, and by the clothes alone it cannot
//! tell that from a look chosen here (2026-12-25: a worn look, face included, was undone within a second). Only the
//! player's own presses count: the hair and eye colour this mod puts back by itself are not a choice.

use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering::*};

const MARK: u64 = u64::from_le_bytes(*b"VWWEAR01");
/// Tried in turn; the reader (Contractor's `lib\contractor_wear.luau`) looks at the same ones.
const SPOTS: [usize; 2] = [0x6D00_0000_0000, 0x6D10_0000_0000];
const NONE: usize = usize::MAX;
/// The block: 0 not made yet, `NONE` no room (then nothing is told, and Contractor does as it always did).
static AT: AtomicUsize = AtomicUsize::new(0);

fn make(spots: &[usize]) -> usize {
    for &at in spots {
        // a block from before a reload of this DLL is taken up again
        if crate::mem::u64(at) == Some(MARK) {
            return at;
        }
        if crate::mem::alloc_fixed_rw(at, 0x1000) {
            // SAFETY: a fresh zeroed page of ours, aligned; the count is 0 before the mark makes it readable.
            unsafe { (*(at as *const std::sync::atomic::AtomicU64)).store(MARK, Release) };
            return at;
        }
    }
    NONE
}

fn count_up(at: usize) {
    if at != 0 && at != NONE {
        // SAFETY: `make` gave this address: a page of ours that is never freed.
        unsafe { (*((at + 8) as *const AtomicU32)).fetch_add(1, AcqRel) };
    }
}

/// Script thread, every tick: the block is there before the first press, so a reader knows the count it started from.
pub fn publish() {
    if AT.load(Acquire) == 0 {
        let _ = AT.compare_exchange(0, make(&SPOTS), AcqRel, Acquire);
    }
}

/// The player pressed Wear or Reset.
pub fn pressed() {
    count_up(AT.load(Acquire));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_press_counts_and_a_reload_keeps_the_block() {
        let spots = [0x6E00_0000_0000usize];
        let at = make(&spots);
        assert_eq!(at, spots[0]);
        assert_eq!((crate::mem::u64(at), crate::mem::u32(at + 8)), (Some(MARK), Some(0)));
        count_up(at);
        count_up(at);
        assert_eq!(make(&spots), at);
        assert_eq!(crate::mem::u32(at + 8), Some(2));
    }

    #[test]
    fn a_taken_place_is_left_alone() {
        let spots = [0x6E10_0000_0000usize, 0x6E20_0000_0000];
        assert!(crate::mem::alloc_fixed_rw(spots[0], 0x1000)); // someone else's page
        assert_eq!(make(&spots), spots[1]);
        assert_eq!(crate::mem::u64(spots[0]), Some(0));
        assert_eq!(make(&spots[..1]), NONE);
        count_up(NONE);
        count_up(0);
    }
}
