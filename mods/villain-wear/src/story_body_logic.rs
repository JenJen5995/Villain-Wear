//! Story-body repair, the pure part: when the title equips a hollow story body (no eyes, head, torso or legs, only the
//! character's own remnants), which absent anatomy pieces to add on that exact actor. Nothing else changes: every worn
//! garment, variant and order is kept, and no stored wardrobe, selection or visibility flag is read or written here.
//!
//! Port of Modmee 0.41.1 `story_body.inc` (`hollow`, `fill` without a selected look, `inspect`, `own`, the 1.0.2.1 stock
//! tables) and `bed_body.inc` (restore only the absent anatomy), GPL-3.0-or-later. The caller reads the actor's worn
//! pairs, calls `missing_anatomy`, and dresses `worn + missing` through whatever path it already owns.
//!
//! Limit against Modmee: its `place()` also reads the live metaped slot of an unknown item; this module knows only the
//! story tables and the baked people lists, so an unknown foreign eyes piece is not seen (the head, torso and legs
//! checks, the other lead's pieces and two own remnants still gate the repair).

use cac_core::minor_facts::CHILD_ITEMS;
use cac_core::people_facts::{BODY_LOWER, BODY_UPPER, HEADS};

/// `joaat("player_lucia")`, `joaat("player_jason")` (as `player_wear_logic::CHAR_*`).
pub const CHAR_LUCIA: u32 = 0xD058_819F;
pub const CHAR_JASON: u32 = 0x072B_3FF4;
/// The base variant of an anatomy piece.
pub const BASE: u32 = 0x44e2_1c90;
/// Jason's eyes also come in these two variants.
const JASON_EYE_VARIANTS: [u32; 2] = [0x6fa3_4840, 0xb8cc_c339];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    Face,
    Head,
    Upper,
    Lower,
    Hair,
    Colour,
    Other,
}

#[derive(Clone, Copy)]
struct Part {
    item: u32,
    place: Place,
    variant: u32,
}

/// Lucia's 1.0.2.1 fresh outfit, Modmee `story_body.inc` `lucia[]`.
const LUCIA: [Part; 25] = [
    Part { item: 0xadb206b7, place: Place::Other, variant: BASE },
    Part { item: 0x9b098d4e, place: Place::Face, variant: BASE },
    Part { item: 0x144e6ee3, place: Place::Head, variant: BASE },
    Part { item: 0x9a20772d, place: Place::Other, variant: BASE },
    Part { item: 0x343c3d48, place: Place::Other, variant: BASE },
    Part { item: 0x07d27af3, place: Place::Lower, variant: BASE },
    Part { item: 0x492eee75, place: Place::Upper, variant: BASE },
    Part { item: 0x2e50b2e8, place: Place::Other, variant: BASE },
    Part { item: 0x20b0fcc8, place: Place::Other, variant: BASE },
    Part { item: 0x117d2b10, place: Place::Other, variant: BASE },
    Part { item: 0x09ee558b, place: Place::Other, variant: BASE },
    Part { item: 0x3556a951, place: Place::Other, variant: BASE },
    Part { item: 0xc59b1098, place: Place::Other, variant: BASE },
    Part { item: 0x5305781b, place: Place::Other, variant: BASE },
    Part { item: 0x9d40f390, place: Place::Other, variant: BASE },
    Part { item: 0x776b20b8, place: Place::Other, variant: BASE },
    Part { item: 0x72c83830, place: Place::Other, variant: BASE },
    Part { item: 0x9df06b83, place: Place::Other, variant: BASE },
    Part { item: 0xc4a50ff5, place: Place::Other, variant: BASE },
    Part { item: 0x1058a252, place: Place::Other, variant: BASE },
    Part { item: 0x5ba5864b, place: Place::Other, variant: BASE },
    Part { item: 0x49400ca6, place: Place::Other, variant: BASE },
    Part { item: 0x446b58a5, place: Place::Other, variant: BASE },
    Part { item: 0x02b84ee7, place: Place::Hair, variant: BASE },
    Part { item: 0xafa8b4c2, place: Place::Colour, variant: BASE },
];

