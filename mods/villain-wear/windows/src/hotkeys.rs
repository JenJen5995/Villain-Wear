//! The Windows side of the hotkey interface (PengVIn: src/hotkeys.rs, the Hotkey Editor's rebindable actions). On
//! Windows the keys come from `villain-wear-render.txt` (`studio_key`, `studio_pad`, `compare_key`, `section_cam_key`,
//! `focus_key`, `save_key`; parsed and validated in `cac_core::hotkey_cfg`). The defaults are the old fixed keys: F3 or
//! RB + D-pad Left opens the studio, C holds the compare view, Numpad * toggles the section camera, V moves the
//! focus, backslash saves (Shift + backslash wears). Focus, Save and Wear stay keymap keys.

use std::sync::atomic::Ordering::Relaxed;
use std::sync::atomic::{AtomicBool, AtomicU32};
use std::sync::RwLock;

use cac_core::hotkey_cfg::{self, Hotkeys};
use cac_input_pure::InputSink;
use cac_ui::app::PadButton;
use cac_ui::keymap;

pub const ACT_SECTION_CAM: u32 = 1 << 0;
pub const ACT_CYCLE_FOCUS: u32 = 1 << 1;
pub const ACT_SAVE_LOOK: u32 = 1 << 2;
pub const ACT_WEAR_LOOK: u32 = 1 << 3;

/// Focus, Save and Wear come as keymap keys here (PengVIn: host actions).
pub const HOST_ACTIONS: bool = false;

static PENDING: AtomicU32 = AtomicU32::new(0);
static COMPARE: AtomicBool = AtomicBool::new(false);
static KEYS: RwLock<Option<Hotkeys>> = RwLock::new(None);

fn keys() -> Hotkeys {
    KEYS.read().ok().and_then(|k| *k).unwrap_or_default()
}

/// A key some studio feature already uses, so a rebinding of another action may not take it.
fn reserved(vk: u16) -> bool {
    keymap::key_of(vk, false).is_some()
        || keymap::key_of(vk, true).is_some()
        || is_camera_key(vk)
        || matches!(vk, keymap::VK_F3 | keymap::VK_C | keymap::VK_V | keymap::VK_MULTIPLY | 0x25..=0x28 | 0x1B | 0x0D | 0x08)
}

fn is_camera_key(vk: u16) -> bool {
    use keymap::*;
    [VK_NUMPAD4, VK_NUMPAD6, VK_NUMPAD8, VK_NUMPAD2, VK_ADD, VK_SUBTRACT].contains(&vk)
}

/// Mod load: reads the keys from the config text; a bad value is logged and its default kept.
pub fn configure(cfg: &str) {
    let (h, warnings) = Hotkeys::parse(cfg, reserved);
    for w in &warnings {
        crate::log(&format!("hotkeys: {w}"));
    }
    crate::log(&format!(
        "hotkeys: {}; compare {}, section camera {}, focus {}, save {}",
        h.open_hint(),
        hotkey_cfg::pretty_key(h.compare_key),
        hotkey_cfg::pretty_key(h.section_cam_key),
        hotkey_cfg::pretty_key(h.focus_key),
        hotkey_cfg::pretty_key(h.save_key)
    ));
    if let Ok(mut k) = KEYS.write() {
        *k = Some(h);
    }
}

/// Puts the open key and the pad chord on the input sink (before the hooks run).
pub fn apply_sink(sink: &InputSink) {
    let h = keys();
    sink.set_open_key(h.studio_key.map_or(0, u32::from));
    match h.studio_pad {
        Some(c) => sink.set_chord(c.first, c.mask),
        None => sink.set_chord(0, 0),
    }
}

/// A key as the shared keymap knows it: the configured focus / save keys read as V / backslash.
pub fn remap_vk(vk: u16) -> u16 {
    keys().remap_vk(vk)
}

/// A key from the overlay's input: the compare key holds the compare view; the section camera key is taken on the
/// next frame.
pub fn on_key(vk: u16, down: bool) {
    let h = keys();
    if vk == h.compare_key {
        COMPARE.store(down, Relaxed);
    }
    if down && vk == h.section_cam_key {
        PENDING.fetch_or(ACT_SECTION_CAM, Relaxed);
    }
}

pub fn take_pending_actions() -> u32 {
    PENDING.swap(0, Relaxed)
}

pub fn is_compare_down() -> bool {
    COMPARE.load(Relaxed)
}

/// The studio toggle's binding: always present on Windows (PengVIn: the Hotkey Editor's chords).
pub fn toggle_studio_binding() -> Option<()> {
    Some(())
}

fn pad_button(bit: u16) -> Option<PadButton> {
    use cac_core::anim_wheel::pad;
    Some(match bit {
        b if b == pad::A => PadButton::A,
        b if b == pad::B => PadButton::B,
        b if b == pad::X => PadButton::X,
        b if b == pad::Y => PadButton::Y,
        b if b == pad::LB => PadButton::Lb,
        b if b == pad::RB => PadButton::Rb,
        b if b == pad::L3 => PadButton::Ls,
        b if b == pad::R3 => PadButton::Rs,
        b if b == pad::BACK => PadButton::View,
        b if b == pad::START => PadButton::Menu,
        b if b == pad::UP => PadButton::Up,
        b if b == pad::DOWN => PadButton::Down,
        b if b == pad::LEFT => PadButton::Left,
        b if b == pad::RIGHT => PadButton::Right,
        _ => return None,
    })
}

/// The hint bar's Close entry for the studio toggle: its key, and its pad chord in press order.
pub fn toggle_studio_hint(_: ()) -> (Option<String>, Vec<PadButton>) {
    let h = keys();
    let key = h.studio_key.map(hotkey_cfg::pretty_key);
    let pad = h.studio_pad.map(|c| hotkey_cfg::pad_bits_in_order(c).into_iter().filter_map(pad_button).collect()).unwrap_or_default();
    (key, pad)
}

/// The overlay's start line: how the studio opens.
pub fn open_hint() -> String {
    keys().open_hint()
}

/// Mod load (anim_wheel::configure): no Hotkey Editor on Windows; the wheel keeps its config's key and pad chord.
pub fn register_anim_wheel(_wheel: Option<cac_core::anim_wheel::Config>) {}

/// The wheel's input from a Hotkey Editor binding: none on Windows (the config's key and chord are read instead).
pub fn anim_wheel_input(_buttons: u16) -> Option<(bool, u16, bool, bool)> {
    None
}

/// The wheel's binding as text: none on Windows (the hint shows the config's key and chord).
pub fn format_anim_wheel_binding() -> Option<String> {
    None
}

/// A wheel press from the Hotkey Editor: none on Windows.
pub fn take_anim_wheel_pressed() -> bool {
    false
}
