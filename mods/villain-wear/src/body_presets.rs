//! Body presets (Body tab, "Presets"): named sets of the body sliders and the size, kept per character model in
//! `villain-wear-bodypresets-<model>.txt` beside the DLL. Config `body_presets = on|off` (default on) in
//! villain-wear-render.txt. Pure part and tests: `cac_body_pure::presets`.
//!
//! Ported from the idea of Modmee 0.41.1 body_presets.inc (KLVS, Z-ROX), GPL-3.0-or-later: named body choices kept and
//! put on again. Saving a preset writes this file at once (a new file, never a body or skin file); applying one only
//! moves the sliders, so it is worn and saved by Wear like any slider change.

use std::sync::atomic::{AtomicBool, Ordering::*};
use std::sync::Mutex;

use cac_body_pure::presets as ps;
use cac_body_pure::shared;

pub static ENABLED: AtomicBool = AtomicBool::new(true);
static RELOAD: AtomicBool = AtomicBool::new(false);

struct St {
    model: u64,
}

static ST: Mutex<St> = Mutex::new(St { model: 0 });

fn note(what: &str, detail: &str) {
    crate::log(&format!("body presets: {what} {detail}"));
}

fn write(model: u64, text: &str) {
    let Some(p) = crate::beside(&ps::file_name(model)) else {
        note("save_failed", &format!("model={model:#x} no folder beside the DLL"));
        return;
    };
    let tmp = p.with_extension("tmp");
    match std::fs::write(&tmp, text).and_then(|()| std::fs::rename(&tmp, &p)) {
        Ok(()) => note("saved", &format!("model={model:#x}")),
        Err(e) => note("save_failed", &format!("model={model:#x} {e}")),
    }
}

/// An unsaved change of the list belonging to `st_model` has to be written before the list is read again for another
/// character or from the file (Modmee body_presets.inc:12-40: a pending change is flushed before the list is replaced).
fn needs_flush(st_model: u64, rev: u64, saved_rev: u64) -> bool {
    st_model != 0 && rev != saved_rev
}

/// Menu opened: the list is read again from the file.
pub fn reload_on_open() {
    RELOAD.store(true, Relaxed);
}

/// On the game's script thread, every script tick (cheap: the file is touched on a character change or a list change).
pub fn tick() {
    if !ENABLED.load(Relaxed) {
        return;
    }
    let Ok(mut st) = ST.try_lock() else { return };
    let model = shared::lock().model;
    if model == 0 {
        return;
    }
    if model != st.model || RELOAD.swap(false, Relaxed) {
        let pending = {
            let mut g = ps::lock();
            needs_flush(st.model, g.rev, g.saved_rev).then(|| {
                g.saved_rev = g.rev;
                ps::to_text(&g.list)
            })
        };
        if let Some(text) = pending {
            write(st.model, &text);
        }
        st.model = model;
        let (list, bad) = crate::beside(&ps::file_name(model))
            .and_then(|p| std::fs::read_to_string(p).ok())
            .filter(|t| t.len() < 256 * 1024)
            .map_or((Vec::new(), 0), |t| ps::from_text(&t));
        let mut g = ps::lock();
        g.enabled = true;
        note("character", &format!("model={model:#x} presets={} refused_lines={bad}", list.len()));
        g.list = list;
        g.sel = None;
        g.rev += 1;
        g.saved_rev = g.rev;
        return;
    }
    let text = {
        let mut g = ps::lock();
        g.enabled = true;
        if g.rev == g.saved_rev {
            return;
        }
        g.saved_rev = g.rev;
        ps::to_text(&g.list)
    };
    write(model, &text);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flush_only_an_unsaved_list_of_a_known_character() {
        assert!(needs_flush(5, 3, 2));
        assert!(!needs_flush(5, 3, 3));
        assert!(!needs_flush(0, 3, 2));
    }
}