/// Jason's 1.0.2.1 fresh outfit, Modmee `story_body.inc` `jason[]`.
const JASON: [Part; 32] = [
    Part { item: 0x6324c736, place: Place::Hair, variant: BASE },
    Part { item: 0x025f155a, place: Place::Other, variant: BASE },
    Part { item: 0x5d08bce5, place: Place::Other, variant: BASE },
    Part { item: 0xc8c73da0, place: Place::Other, variant: BASE },
    Part { item: 0xbf43d9dd, place: Place::Other, variant: BASE },
    Part { item: 0x90355d25, place: Place::Face, variant: BASE },
    Part { item: 0x9bb292b4, place: Place::Other, variant: BASE },
    Part { item: 0x1ffa54dc, place: Place::Head, variant: BASE },
    Part { item: 0xb9bab173, place: Place::Upper, variant: BASE },
    Part { item: 0x25789079, place: Place::Lower, variant: BASE },
    Part { item: 0xb543c553, place: Place::Other, variant: BASE },
    Part { item: 0x32fe9e34, place: Place::Other, variant: BASE },
    Part { item: 0xb2024167, place: Place::Other, variant: BASE },
    Part { item: 0x8595c4c1, place: Place::Other, variant: BASE },
    Part { item: 0xbdbfef4d, place: Place::Other, variant: BASE },
    Part { item: 0xbb795106, place: Place::Other, variant: BASE },
    Part { item: 0x38c92bd2, place: Place::Other, variant: BASE },
    Part { item: 0xaf03009b, place: Place::Other, variant: BASE },
    Part { item: 0xaf85056d, place: Place::Other, variant: BASE },
    Part { item: 0x9b355f82, place: Place::Other, variant: BASE },
    Part { item: 0x0a10293e, place: Place::Other, variant: BASE },
    Part { item: 0x97cea2b6, place: Place::Other, variant: BASE },
    Part { item: 0x55a08b23, place: Place::Other, variant: BASE },
    Part { item: 0x879757f2, place: Place::Other, variant: BASE },
    Part { item: 0x1aa4451f, place: Place::Other, variant: BASE },
    Part { item: 0x404369b4, place: Place::Other, variant: BASE },
    Part { item: 0x4763f298, place: Place::Other, variant: BASE },
    Part { item: 0x7d49e472, place: Place::Other, variant: 0x339ebdba },
    Part { item: 0x76978833, place: Place::Other, variant: BASE },
    Part { item: 0x8580b9d6, place: Place::Other, variant: BASE },
    Part { item: 0xca00e972, place: Place::Colour, variant: BASE },
    Part { item: 0xb0d52151, place: Place::Other, variant: BASE },
];

fn table(who: u32) -> Option<&'static [Part]> {
    match who {
        CHAR_LUCIA => Some(&LUCIA),
        CHAR_JASON => Some(&JASON),
        _ => None,
    }
}

fn is_child(item: u32) -> bool {
    CHILD_ITEMS.binary_search(&item).is_ok()
}

fn baked_body(item: u32) -> bool {
    HEADS.binary_search(&item).is_ok() || BODY_UPPER.binary_search(&item).is_ok() || BODY_LOWER.binary_search(&item).is_ok()
}

/// A piece that is the body itself, whatever any learnt table says: the story tables' eyes, head, torso and legs, and
/// the baked head and body lists (Modmee `story_body::essential(place(h))` in `creator.inc` pg_cls).
pub fn is_anatomy(item: u32) -> bool {
    baked_body(item) || matches!(place(item), Place::Face | Place::Head | Place::Upper | Place::Lower)
}

/// The place of an item: the story tables first (the story heads are not in the baked head list), then the baked lists.
fn place(item: u32) -> Place {
    for p in LUCIA.iter().chain(JASON.iter()) {
        if p.item == item {
            return p.place;
        }
    }
    if item == 0xc3705dc9 {
        return Place::Hair; // the fresh editor Lucia also uses this cut
    }
    if HEADS.binary_search(&item).is_ok() {
        Place::Head
    } else if BODY_UPPER.binary_search(&item).is_ok() {
        Place::Upper
    } else if BODY_LOWER.binary_search(&item).is_ok() {
        Place::Lower
    } else {
        Place::Other
    }
}

#[derive(Default)]
struct Seen {
    f: Option<(u32, u32)>,
    h: Option<(u32, u32)>,
    u: Option<(u32, u32)>,
    l: Option<(u32, u32)>,
    has_lucia: bool,
    has_jason: bool,
}

