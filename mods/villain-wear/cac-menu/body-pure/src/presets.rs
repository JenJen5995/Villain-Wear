//! Body presets, the pure part: named sets of the body sliders and the size, saved per character and applied in one
//! press. The game side (the file) is `body_presets.rs` in the DLL; applying goes through `shared::ui_apply`.
//!
//! Ported from the idea of Modmee 0.41.1 body_presets.inc (KLVS, Z-ROX), GPL-3.0-or-later: named body choices that can
//! be kept and put on again. The file holds each preset as the body file's own lines (`size`, `c <id> <value>`), so the
//! same clamps and refusals apply on load.

use std::sync::{Mutex, MutexGuard};

use crate::Overrides;

pub const MAX_PRESETS: usize = 16;
pub const MAX_NAME: usize = 24;

#[derive(Clone, Debug, PartialEq)]
pub struct Preset {
    pub name: String,
    pub ov: Overrides,
}

pub struct PresetShared {
    pub enabled: bool,
    pub list: Vec<Preset>,
    /// The preset last applied or saved (the one Delete takes).
    pub sel: Option<usize>,
    /// Bumped by every change of the list; the DLL writes the file when it differs from `saved_rev`.
    pub rev: u64,
    pub saved_rev: u64,
}

static PRESETS: Mutex<PresetShared> = Mutex::new(PresetShared { enabled: false, list: Vec::new(), sel: None, rev: 0, saved_rev: 0 });

pub fn lock() -> MutexGuard<'static, PresetShared> {
    PRESETS.lock().unwrap_or_else(|e| e.into_inner())
}

/// A name as kept: ASCII letters, digits, space, `-` and `_`, trimmed, at most `MAX_NAME` long. `None` when nothing is left.
pub fn clean_name(s: &str) -> Option<String> {
    let t: String = s.chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '-' | '_')).take(MAX_NAME).collect();
    let t = t.trim().to_string();
    (!t.is_empty()).then_some(t)
}

/// "Preset 1", "Preset 2"...: the lowest number not taken.
pub fn next_name(list: &[Preset]) -> String {
    (1..).map(|n| format!("Preset {n}")).find(|n| !list.iter().any(|p| p.name.eq_ignore_ascii_case(n))).unwrap_or_default()
}

pub fn file_name(model: u64) -> String {
    format!("villain-wear-bodypresets-{model:016x}.txt")
}

/// `preset <name>` then that preset's body lines.
pub fn to_text(list: &[Preset]) -> String {
    let mut t = String::from("# Villain Wear body presets (one file per character model); edits are clamped on load\n");
    for p in list {
        t.push_str(&format!("preset {}\n", p.name));
        t.extend(crate::to_text(&p.ov, None).lines().filter(|l| !l.starts_with('#')).map(|l| format!("{l}\n")));
    }
    t
}

/// The presets of a file (at most `MAX_PRESETS`) and how many lines were refused.
pub fn from_text(text: &str) -> (Vec<Preset>, usize) {
    let mut out: Vec<(Option<String>, String)> = Vec::new();
    let mut refused = 0;
    for line in text.lines() {
        let l = line.trim();
        if let Some(name) = l.strip_prefix("preset ") {
            out.push((clean_name(name), String::new()));
        } else if l.is_empty() || l.starts_with('#') {
        } else if let Some(cur) = out.last_mut() {
            cur.1.push_str(l);
            cur.1.push('\n');
        } else {
            refused += 1;
        }
    }
    let mut list: Vec<Preset> = Vec::new();
    for (name, body) in out {
        let l = crate::from_text(&body);
        refused += l.refused;
        match name {
            Some(n) if list.len() < MAX_PRESETS && !list.iter().any(|p| p.name.eq_ignore_ascii_case(&n)) => list.push(Preset { name: n, ov: l.ov }),
            _ => refused += 1,
        }
    }
    (list, refused)
}

/// Parses `body_presets = on|off` (default on).
pub fn parse_config(text: &str) -> bool {
    let mut on = true;
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or("");
        if let Some((k, v)) = line.split_once('=') {
            if k.trim().eq_ignore_ascii_case("body_presets") {
                on = !matches!(v.trim().to_ascii_lowercase().as_str(), "off" | "0" | "no" | "false");
            }
        }
    }
    on
}

