//! The pure decisions of the player's look handling, ported from the Vicky mod and kept free of the game and of
//! Windows so they run in host tests (`wears-pure`): the COMMIT gate and the category-skip planner (the fix for the
//! invisible player), the "what to put on in place of this appearance" table, the repeat filter, the saved-outfit
//! window and the settings text. `wears.rs` reads the game and executes what this decides.

use std::time::Duration;

/// Lucia's own body parts (bodypart components of her wardrobe that cs_vicki's has not).
#[rustfmt::skip]
pub const LUCIA_BODY: [u32; 28] = [
    0x0156_dbab, 0x06be_d6f8, 0x07d2_7af3, 0x144e_6ee3, 0x1c2a_333b, 0x1da9_07af, 0x202c_c73f, 0x343c_3d48,
    0x4086_335a, 0x492e_ee75, 0x4940_0ca6, 0x5ba5_864b, 0x5ca5_6403, 0x5f68_91a8, 0x6675_a3a8, 0x998d_7603,
    0x9b09_8d4e, 0xa4ee_28a8, 0xabc6_37da, 0xb669_3d58, 0xc4a5_0ff5, 0xc692_bc3f, 0xcd0b_9b15, 0xdc18_0dce,
    0xdd50_0b66, 0xdde9_3772, 0xf058_5a87, 0xf4bb_0664,
];

/// The other model's body (skin, head): pieces found in each of its looks and in none of the looks the
/// game composes from its wardrobe, which is why the player is invisible in those.
#[rustfmt::skip]
pub const OTHER_BODY: [(u32, u32); 16] = [
    (0x0e90_6361, 0x44e2_1c90),
    (0x1036_32d5, 0x44e2_1c90),
    (0x222a_479c, 0x9dbb_fb97),
    (0x2ad6_cf0d, 0x44e2_1c90),
    (0x322b_75c7, 0x44e2_1c90),
    (0x49ac_91c5, 0x44e2_1c90),
    (0x4d15_6356, 0x44e2_1c90),
    (0x4ddc_4266, 0x44e2_1c90),
    (0x56c8_472f, 0x44e2_1c90),
    (0x614a_8cef, 0x44e2_1c90),
    (0x85de_0416, 0x44e2_1c90),
    (0x9349_b1d7, 0x44e2_1c90),
    (0xb233_fc57, 0x44e2_1c90),
    (0xc05b_9e31, 0x44e2_1c90),
    (0xd8e9_5667, 0x44e2_1c90),
    (0xe76e_e9cc, 0x44e2_1c90),
];

/// Pieces that every look composed for the player holds (both models have them).
pub const PLAYER_COMPOSED: [u32; 13] = [0x01f8_3d44, 0x0a47_80c5, 0x3845_e72b, 0x3f39_c350, 0x4a8d_f156, 0x535c_3858, 0x55bc_168d, 0x72c8_3830, 0x9187_134f, 0x9a20_772d, 0x9c73_231c, 0xadb2_06b7, 0xc16b_785b];

/// The state entries of the composer: 0x80 bytes each, a state being (generation << 16) | index.
pub const ENTRY_SIZE: usize = 0x80;
/// A piece list may hold at most this many pieces (the game's count is a byte).
pub const MAX_PIECES: usize = 0xff;
/// How many of the player's composed ids a commit must hold to be the player's.
pub const MIN_SHARED: usize = 10;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Wardrobe {
    Off,
    On,
    Auto,
}

/// What the COMMIT hook does with a composed look of these piece ids.
#[derive(Debug, PartialEq, Eq)]
pub enum Gate {
    /// Not the player's look (or no room): leave it alone. Carries the counts for the log.
    LeaveAlone { lucia: usize, shared: usize },
    Act,
}

/// The gate: a look is the player's wardrobe look when it holds none of Lucia's own body parts and at least
/// `MIN_SHARED` of the pieces every composed player look holds; and there must be room for the other body.
pub fn commit_gate(ids: &[u32]) -> Gate {
    let count = ids.len();
    let lucia = ids.iter().filter(|c| LUCIA_BODY.contains(c)).count();
    let shared = PLAYER_COMPOSED.iter().filter(|c| ids.contains(c)).count();
    if count == 0 || count + OTHER_BODY.len() > MAX_PIECES || lucia != 0 || shared < MIN_SHARED {
        return Gate::LeaveAlone { lucia, shared };
    }
    Gate::Act
}

