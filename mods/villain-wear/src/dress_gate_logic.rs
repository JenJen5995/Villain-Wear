//! Dress gate, pure part (no game access; host-tested). When the title itself dresses the played character (a shop's
//! preview or purchase, the wardrobe, a bed, a cutscene, a mission), the look Villain Wear put on survives: the outfit
//! the title asks for is read, and the outfit the character wears with it is worked out here, so the title gets that
//! one in place of its own and nothing has to be put right afterwards.
//!
//! Port of the rules of Modmee 0.41.1 `dressgate.inc` (KLVS and Z-ROX, GPL-3.0-or-later; Villain Wear is
//! GPL-3.0-or-later, see NOTICE.md): the person (body, head, skin, hair) stays the set's; a clothing kind of the set
//! gives way where the title's outfit shows something new in it (not the set's piece, not what the title showed there
//! when the kind was last picked: `base`; Modmee `WearSet::base`, `gt_steps_aside`); where the title shows its usual
//! pieces again the set is back; a purchase stays because the title keeps showing it. A kind that holds several pieces
//! at once (jewellery) is merged: the title's new ones go on beside the set's. The look rules themselves (which items
//! are the person, which are hair) are the ones the look machines use (`appearance_logic::is_person` / `is_hair`);
//! the caller classifies, this module only decides.
//!
//! Anything not sure answers `Verdict::Leave`: the title's own outfit is used and the polling repair stays in charge.

/// How a piece takes part in the decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// Body, head, skin, hair, make-up: always the set's.
    Person,
    /// Anything else: gives way under the rules above.
    Clothing,
}

/// One piece of an outfit: the item, its variant, the kind (the item's category) and its role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    pub item: u32,
    pub pack: u32,
    pub kind: u32,
    pub role: Role,
}

/// What the gate knows about the played character's set.
#[derive(Clone, Debug, Default)]
pub struct SetState {
    /// The set Villain Wear put on.
    mine: Vec<Piece>,
    /// What the title showed in each kind when the set was put on (`base`). A piece outside it and outside the set is
    /// the title's own choice, and stays one for as long as the title shows it (a purchase stays).
    base: Vec<Piece>,
}

/// The answer for one dress of the played character.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// The title's outfit goes on as it is.
    Leave,
    /// This (item, variant) list goes on in its place.
    Replace(Vec<(u32, u32)>),
}

fn has(list: &[Piece], kind: u32, item: u32) -> bool {
    list.iter().any(|p| p.kind == kind && p.item == item)
}

fn kinds_of(list: &[Piece], kind: u32) -> usize {
    list.iter().filter(|p| p.kind == kind && p.role == Role::Clothing).count()
}

impl SetState {
    pub fn is_empty(&self) -> bool {
        self.mine.is_empty()
    }

