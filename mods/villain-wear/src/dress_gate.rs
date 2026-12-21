//! Dress gate, state shared between the menu's wear (player_wear), the take-off paths (undress) and the dressing hook
//! (pswap/wears.rs `dress_gate`). The rules are `dress_gate_logic`. Port of Modmee 0.41.1 dressgate.inc (KLVS and
//! Z-ROX, GPL-3.0-or-later). Render config `dress_gate = on|off` (default off: not yet run in the title).
//!
//! The set is what Villain Wear last put on the played character through the menu, with the pieces the title had
//! worn before it (the base of each kind). Anything that takes clothes off again (Take Off Everything, Stay
//! Undressed, a removed card, a Restore, a save load) drops the set, so the gate never puts back what was taken off.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::sync::Mutex;

static ON: AtomicBool = AtomicBool::new(false);
static GEN: AtomicU32 = AtomicU32::new(0);
/// (generation, the set's (item, variant) pairs, the title's items before it).
static PUBLISHED: Mutex<Option<(u32, Vec<(u32, u32)>, Vec<u32>)>> = Mutex::new(None);

/// Start-up: `dress_gate = on` in the render config.
pub fn configure(cfg: &str) {
    ON.store(crate::wears_logic::parse_flag(cfg, "dress_gate"), Relaxed);
    if ON.load(Relaxed) {
        crate::log("dress gate: on (the title's own dressing of the played character keeps the worn look)");
    }
}

pub fn on() -> bool {
    ON.load(Relaxed)
}

/// player_wear: a look went on the played character (its live pairs) over the items the title had worn.
pub fn publish(pairs: &[(u32, u32)], before: &[u32]) {
    if !on() || pairs.is_empty() {
        return;
    }
    if let Ok(mut p) = PUBLISHED.lock() {
        *p = Some((GEN.fetch_add(1, Relaxed) + 1, pairs.to_vec(), before.to_vec()));
    }
}

/// Something took clothes off, or the session changed: no set.
pub fn clear() {
    if let Ok(mut p) = PUBLISHED.lock() {
        if p.take().is_some() {
            GEN.fetch_add(1, Relaxed);
        }
    }
}

/// The published set when it is newer than `seen`.
pub fn take_if_new(seen: u32) -> Option<(u32, Vec<(u32, u32)>, Vec<u32>)> {
    let p = PUBLISHED.try_lock().ok()?;
    p.as_ref().filter(|s| s.0 != seen).cloned()
}

/// The generation now (0: no set).
pub fn generation() -> u32 {
    PUBLISHED.try_lock().ok().and_then(|p| p.as_ref().map(|s| s.0)).unwrap_or(0)
}