/// The state handle of the composer entry at `entry` in the pool at `pool` (None: not an entry of the pool).
pub fn commit_handle(entry: usize, pool: usize, generation: u16) -> Option<u32> {
    if entry < pool || (entry - pool) % ENTRY_SIZE != 0 {
        return None;
    }
    Some(((entry - pool) / ENTRY_SIZE) as u32 | (generation as u32) << 16)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Remove(u32),
    Add { component: u32, hash: u32 },
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Plan {
    pub ops: Vec<Op>,
    pub left_out: usize,
    pub replaced: usize,
}

/// What to do to add the pieces of `wanted` to a look that holds `held` (component, its category). A wanted piece
/// the look already holds is skipped. One whose category another held piece has is left out, or with `replace` it
/// takes that piece's place (unless that piece is in `wanted` too). `limit` caps the look's piece count.
/// This is the Vicky mod's `add_missing`, step for step: removals change `held` for the pieces after them.
pub fn plan_add_missing(held_now: &[(u32, Option<u32>)], wanted: &[(u32, u32)], limit: usize, replace: bool, category_of: &dyn Fn(u32) -> Option<u32>) -> Plan {
    let mut held: Vec<(u32, Option<u32>)> = held_now.to_vec();
    let mut plan = Plan::default();
    for &(component, hash) in wanted {
        if held.iter().any(|h| h.0 == component) {
            continue;
        }
        let category = category_of(component);
        let others: Vec<u32> = category
            .map(|k| held.iter().filter(|h| h.1 == Some(k) && !wanted.iter().any(|w| w.0 == h.0)).map(|h| h.0).collect())
            .unwrap_or_default();
        if !others.is_empty() {
            if !replace {
                plan.left_out += 1;
                continue;
            }
            for other in &others {
                plan.ops.push(Op::Remove(*other));
                held.retain(|h| h.0 != *other);
            }
            plan.replaced += 1;
        } else if !replace && category.is_some_and(|k| held.iter().any(|h| h.1 == Some(k))) {
            plan.left_out += 1;
            continue;
        }
        if held.len() >= limit {
            break;
        }
        plan.ops.push(Op::Add { component, hash });
        held.push((component, category));
    }
    plan
}

/// What to dress in place of an appearance the game asks for: `Some(look)` or None (leave it).
/// `kind` is the appearance's kind byte (low nibble: 1 a single item, 3 a composed look); `filed` its filed hash.
#[allow(clippy::too_many_arguments)]
pub fn worn_decision(
    kind: Option<u8>,
    filed: u32,
    restore: bool,
    wardrobe: Wardrobe,
    lucias_body: Option<bool>,
    own_look: u64,
    other_look: u64,
    wears_filed: usize,
) -> Option<u64> {
    let composed = kind.is_some_and(|k| k & 0xf == 3);
    if restore {
        return (composed && own_look != 0 && lucias_body == Some(false)).then_some(own_look);
    }
    // A single item (a bag, a prop) is added to what she wears: replacing it with the other model's whole look
    // would undo her hair and clothes.
    if kind.is_some_and(|k| k & 0xf == 1) {
        return None;
    }
    if composed {
        match wardrobe {
            Wardrobe::On => return None,
            Wardrobe::Auto if !lucias_body.unwrap_or(false) => return None,
            _ => {}
        }
    }
    (filed as usize != wears_filed).then_some(other_look)
}

/// The repeat filter: the same request for the same ped within `RUN` is answered "done" and left out.
pub const REPEAT_RUN: Duration = Duration::from_millis(1000);

#[derive(Default)]
pub struct RepeatFilter<K: PartialEq + Copy> {
    last: Option<(K, Duration)>,
}

impl<K: PartialEq + Copy> RepeatFilter<K> {
    pub const fn new() -> Self {
        RepeatFilter { last: None }
    }
    pub fn reset(&mut self) {
        self.last = None;
    }
    /// True when `key` repeats the previous request within the run (it is skipped). Always remembers `key` at `now`.
    pub fn is_repeat(&mut self, key: K, now: Duration) -> bool {
        let repeat = self.last.as_ref().is_some_and(|(k, t)| *k == key && now.saturating_sub(*t) < REPEAT_RUN);
        self.last = Some((key, now));
        repeat
    }
}

/// The saved outfit is put on for the first `WINDOW` of a session only, so that what is taken off afterwards
/// stays off. `since` is how long ago the session started, or None when it is not known. NOTE (kept from the Vicky
/// mod, deliberately): an unknown start means the window stays open for the whole run; a game that was already
/// running when the hooks were placed gets its outfit on every commit until it is restarted.
pub const OUTFIT_WINDOW: Duration = Duration::from_secs(30);

pub fn outfit_window(since: Option<Duration>) -> bool {
    since.is_none_or(|t| t < OUTFIT_WINDOW)
}

/// Settings as read from the ini text, starting from the current values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Parsed {
    pub look: usize,
    pub wardrobe: Wardrobe,
    /// `mod = off` is true, `mod = on` false; None when the file has no `mod` line.
    pub mod_off: Option<bool>,
}