impl Seen {
    /// The other lead's anatomy or identity pieces are on the row: a switch read, not this actor's own look.
    fn mixed(&self, who: u32) -> bool {
        (who == CHAR_LUCIA && self.has_jason) || (who == CHAR_JASON && self.has_lucia)
    }
}

fn identity_piece(parts: &[Part], item: u32) -> bool {
    parts.iter().any(|p| p.item == item && p.place != Place::Hair && p.place != Place::Colour)
}

fn inspect(items: &[(u32, u32)]) -> Seen {
    let mut s = Seen::default();
    for &(item, var) in items {
        s.has_lucia |= identity_piece(&LUCIA, item);
        s.has_jason |= identity_piece(&JASON, item);
        match place(item) {
            Place::Face => s.f = Some((item, var)),
            Place::Head => s.h = Some((item, var)),
            Place::Upper => s.u = Some((item, var)),
            Place::Lower => s.l = Some((item, var)),
            _ => {}
        }
    }
    s
}

/// The character's own pieces that are neither anatomy nor salon choices (teeth, join, brows, shape and so on).
fn own_marks(parts: &[Part], items: &[(u32, u32)]) -> usize {
    parts
        .iter()
        .filter(|p| !matches!(p.place, Place::Face | Place::Head | Place::Upper | Place::Lower | Place::Hair | Place::Colour))
        .filter(|p| items.iter().any(|i| i.0 == p.item))
        .count()
}

/// A story outfit the game left without its anatomy: no head, torso or legs, and no eyes (or the character's own),
/// with at least two of the character's own non-anatomy pieces and nothing of the other lead. Refused: a list under 8
/// or over 255 pieces (streaming, or not a story row), an empty or child item, any piece the baked people lists know
/// as a head, torso or legs, a foreign eyes piece. Port of Modmee `story_body::hollow` (without the selected look).
pub fn hollow(who: u32, items: &[(u32, u32)]) -> bool {
    let Some(parts) = table(who) else { return false };
    if items.len() < 8 || items.len() > 255 {
        return false;
    }
    if items.iter().any(|&(i, _)| i == 0 || is_child(i) || baked_body(i)) {
        return false;
    }
    let s = inspect(items);
    if s.mixed(who) || s.h.is_some() || s.u.is_some() || s.l.is_some() {
        return false;
    }
    if let Some((f, v)) = s.f {
        let own = if who == CHAR_LUCIA {
            (f, v) == (0x9b09_8d4e, BASE)
        } else {
            f == 0x9035_5d25 && (v == BASE || JASON_EYE_VARIANTS.contains(&v))
        };
        if !own {
            return false;
        }
    }
    own_marks(parts, items) >= 2
}

/// The pieces to add to a hollow row: the stock pieces of the places it lacks (eyes, head, torso, legs), in stock-table
/// order. Empty when the row is not hollow or the result would not be this character's whole body. Port of Modmee
/// `story_body::fill` without a selected look and `bed_body.inc` (only absent anatomy, on that exact actor).
pub fn missing_anatomy(who: u32, items: &[(u32, u32)]) -> Vec<(u32, u32)> {
    let Some(parts) = table(who) else { return Vec::new() };
    if !hollow(who, items) {
        return Vec::new();
    }
    let s = inspect(items);
    let mut out = Vec::new();
    for p in parts {
        let have = match p.place {
            Place::Face => s.f.is_some(),
            Place::Head => s.h.is_some(),
            Place::Upper => s.u.is_some(),
            Place::Lower => s.l.is_some(),
            _ => continue,
        };
        if !have {
            out.push((p.item, p.variant));
        }
    }
    let mut all = items.to_vec();
    all.extend_from_slice(&out);
    let t = inspect(&all);
    let whole = t.f.is_some() && t.h.is_some() && t.u.is_some() && t.l.is_some() && !t.mixed(who);
    if out.is_empty() || !whole || all.len() > 255 {
        return Vec::new();
    }
    out
}

/// Lucia's own body in the save can hold another person's: after playing as other characters the game kept their torso,
/// legs and skin there, with no head, and dresses her on it at every load (seen 2026-12-25; `hollow` refuses it, as a
/// torso and legs are on). `base`: that body as the game last used it. Whether it is such a body.
pub fn borrowed_base(base: &[(u32, u32)]) -> bool {
    let s = inspect(base);
    let foreign = |i: u32| baked_body(i) && !LUCIA.iter().any(|p| p.item == i);
    (8..=64).contains(&base.len())
        && base.iter().any(|p| foreign(p.0))
        && !s.has_jason
        && !LUCIA.iter().any(|p| matches!(p.place, Place::Head | Place::Upper | Place::Lower) && base.iter().any(|b| b.0 == p.item))
        && own_marks(&LUCIA, base) >= 2
}