    /// The set Villain Wear put on, with the pieces the title had worn before (`before`: the title's own pieces, the
    /// base of each kind). A new set forgets the last one's notes.
    pub fn set(&mut self, mine: Vec<Piece>, before: Vec<Piece>) {
        self.mine = mine;
        self.base = before;
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// Whether the title's `game` piece in kind `k` is new there: not the set's, not the base's.
    fn is_new(&self, g: &Piece) -> bool {
        !has(&self.base, g.kind, g.item) && !has(&self.mine, g.kind, g.item)
    }

    /// Modmee `gt_steps_aside`: the set's kind `k` gives way when the title shows a new piece of a kind the set has
    /// one piece of. `choice` says whether the piece is one the title chose (a shop's, the wardrobe's, a cutscene's),
    /// not a piece of the person or of the look. A kind without a baseline keeps the set. A kind holding several
    /// pieces of the set is merged instead, not given way.
    pub fn steps_aside(&self, k: u32, game: &[Piece], choice: &dyn Fn(&Piece) -> bool) -> bool {
        if kinds_of(&self.mine, k) > 1 {
            return false;
        }
        if !self.base.iter().any(|p| p.kind == k) {
            return false;
        }
        game.iter().any(|g| g.kind == k && g.role == Role::Clothing && self.is_new(g) && choice(g))
    }

    /// Works out the outfit for the title's `game` outfit.
    pub fn gate(&self, game: &[Piece], choice: &dyn Fn(&Piece) -> bool) -> Verdict {
        if self.mine.is_empty() || game.is_empty() {
            return Verdict::Leave;
        }
        let mut out: Vec<Piece> = Vec::new();
        // the person: the set's pieces; the title's person pieces only in kinds the set has none of
        out.extend(self.mine.iter().filter(|p| p.role == Role::Person));
        for g in game.iter().filter(|g| g.role == Role::Person) {
            if !out.iter().any(|p| p.kind == g.kind) {
                out.push(*g);
            }
        }
        let mut kinds: Vec<u32> = self.mine.iter().chain(game.iter()).filter(|p| p.role == Role::Clothing).map(|p| p.kind).collect();
        kinds.sort_unstable();
        kinds.dedup();
        for k in kinds {
            let mine: Vec<Piece> = self.mine.iter().copied().filter(|p| p.kind == k && p.role == Role::Clothing).collect();
            let theirs: Vec<Piece> = game.iter().copied().filter(|p| p.kind == k && p.role == Role::Clothing).collect();
            if mine.is_empty() {
                out.extend(theirs);
            } else if mine.len() > 1 {
                // several at once: the title's new ones go on beside the set's
                out.extend(mine.iter().copied());
                out.extend(theirs.iter().copied().filter(|g| self.is_new(g) && choice(g) && !has(&mine, k, g.item)));
            } else if self.steps_aside(k, game, choice) {
                out.extend(theirs);
            } else {
                out.extend(mine);
            }
        }
        let plain = |v: &[Piece]| -> Vec<(u32, u32)> {
            let mut r: Vec<(u32, u32)> = v.iter().map(|p| (p.item, p.pack)).collect();
            r.sort_unstable();
            r.dedup();
            r
        };
        let (a, b) = (plain(&out), plain(game));
        if a == b {
            Verdict::Leave
        } else {
            Verdict::Replace(a)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BODY: u32 = 1;
    const HAIR: u32 = 2;
    const TOP: u32 = 10;
    const BOTTOM: u32 = 11;
    const RING: u32 = 20;

    fn per(item: u32, kind: u32) -> Piece {
        Piece { item, pack: 0, kind, role: Role::Person }
    }
    fn clo(item: u32, kind: u32) -> Piece {
        Piece { item, pack: 0, kind, role: Role::Clothing }
    }
    fn all_choice(_: &Piece) -> bool {
        true
    }
    fn state() -> SetState {
        let mut s = SetState::default();
        // the set: own body and hair, a red top (100), jeans (200), one ring (300); the title had worn top 1, jeans 2
        s.set(vec![per(500, BODY), per(501, HAIR), clo(100, TOP), clo(200, BOTTOM), clo(300, RING)], vec![clo(1, TOP), clo(2, BOTTOM)]);
        s
    }
    fn items(v: &Verdict) -> Vec<u32> {
        match v {
            Verdict::Replace(r) => r.iter().map(|p| p.0).collect(),
            Verdict::Leave => vec![],
        }
    }

    #[test]
    fn no_set_leaves_the_title_alone() {
        let s = SetState::default();
        assert_eq!(s.gate(&[per(9, BODY), clo(1, TOP)], &all_choice), Verdict::Leave);
    }

    #[test]
    fn stock_dress_keeps_the_set_and_the_head() {
        let s = state();
        // the title redresses with its own body, own hair and usual top and jeans
        let v = s.gate(&[per(9, BODY), per(8, HAIR), clo(1, TOP), clo(2, BOTTOM)], &all_choice);
        let mut got = items(&v);
        got.sort_unstable();
        assert_eq!(got, vec![100, 200, 300, 500, 501]);
    }

    #[test]
    fn shop_preview_gives_way_then_set_returns() {
        let s = state();
        let shop = [per(9, BODY), clo(77, TOP), clo(2, BOTTOM)];
        let v = s.gate(&shop, &all_choice);
        let mut got = items(&v);
        got.sort_unstable();
        // the shop's top wins, the set's jeans and ring stay, person stays
        assert_eq!(got, vec![77, 200, 300, 500, 501]);
        // left without buying: the usual top again, the set's top is back
        let v = s.gate(&[per(9, BODY), clo(1, TOP), clo(2, BOTTOM)], &all_choice);
        let mut got = items(&v);
        got.sort_unstable();
        assert_eq!(got, vec![100, 200, 300, 500, 501]);
    }

    #[test]
    fn purchase_stays_while_the_title_keeps_showing_it() {
        let s = state();
        for _ in 0..3 {
            let v = s.gate(&[per(9, BODY), clo(77, TOP), clo(2, BOTTOM)], &all_choice);
            assert!(items(&v).contains(&77) && !items(&v).contains(&100));
        }
    }

    #[test]
    fn a_kind_without_baseline_keeps_the_set() {
        let mut s = SetState::default();
        s.set(vec![per(500, BODY), clo(100, TOP)], vec![]);
        let v = s.gate(&[per(9, BODY), clo(77, TOP)], &all_choice);
        assert_eq!(items(&v), vec![100, 500]);
    }

    #[test]
    fn several_at_once_merge() {
        let mut s = SetState::default();
        s.set(vec![per(500, BODY), clo(300, RING), clo(301, RING)], vec![clo(3, RING)]);
        let v = s.gate(&[per(9, BODY), clo(333, RING)], &all_choice);
        let mut got = items(&v);
        got.sort_unstable();
        assert_eq!(got, vec![300, 301, 333, 500]);
    }

    #[test]
    fn a_piece_that_is_not_a_choice_does_not_give_way() {
        let s = state();
        let v = s.gate(&[per(9, BODY), clo(77, TOP), clo(2, BOTTOM)], &|g: &Piece| g.item != 77);
        assert!(items(&v).contains(&100) && !items(&v).contains(&77));
    }

    #[test]
    fn kinds_the_set_lacks_take_the_titles_pieces() {
        let mut s = SetState::default();
        s.set(vec![per(500, BODY), clo(100, TOP)], vec![clo(1, TOP)]);
        let v = s.gate(&[per(9, BODY), clo(1, TOP), clo(2, BOTTOM)], &all_choice);
        let mut got = items(&v);
        got.sort_unstable();
        assert_eq!(got, vec![2, 100, 500]);
    }

    #[test]
    fn identical_outfit_leaves() {
        let mut s = SetState::default();
        s.set(vec![per(500, BODY), clo(100, TOP)], vec![clo(1, TOP)]);
        assert_eq!(s.gate(&[per(500, BODY), clo(100, TOP)], &all_choice), Verdict::Leave);
    }
}