pub fn parse_settings(text: &str, look: usize, wardrobe: Wardrobe) -> Parsed {
    let mut out = Parsed { look, wardrobe, mod_off: None };
    for line in text.lines() {
        let line = line.split(';').next().unwrap_or("").trim();
        let Some((k, v)) = line.split_once('=') else { continue };
        let (k, v) = (k.trim().to_ascii_lowercase(), v.trim().to_ascii_lowercase());
        match k.as_str() {
            "look" => {
                if let Ok(n) = v.parse::<usize>() {
                    if n < 64 {
                        out.look = n;
                    }
                }
            }
            "wardrobe" => {
                out.wardrobe = match v.as_str() {
                    "on" | "1" => Wardrobe::On,
                    "auto" => Wardrobe::Auto,
                    _ => Wardrobe::Off,
                }
            }
            "mod" => out.mod_off = Some(matches!(v.as_str(), "off" | "0")),
            _ => {}
        }
    }
    out
}

// ---- settings and controls support (Villain Wear's studio look controls)

/// Whether the failure text of `wears::install` is a conflict with another tool's patch rather than a plain
/// failure. The texts come from `hook::redirect_call` ("{what}: bytes at {site} are {found}, not a call to
/// {target}") and `hook::write_live` ("{what}: the bytes at {at} changed before they were written"), where `what`
/// is "repeat filter" for the call site 0x19E4EC8: Menyoo's appearance swap, when armed, turns that call into a
/// call to its own routine. A prologue mismatch ("expected ...") is a different build or code not yet set up, not
/// another tool.
pub fn is_other_tool_refusal(reason: &str) -> bool {
    reason.starts_with("repeat filter:") || reason.contains("not a call to")
}

/// What the every-frame work does in one frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct TickActions {
    /// The mod was turned off or on: `wears_restore_changed`.
    pub restore: bool,
    /// "Put on now" was asked: `live_dress`.
    pub live: bool,
    /// The look changed: `wears_look_changed`.
    pub look: bool,
}

impl TickActions {
    pub fn any(&self) -> bool {
        self.restore || self.live || self.look
    }
}

/// Which actions run in a frame. With the frame work off nothing runs (none of them may call into the game from
/// the frame hook's threads); the caller still tracks what it has seen, so turning the work on later does not fire
/// changes made while it was off. The order the actions run in is restore, live, look.
pub fn tick_actions(frame_work_on: bool, look_changed: bool, restore_changed: bool, live_requested: bool) -> TickActions {
    if !frame_work_on {
        return TickActions::default();
    }
    TickActions { restore: restore_changed, live: live_requested, look: look_changed }
}

/// The `frame_work` key of `villain-wear-render.txt` (`frame_work = off | on`, `#` starts a comment). Default off;
/// anything but `on` is off; the last line wins.
pub fn parse_frame_work(text: &str) -> bool {
    parse_flag(text, "frame_work")
}

/// `studio_ui = on`: the Wardrobe Studio panel and model browser are connected to the studio bridge in the overlay (the UI
/// thread shows the real world status, entry decision and model verdicts). Default OFF, and it implies NOTHING else: it
/// does not enable `studio_adapter`, `gate_feed`, `frame_work` or any write, and it has no effect unless `mode = canvas`.
pub fn parse_studio_ui(text: &str) -> bool {
    parse_flag(text, "studio_ui")
}