/// `row` (what Lucia wears) with the borrowed body taken off and her own put on; every other piece is kept. None when
/// it is not that body: her head, torso or legs are on, or a body piece that is not from `base` (picked on purpose).
pub fn give_back(row: &[(u32, u32)], base: &[(u32, u32)]) -> Option<Vec<(u32, u32)>> {
    if !borrowed_base(base) || row.len() > 200 || row.iter().any(|&(i, _)| i == 0) {
        return None;
    }
    let from_base = |i: u32| base.iter().any(|b| b.0 == i);
    let hers = |i: u32| identity_piece(&LUCIA, i);
    let s = inspect(row);
    if s.has_jason || !row.iter().any(|&(i, _)| baked_body(i) && !hers(i)) {
        return None;
    }
    let own_body = |i: u32| LUCIA.iter().any(|p| p.item == i && matches!(p.place, Place::Head | Place::Upper | Place::Lower));
    if row.iter().any(|&(i, _)| own_body(i) || (baked_body(i) && !from_base(i))) {
        return None;
    }
    // the game puts the base on whole: a row with only a few of its pieces is another look
    if base.iter().filter(|b| row.iter().any(|r| r.0 == b.0)).count() * 3 < base.len() * 2 {
        return None;
    }
    let mut out: Vec<(u32, u32)> = row.iter().copied().filter(|&(i, _)| hers(i) || !from_base(i)).collect();
    for p in LUCIA.iter().filter(|p| !matches!(p.place, Place::Hair | Place::Colour)) {
        let have = out.iter().any(|o| o.0 == p.item) || (p.place == Place::Face && s.f.is_some_and(|f| out.contains(&f)));
        if !have {
            out.push((p.item, p.variant));
        }
    }
    Some(out)
}

/// Which story character a hollow row is: the one whose own pieces it holds (`hollow` needs two of them and nothing of
/// the other lead), so a row never reads as both.
pub fn who_of(items: &[(u32, u32)]) -> Option<u32> {
    [CHAR_LUCIA, CHAR_JASON].into_iter().find(|w| hollow(*w, items))
}

/// `story_body_repair = on|off` in the render config; on when the line is missing or not understood.
pub fn repair_enabled(cfg: &str) -> bool {
    let mut on = true;
    for line in cfg.lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        let Some((k, v)) = line.split_once('=') else { continue };
        if k.trim().eq_ignore_ascii_case("story_body_repair") {
            on = !v.trim().eq_ignore_ascii_case("off");
        }
    }
    on
}

/// A hash of the row (order-blind): one hollow episode is one actor with one row hash.
pub fn row_hash(items: &[(u32, u32)]) -> u64 {
    let mut v = items.to_vec();
    v.sort_unstable();
    v.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &(i, w)| (h ^ (u64::from(i) << 32 | u64::from(w))).wrapping_mul(0x0000_0100_0000_01b3))
}

/// Applies of one hollow episode at most (the first and two retries), as Modmee re-reads what is shown, discards and
/// retries (`dressgate.inc` 2576-2600) but never without end.
pub const MAX_TRIES: u8 = 3;
/// Wait before the retry after apply number `n` (1-based), ms: backs off.
pub fn backoff_ms(n: u8) -> u64 {
    1_500u64 << n.saturating_sub(1).min(4)
}

/// What the repair of one actor slot remembers: the row hash tried, how many applies it had, when the next retry is
/// due. A row that is no longer hollow (the game dressed the body, or the repair took) ends the episode.
#[derive(Default)]
pub struct Episode {
    hash: Option<u64>,
    tries: u8,
    retry_at: u64,
}

impl Episode {
    /// `hollow_row`: the actor's row when it is hollow, else None. True: repair it now (counts as one apply).
    pub fn should_repair(&mut self, hollow_row: Option<&[(u32, u32)]>, now: u64) -> bool {
        let Some(row) = hollow_row else {
            *self = Episode::default();
            return false;
        };
        let h = row_hash(row);
        if self.hash != Some(h) {
            *self = Episode { hash: Some(h), ..Episode::default() };
        }
        if self.tries >= MAX_TRIES || now < self.retry_at {
            return false;
        }
        self.tries += 1;
        self.retry_at = now + backoff_ms(self.tries);
        true
    }