/// UI: keeps the choices `ov` as a new preset and selects it. False when there is nothing to keep or no room.
pub fn ui_save(ov: &Overrides) -> bool {
    let mut g = lock();
    if !g.enabled || ov.is_empty() || g.list.len() >= MAX_PRESETS {
        return false;
    }
    let name = next_name(&g.list);
    g.list.push(Preset { name, ov: ov.clone() });
    g.sel = Some(g.list.len() - 1);
    g.rev += 1;
    true
}

/// UI: the choices of preset `i` (selected).
pub fn ui_pick(i: usize) -> Option<Overrides> {
    let mut g = lock();
    let ov = g.list.get(i)?.ov.clone();
    g.sel = Some(i);
    Some(ov)
}

/// UI: removes the selected preset.
pub fn ui_delete() -> bool {
    let mut g = lock();
    let Some(i) = g.sel.filter(|i| *i < g.list.len()) else { return false };
    g.list.remove(i);
    g.sel = None;
    g.rev += 1;
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ov(size: Option<f32>, ctl: &[(u32, f32)]) -> Overrides {
        let mut o = Overrides::new();
        o.size = size;
        for (id, v) in ctl {
            assert!(o.set(*id, Some(*v)), "id {id:#x} offered");
        }
        o
    }

    fn some_id() -> u32 {
        crate::SLIDERS[0].kind.ids()[0]
    }

    #[test]
    fn names_are_cleaned_and_numbered() {
        assert_eq!(clean_name("  My Look-2_x! "), Some("My Look-2_x".to_string()));
        assert_eq!(clean_name("!!!"), None);
        assert_eq!(clean_name(&"a".repeat(60)).unwrap().len(), MAX_NAME);
        let mk = |n: &str| Preset { name: n.into(), ov: Overrides::new() };
        assert_eq!(next_name(&[]), "Preset 1");
        assert_eq!(next_name(&[mk("Preset 1"), mk("preset 3")]), "Preset 2");
    }

    #[test]
    fn file_round_trip() {
        let id = some_id();
        let list = vec![
            Preset { name: "Slim".into(), ov: ov(Some(0.9), &[(id, 0.5)]) },
            Preset { name: "Preset 2".into(), ov: ov(None, &[(id, -0.25)]) },
        ];
        let (back, bad) = from_text(&to_text(&list));
        assert_eq!(bad, 0);
        assert_eq!(back.len(), 2);
        assert_eq!(back[0].name, "Slim");
        assert_eq!(back[0].ov.size, Some(0.9));
        assert_eq!(back[0].ov.get(id), Some(0.5));
        assert_eq!(back[1].ov.get(id), Some(-0.25));
    }

    #[test]
    fn bad_lines_duplicates_and_the_cap_are_refused() {
        let (l, bad) = from_text("stray\npreset A\nc zzzz 1\npreset a\npreset !!!\npreset B\nsize 1.1\n");
        assert_eq!(l.len(), 2, "A and B stay");
        assert_eq!(l[1].ov.size, Some(1.1));
        assert_eq!(bad, 4, "stray line, bad control, duplicate, empty name");
        let many: String = (0..MAX_PRESETS + 3).map(|i| format!("preset P{i}\nsize 1.0\n")).collect();
        assert_eq!(from_text(&many).0.len(), MAX_PRESETS);
    }

    #[test]
    fn config_default_on() {
        assert!(parse_config(""));
        assert!(!parse_config("body_presets = off"));
    }

    #[test]
    fn save_pick_delete() {
        let _g = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        {
            let mut g = lock();
            *g = PresetShared { enabled: true, list: Vec::new(), sel: None, rev: 0, saved_rev: 0 };
        }
        assert!(!ui_save(&Overrides::new()), "nothing to keep");
        let o = ov(Some(1.1), &[]);
        assert!(ui_save(&o));
        assert!(ui_save(&o));
        let (n, rev) = {
            let g = lock();
            (g.list[1].name.clone(), g.rev)
        };
        assert_eq!((n, rev), ("Preset 2".to_string(), 2));
        assert_eq!(ui_pick(0), Some(o));
        assert!(ui_delete());
        let n = lock().list.len();
        assert_eq!(n, 1);
        assert!(!ui_delete(), "nothing selected");
        assert_eq!(ui_pick(5), None);
        lock().enabled = false;
    }

    static TEST_LOCK: Mutex<()> = Mutex::new(());
}