/// The value of `key = value` in the config text (`#` starts a comment), lowercased; the last line wins. The key
/// must match exactly: `model = x` is not `mode`.
pub fn parse_value(text: &str, key: &str) -> Option<String> {
    let mut out = None;
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        let Some((k, v)) = line.split_once('=') else { continue };
        if k.trim().eq_ignore_ascii_case(key) {
            out = Some(v.trim().to_ascii_lowercase());
        }
    }
    out
}

/// `key = on` in the config text (`#` starts a comment); anything else, or no line, is off. The last line wins.
pub fn parse_flag(text: &str, key: &str) -> bool {
    let mut on = false;
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        let Some((k, v)) = line.split_once('=') else { continue };
        if k.trim().eq_ignore_ascii_case(key) {
            on = v.trim().eq_ignore_ascii_case("on");
        }
    }
    on
}

/// What the commit hook has done so far, for the studio's look page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CommitTally {
    /// Pieces of the last commit acted on, body pieces added to it, pieces left out for their category.
    pub pieces: usize,
    pub body_added: usize,
    pub left_out: usize,
    /// Commits acted on and commits left alone.
    pub acted: u64,
    pub left_alone: u64,
}

impl CommitTally {
    pub const fn new() -> Self {
        CommitTally { pieces: 0, body_added: 0, left_out: 0, acted: 0, left_alone: 0 }
    }
    pub fn note_acted(&mut self, pieces: usize, body_added: usize, left_out: usize) {
        self.pieces = pieces;
        self.body_added = body_added;
        self.left_out = left_out;
        self.acted = self.acted.saturating_add(1);
    }
    pub fn note_left_alone(&mut self) {
        self.left_alone = self.left_alone.saturating_add(1);
    }
    /// None until the hook has seen a commit.
    pub fn seen(&self) -> Option<CommitTally> {
        (self.acted != 0 || self.left_alone != 0).then_some(*self)
    }
}

/// How the next log line is handled by a `LogBudget`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogStep {
    /// Write the line.
    Log,
    /// The budget just ran out: write one "logging stopped" notice instead of the line.
    LimitNotice,
    /// Over budget: write nothing.
    Skip,
}

/// Caps LOG LINES only. The sampler/adapter loops call `next()` before each line and keep pumping whatever it
/// answers: a spent budget must never stop the pump or the routing of a restore (shutdown, fault).
#[derive(Clone, Debug)]
pub struct LogBudget {
    max: usize,
    used: usize,
    noted: bool,
}

impl LogBudget {
    pub fn new(max: usize) -> Self {
        Self { max, used: 0, noted: false }
    }

    pub fn next(&mut self) -> LogStep {
        if self.used < self.max {
            self.used += 1;
            LogStep::Log
        } else if !self.noted {
            self.noted = true;
            LogStep::LimitNotice
        } else {
            LogStep::Skip
        }
    }
}

/// A worn hair piece (hairstyle, beard, ...): its category, item and variant.
pub type HairPiece = (u32, u32, u32);

/// The hair in the title's own outfits for a lead who plays as another character. Those outfits are made on the lead, so
/// their hair is the lead's and normally left out; hair that changes while the clothes do not was chosen at a barber or
/// mirror and goes onto the character (owner 12-23: every change made in the title works with any model). Clothes other
/// than those the title had on the lead when the look was picked are an outfit change (a mission, the wardrobe, a shop)
/// and go onto the character too; the title putting the same clothes on again is none.
#[derive(Clone, Debug, Default)]
pub struct TitleHair {
    /// The hair before the first choice: back to it (a barber left without buying), the choice is off.
    base: Vec<HairPiece>,
    last: Vec<HairPiece>,
    clothes: Option<Vec<u32>>,
    headwear: Vec<u32>,
    /// The title's clothes and headwear when the look was picked.
    picked_over: Option<(Vec<u32>, Vec<u32>)>,
    /// What was chosen, by category; None: shaved off.
    pub chosen: Vec<(u32, Option<(u32, u32)>)>,
}

impl TitleHair {
    pub const fn new() -> Self {
        TitleHair { base: Vec::new(), last: Vec::new(), clothes: None, headwear: Vec::new(), picked_over: None, chosen: Vec::new() }
    }