    /// The row read back after an apply: still hollow keeps the episode (and its count) on that row, whole ends it.
    pub fn read_back(&mut self, hollow_row: Option<&[(u32, u32)]>) {
        match hollow_row {
            None => *self = Episode::default(),
            Some(r) => self.hash = Some(row_hash(r)),
        }
    }
}

/// One log line for the repair of `who` (`added` from `missing_anatomy`): what was found and added.
pub fn log_line(who: u32, worn: usize, added: &[(u32, u32)]) -> String {
    let name = if who == CHAR_LUCIA { "Lucia" } else { "Jason" };
    let ids: Vec<String> = added.iter().map(|(i, v)| format!("{i:08x}/{v:08x}")).collect();
    format!("story body: hollow {name} ({worn} worn), adding absent anatomy {}", ids.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stock(who: u32, skip: &[Place]) -> Vec<(u32, u32)> {
        table(who).unwrap().iter().filter(|p| !skip.contains(&p.place)).map(|p| (p.item, p.variant)).collect()
    }
    const ANATOMY: [Place; 4] = [Place::Face, Place::Head, Place::Upper, Place::Lower];

    #[test]
    fn hollow_lucia_gets_her_four_pieces_and_nothing_else() {
        let row = stock(CHAR_LUCIA, &ANATOMY);
        assert!(hollow(CHAR_LUCIA, &row));
        let add = missing_anatomy(CHAR_LUCIA, &row);
        assert_eq!(add, vec![(0x9b09_8d4e, BASE), (0x144e_6ee3, BASE), (0x07d2_7af3, BASE), (0x492e_ee75, BASE)]);
    }

    #[test]
    fn hollow_jason_gets_his_four_pieces() {
        let row = stock(CHAR_JASON, &ANATOMY);
        let add = missing_anatomy(CHAR_JASON, &row);
        let ids: Vec<u32> = add.iter().map(|a| a.0).collect();
        assert_eq!(ids, vec![0x9035_5d25, 0x1ffa_54dc, 0xb9ba_b173, 0x2578_9079]);
    }

    #[test]
    fn whole_body_or_partial_body_is_left_alone() {
        assert!(missing_anatomy(CHAR_LUCIA, &stock(CHAR_LUCIA, &[])).is_empty());
        // a bare head keeps its torso and legs: only the head is absent here, still not "hollow" (head piece is a story head)
        let mut row = stock(CHAR_LUCIA, &[Place::Head, Place::Upper, Place::Lower, Place::Face]);
        row.push((0x144e_6ee3, BASE));
        assert!(!hollow(CHAR_LUCIA, &row));
    }

    #[test]
    fn eyes_present_are_kept_and_not_added_twice() {
        let row = stock(CHAR_LUCIA, &[Place::Head, Place::Upper, Place::Lower]);
        let add = missing_anatomy(CHAR_LUCIA, &row);
        assert_eq!(add.len(), 3);
        assert!(add.iter().all(|a| a.0 != 0x9b09_8d4e));
    }

    #[test]
    fn worn_garments_do_not_block_and_are_not_returned() {
        let mut row = stock(CHAR_LUCIA, &ANATOMY);
        row.push((0x1234_5678, 0x1111_1111));
        let add = missing_anatomy(CHAR_LUCIA, &row);
        assert_eq!(add.len(), 4);
        assert!(!add.iter().any(|a| a.0 == 0x1234_5678));
    }

    #[test]
    fn other_lead_foreign_eyes_short_row_and_child_refuse() {
        let mut row = stock(CHAR_LUCIA, &ANATOMY);
        row.push((0x1ffa_54dc, BASE)); // Jason's head on Lucia
        assert!(!hollow(CHAR_LUCIA, &row));
        let mut row = stock(CHAR_LUCIA, &ANATOMY);
        row.push((0x9035_5d25, BASE)); // Jason's eyes
        assert!(!hollow(CHAR_LUCIA, &row));
        let mut row = stock(CHAR_LUCIA, &ANATOMY);
        row.push((0x9b09_8d4e, 0x6fa3_4840)); // her eyes, wrong variant
        assert!(!hollow(CHAR_LUCIA, &row));
        assert!(!hollow(CHAR_LUCIA, &stock(CHAR_LUCIA, &ANATOMY)[..7]));
        let mut row = stock(CHAR_LUCIA, &ANATOMY);
        row.push((CHILD_ITEMS[0], BASE));
        assert!(!hollow(CHAR_LUCIA, &row));
        let mut row = stock(CHAR_LUCIA, &ANATOMY);
        row.push((0, 0));
        assert!(!hollow(CHAR_LUCIA, &row));
    }

    #[test]
    fn a_baked_torso_means_not_hollow_and_a_non_story_actor_is_refused() {
        let mut row = stock(CHAR_JASON, &ANATOMY);
        row.push((BODY_UPPER[0], BASE));
        assert!(!hollow(CHAR_JASON, &row));
        assert!(!hollow(0x1234_5678, &stock(CHAR_JASON, &ANATOMY)));
        assert!(missing_anatomy(0x1234_5678, &stock(CHAR_JASON, &ANATOMY)).is_empty());
    }

    #[test]
    fn jason_eye_variants_and_two_remnants_are_required() {
        let mut row = stock(CHAR_JASON, &ANATOMY);
        row.push((0x9035_5d25, 0x6fa3_4840));
        assert!(hollow(CHAR_JASON, &row));
        let few: Vec<(u32, u32)> = (0..9).map(|i| (0x7000_0000 + i, BASE)).chain([(0x025f_155a, BASE)]).collect();
        assert!(!hollow(CHAR_JASON, &few), "one own remnant is not enough");
    }

    #[test]
    fn story_heads_are_story_places_not_baked() {
        for h in [0x144e_6ee3u32, 0x1ffa_54dc] {
            assert!(!baked_body(h));
            assert_eq!(place(h), Place::Head);
        }
    }

    #[test]
    fn log_line_names_the_character() {
        assert!(log_line(CHAR_JASON, 12, &[(1, 2)]).contains("hollow Jason (12 worn)"));
    }

    #[test]
    fn episode_repairs_until_the_row_changes_or_clears() {
        let row = stock(CHAR_LUCIA, &ANATOMY);
        let mut e = Episode::default();
        assert!(e.should_repair(Some(&row), 0));
        assert!(!e.should_repair(Some(&row), 10), "no retry storm");
        let mut other = row.clone();
        other.reverse();
        assert!(!e.should_repair(Some(&other), 20), "order does not make a new episode");
        other.push((0x1234_5678, 1));
        assert!(e.should_repair(Some(&other), 30), "a changed hollow row is a new episode");
        assert!(!e.should_repair(None, 40));
        assert!(e.should_repair(Some(&row), 50), "after the body was whole, a new hollow is a new episode");
    }

    #[test]
    fn failed_apply_is_retried_with_backoff_three_times_at_most() {
        let row = stock(CHAR_LUCIA, &ANATOMY);
        let mut e = Episode::default();
        assert!(e.should_repair(Some(&row), 0));
        e.read_back(Some(&row));
        assert!(!e.should_repair(Some(&row), backoff_ms(1) - 1), "too early");
        assert!(e.should_repair(Some(&row), backoff_ms(1)), "retry 1");
        let t2 = backoff_ms(1) + backoff_ms(2);
        assert!(backoff_ms(2) > backoff_ms(1));
        assert!(!e.should_repair(Some(&row), t2 - 1));
        assert!(e.should_repair(Some(&row), t2), "retry 2");
        assert!(!e.should_repair(Some(&row), 10_000_000), "no fourth apply");
        e.read_back(None);
        assert!(e.should_repair(Some(&row), 10_000_001), "healed then hollow again is new");
    }

    #[test]
    fn read_back_still_hollow_keeps_the_count_on_the_new_row() {
        let row = stock(CHAR_LUCIA, &ANATOMY);
        let mut part = row.clone();
        part.push((0x1234_5678, 1));
        let mut e = Episode::default();
        assert!(e.should_repair(Some(&row), 0));
        e.read_back(Some(&part));
        assert!(!e.should_repair(Some(&part), 1), "counted, backing off");
        assert!(e.should_repair(Some(&part), backoff_ms(1)));
    }

    /// Her saved body on 2026-12-25 (state 0x10025, 19 pieces) and the clothes over it.
    fn borrowed() -> (Vec<(u32, u32)>, Vec<(u32, u32)>) {
        let base = [
            0xadb206b7u32, 0x9a20772d, 0x6675a3a8, 0x06bed6f8, 0xed030e9a, 0x55bc168d, 0x3845e72b, 0x0246007a, 0xc16b785b, 0x9187134f,
            0x01f83d44, 0x535c3858, 0x4a8df156, 0x1045854b, 0x6e32d0ba, 0x7b8d470f, 0x7a9cf563, 0x72c83830, 0x776b20b8,
        ];
        let clothes = [0x6539db49u32, 0x4f4a1246, 0xc3a087dc, 0x4a5c93b6, 0xf3d6736b, 0xed458aea, 0xc85f8189];
        (base.map(|i| (i, BASE)).to_vec(), clothes.map(|i| (i, 0x1234)).to_vec())
    }

    #[test]
    fn a_borrowed_body_is_swapped_for_her_own_and_the_clothes_stay() {
        let (base, clothes) = borrowed();
        let mut row = base.clone();
        row.extend_from_slice(&clothes);
        assert!(missing_anatomy(CHAR_LUCIA, &row).is_empty(), "the old repair leaves her faceless");
        let out = give_back(&row, &base).expect("repaired");
        for p in LUCIA.iter().filter(|p| !matches!(p.place, Place::Hair | Place::Colour)) {
            assert_eq!(out.iter().filter(|o| o.0 == p.item).count(), 1, "{:08x}", p.item);
        }
        assert!(clothes.iter().all(|c| out.contains(c)));
        assert!(!out.iter().any(|o| base.contains(o) && !identity_piece(&LUCIA, o.0)), "none of the other body is left");
        assert_eq!(out.len(), 23 + clothes.len());
        assert!(give_back(&out, &base).is_none(), "done once");
        // the saved body by itself, as the swap's hook mends it: her 23 pieces, and then never again
        let own = give_back(&base, &base).unwrap();
        assert_eq!(own.len(), 23);
        assert!(own.iter().all(|o| identity_piece(&LUCIA, o.0)));
        assert!(give_back(&own, &own).is_none());
        // with hair and an eye put on by the wardrobe meanwhile
        row.extend_from_slice(&[(0x9b09_8d4e, BASE), (0xafbc_682d, BASE)]);
        let out = give_back(&row, &base).unwrap();
        assert!(out.contains(&(0xafbc_682d, BASE)));
        assert_eq!(out.iter().filter(|o| o.0 == 0x9b09_8d4e).count(), 1);
    }

    #[test]
    fn a_body_that_is_hers_or_picked_is_left_alone() {
        let (base, _) = borrowed();
        let full = stock(CHAR_LUCIA, &[]);
        assert!(!borrowed_base(&full) && give_back(&full, &base).is_none() && give_back(&base, &full).is_none());
        let mut head = base.clone();
        head.push((0x144e_6ee3, BASE));
        assert!(give_back(&head, &base).is_none(), "her head is on");
        let mut other = base.clone();
        other.push((*BODY_UPPER.iter().find(|i| !base.iter().any(|b| b.0 == **i)).unwrap(), BASE));
        assert!(give_back(&other, &base).is_none(), "a torso the save does not hold was picked");
        assert!(give_back(&base[..5], &base).is_none(), "another look");
        let mut jason = base.clone();
        jason.push((0x1ffa_54dc, BASE));
        assert!(give_back(&jason, &base).is_none() && !borrowed_base(&jason));
        assert!(give_back(&[], &base).is_none() && give_back(&base, &[]).is_none() && !borrowed_base(&[]));
        assert!(!borrowed_base(&stock(CHAR_JASON, &[])));
    }

    #[test]
    fn who_of_and_switch() {
        assert_eq!(who_of(&stock(CHAR_JASON, &ANATOMY)), Some(CHAR_JASON));
        assert_eq!(who_of(&stock(CHAR_LUCIA, &ANATOMY)), Some(CHAR_LUCIA));
        assert_eq!(who_of(&stock(CHAR_LUCIA, &[])), None);
        assert!(repair_enabled(""));
        assert!(repair_enabled("story_body_repair = maybe"));
        assert!(!repair_enabled("Story_Body_Repair = off # x"));
        assert!(repair_enabled("story_body_repair = off\nstory_body_repair = on"));
    }
}