    /// One outfit of the title: its hair, its clothes without headwear, and whether it has headwear (which may hide or
    /// tuck hair: no choice).
    pub fn see(&mut self, hair: Vec<HairPiece>, mut clothes: Vec<u32>, mut headwear: Vec<u32>) {
        clothes.sort_unstable();
        headwear.sort_unstable();
        let of = |v: &[HairPiece], cat: u32| v.iter().find(|p| p.0 == cat).map(|p| (p.1, p.2));
        if self.clothes.is_none() {
            self.base = hair.clone();
        } else if self.clothes.as_ref() == Some(&clothes) {
            let mut cats: Vec<u32> = self.last.iter().chain(&hair).map(|p| p.0).collect();
            cats.sort_unstable();
            cats.dedup();
            for cat in cats {
                let (old, new) = (of(&self.last, cat), of(&hair, cat));
                let tucked = |p: Option<(u32, u32)>| p.is_some_and(|p| cac_core::styles::is_headwear_hair_var(p.1));
                let same_item = old.map(|p| p.0) == new.map(|p| p.0);
                if old == new || (same_item && (tucked(old) || tucked(new))) || (new.is_none() && !headwear.is_empty()) {
                    continue;
                }
                self.chosen.retain(|c| c.0 != cat);
                if new != of(&self.base, cat) {
                    self.chosen.push((cat, new));
                }
            }
        }
        self.last = hair;
        self.picked_over.get_or_insert_with(|| (clothes.clone(), headwear.clone()));
        self.clothes = Some(clothes);
        self.headwear = headwear;
    }

    /// A look was picked in the menu: what the title has on the lead now is no change to it.
    pub fn picked(&mut self) {
        self.picked_over = self.clothes.clone().map(|c| (c, self.headwear.clone()));
    }

    /// What the outfit seen last changes on the look picked.
    pub fn change(&self) -> TitleChange {
        let (Some((clothes, headwear)), Some(now)) = (&self.picked_over, &self.clothes) else { return TitleChange::Nothing };
        if clothes != now {
            TitleChange::Outfit
        } else if *headwear != self.headwear {
            TitleChange::Headwear
        } else if !self.chosen.is_empty() {
            TitleChange::Hair
        } else {
            TitleChange::Nothing
        }
    }

    /// Another character, or hair picked in the menu: what was chosen before no longer counts.
    pub fn forget(&mut self) {
        self.chosen.clear();
        self.base = self.last.clone();
    }
}

/// What an outfit of the title's changes on the look picked for a character.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TitleChange {
    /// The look picked stays as it is.
    Nothing,
    /// The clothes picked stay, with the hair chosen in the title.
    Hair,
    /// The clothes picked stay, with the title's hats and masks.
    Headwear,
    /// The title's clothes go on.
    Outfit,
}

/// The clothes a character wears after `change`: `worn` are the picked look's, `native` the title's, both without the
/// body, head and hair.
pub fn clothes_after(change: TitleChange, worn: &[(u32, u32)], native: &[(u32, u32)], is_headwear: impl Fn(u32) -> bool) -> Vec<(u32, u32)> {
    match change {
        TitleChange::Outfit => native.to_vec(),
        TitleChange::Headwear => worn.iter().filter(|p| !is_headwear(p.0)).chain(native.iter().filter(|p| is_headwear(p.0))).copied().collect(),
        TitleChange::Nothing | TitleChange::Hair => worn.to_vec(),
    }
}

/// Whether an outfit made on lead `index` (0 Lucia: fr1, 1 Jason: mr1) is made for the body `code` (1 male, 2 female).
pub fn made_for_body(index: usize, code: u8) -> bool {
    matches!((index, code), (0, 2) | (1, 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    const HAIR: u32 = 0x864B_03AE;
    const BEARD: u32 = 0x7C36_89DC;

    #[test]
    fn a_barber_or_mirror_changes_the_hair_of_any_character() {
        let mut t = TitleHair::default();
        t.see(vec![(HAIR, 1, 9)], vec![5, 6], vec![]);
        assert!(t.chosen.is_empty(), "the lead's own hair is no choice");
        t.see(vec![(HAIR, 2, 9)], vec![6, 5], vec![]);
        assert_eq!(t.chosen, [(HAIR, Some((2, 9)))]);
        t.see(vec![(HAIR, 2, 9), (BEARD, 3, 9)], vec![5, 6], vec![]);
        assert_eq!(t.chosen, [(HAIR, Some((2, 9))), (BEARD, Some((3, 9)))]);
        // a colour at the mirror
        t.see(vec![(HAIR, 2, 8), (BEARD, 3, 9)], vec![5, 6], vec![]);
        assert!(t.chosen.contains(&(HAIR, Some((2, 8)))));
        // left without buying: back to before
        t.see(vec![(HAIR, 1, 9)], vec![5, 6], vec![]);
        assert!(t.chosen.is_empty(), "{:?}", t.chosen);
    }

    #[test]
    fn an_outfit_a_hat_or_a_mask_is_no_hair_choice() {
        let mut t = TitleHair::default();
        t.see(vec![(HAIR, 1, 9)], vec![5, 6], vec![]);
        t.see(vec![(HAIR, 2, 9)], vec![7], vec![]);
        t.see(vec![(HAIR, 2, cac_core::styles::HAT_HAIR_VAR)], vec![7], vec![HAT]);
        t.see(vec![], vec![7], vec![HAT]);
        assert!(t.chosen.is_empty(), "{:?}", t.chosen);
    }

    #[test]
    fn shaving_is_kept_until_something_else_is_picked() {
        let mut t = TitleHair::default();
        t.see(vec![(HAIR, 1, 9), (BEARD, 3, 9)], vec![5], vec![]);
        t.see(vec![(HAIR, 1, 9)], vec![5], vec![]);
        assert_eq!(t.chosen, [(BEARD, None)]);
        t.forget();
        t.see(vec![(HAIR, 1, 9)], vec![5], vec![]);
        assert!(t.chosen.is_empty());
    }

    const HAT: u32 = 90;

    #[test]
    fn a_mission_outfit_goes_on_any_character_and_the_picked_look_comes_back_after_it() {
        let mut t = TitleHair::default();
        assert_eq!(t.change(), TitleChange::Nothing);
        t.see(vec![(HAIR, 1, 9)], vec![5, 6], vec![]);
        t.picked();
        // the title puts the same clothes on again
        t.see(vec![(HAIR, 1, 9)], vec![6, 5], vec![]);
        assert_eq!(t.change(), TitleChange::Nothing);
        t.see(vec![(HAIR, 1, 9)], vec![7, 8], vec![HAT]);
        assert_eq!(t.change(), TitleChange::Outfit);
        t.see(vec![(HAIR, 1, 9)], vec![7, 8], vec![HAT]);
        assert_eq!(t.change(), TitleChange::Outfit, "put on again during the mission");
        t.see(vec![(HAIR, 1, 9)], vec![5, 6], vec![]);
        assert_eq!(t.change(), TitleChange::Nothing);
    }

    #[test]
    fn a_look_picked_during_a_mission_stays_over_its_outfit() {
        let mut t = TitleHair::default();
        t.see(vec![], vec![5], vec![]);
        t.see(vec![], vec![7], vec![]);
        t.picked();
        t.see(vec![], vec![7], vec![]);
        assert_eq!(t.change(), TitleChange::Nothing);
    }

    #[test]
    fn the_saves_own_outfit_at_a_load_is_no_change() {
        let mut t = TitleHair::default();
        t.picked();
        t.see(vec![], vec![5], vec![HAT]);
        assert_eq!(t.change(), TitleChange::Nothing);
    }

    #[test]
    fn a_hat_or_a_haircut_changes_only_that() {
        let hat = |i| i == HAT || i == 91;
        let mut t = TitleHair::default();
        t.see(vec![(HAIR, 1, 9)], vec![5, 6], vec![]);
        t.see(vec![(HAIR, 2, 9)], vec![5, 6], vec![]);
        assert_eq!(t.change(), TitleChange::Hair);
        t.see(vec![(HAIR, 2, 9)], vec![5, 6], vec![HAT]);
        assert_eq!(t.change(), TitleChange::Headwear);
        let (worn, native) = ([(20, 0), (91, 0)], [(5, 0), (6, 0), (HAT, 3)]);
        assert_eq!(clothes_after(TitleChange::Headwear, &worn, &native, hat), [(20, 0), (HAT, 3)]);
        assert_eq!(clothes_after(TitleChange::Hair, &worn, &native, hat), worn);
        assert_eq!(clothes_after(TitleChange::Outfit, &worn, &native, hat), native);
    }

    #[test]
    fn an_outfit_goes_only_on_a_body_it_is_made_for() {
        assert!(made_for_body(0, 2) && made_for_body(1, 1));
        assert!(!made_for_body(0, 1) && !made_for_body(1, 2) && !made_for_body(0, 0) && !made_for_body(1, 0));
    }
}
