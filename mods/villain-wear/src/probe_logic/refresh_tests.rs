//! How many pieces each dress path puts on (owner 12-20: the bra and underwear flashed on every colour child, eye
//! child, colourway and fur copy, each re-dressing the whole outfit): a Refresh puts on only the pieces whose dressed
//! pair changed, nothing when none did; a change dressed piece by piece loads only its own pieces; a whole outfit's
//! settle re-apply re-equips only its new black-prone pieces, each alone.
use super::*;
use std::cell::RefCell;
use std::rc::Rc;

const HEAD: u32 = 0x1001;
const TOP: u32 = 0x1002;
const SHOES: u32 = 0x1003;
const HAT: u32 = 0x2004;
/// Strappy Maxi Dress Coral (findings/DK: strong black), here a pair of pants.
const CORAL: u32 = 0xe39c_feba;

#[derive(Default)]
struct Calls {
    posts: Vec<Vec<u32>>,
    equips: Vec<u32>,
    unequips: Vec<u32>,
    loads: Vec<Vec<u32>>,
    wearing: Vec<u32>,
    /// A colour child dressed in place of its parent (what `twin_pairs` makes of the look).
    kids: Vec<(u32, u32)>,
    /// Every equip (true) and unequip (false), in order.
    order: Vec<(bool, u32)>,
    /// Pieces the title takes but does not draw (never on the worn list).
    undrawn: Vec<u32>,
    /// (piece, other): putting the piece on pushes the other, of another slot, off.
    displace: Vec<(u32, u32)>,
}

impl Calls {
    fn kid(&self, i: u32) -> u32 {
        self.kids.iter().find(|k| k.0 == i).map_or(i, |k| k.1)
    }
}

/// Every piece's slot is its low nibble (a child keeps its parent's).
fn slot(i: u32) -> Option<u32> {
    Some(i & 0xF)
}

struct Link(Rc<RefCell<Calls>>);

impl DressLink for Link {
    fn ready(&mut self, _: usize) -> Result<(), String> {
        Ok(())
    }
    fn post(&mut self, _: u32, _: usize, look: &[u32]) {
        let mut c = self.0.borrow_mut();
        c.posts.push(look.to_vec());
        c.wearing = look.iter().map(|&i| c.kid(i)).collect();
    }
    fn poll(&mut self, _: u32) -> DressAnswer {
        DressAnswer::Applied { asked: 3, refused: 0 }
    }
    fn category(&mut self, _: u8, item: u32) -> Option<u32> {
        slot(item)
    }
    fn dress_pairs(&mut self, look: &[u32], _: &[(u32, u32)]) -> Option<Vec<(u32, u32)>> {
        let c = self.0.borrow();
        Some(look.iter().map(|&i| (c.kid(i), DEFAULT_PACK)).collect())
    }
    fn load_pieces(&mut self, _: usize, pairs: &[(u32, u32)]) -> u32 {
        let mut c = self.0.borrow_mut();
        c.loads.push(pairs.iter().map(|p| p.0).collect());
        c.loads.len() as u32
    }
    fn pieces_loaded(&mut self, _: u32) -> Option<bool> {
        Some(true)
    }
}

struct G(Rc<RefCell<Calls>>);

impl Game for G {
    fn body(&mut self) -> Result<cac_core::Gender, GameError> {
        Err(GameError::Fault("unused"))
    }
    fn worn(&mut self) -> Result<Vec<Piece>, GameError> {
        Ok(Vec::new())
    }
    fn request(&mut self, _: Piece) -> Result<(), GameError> {
        Ok(())
    }
    fn resident(&mut self, _: Piece) -> Result<bool, GameError> {
        Ok(true)
    }
    fn equip(&mut self, p: Piece) -> Result<(), GameError> {
        let mut c = self.0.borrow_mut();
        c.equips.push(p.item);
        c.order.push((true, p.item));
        // the game swaps a piece of the same slot itself
        c.wearing.retain(|&w| slot(w) != slot(p.item));
        let pushed: Vec<u32> = c.displace.iter().filter(|d| d.0 == p.item).map(|d| d.1).collect();
        c.wearing.retain(|w| !pushed.contains(w));
        if !c.undrawn.contains(&p.item) {
            c.wearing.push(p.item);
        }
        Ok(())
    }
    fn unequip(&mut self, item: u32) -> Result<(), GameError> {
        let mut c = self.0.borrow_mut();
        c.unequips.push(item);
        c.order.push((false, item));
        c.wearing.retain(|&w| w != item);
        Ok(())
    }
}

struct Run {
    t: Takeover,
    calls: Rc<RefCell<Calls>>,
    base: Vec<u32>,
    lines: Vec<String>,
    ms: u64,
}

impl Run {
    /// The copy in `base`, `preview` shown for `cycle_s`, run until both are on and settled.
    fn settled(preview: u32, base: &[u32], cycle_s: u32) -> Run {
        MAT_OVERRIDE_DIRTY.store(false, std::sync::atomic::Ordering::Relaxed);
        let calls = Rc::new(RefCell::new(Calls { wearing: base.to_vec(), ..Calls::default() }));
        let mut r = Run { t: Takeover::new(vec![preview], cycle_s, 5), calls, base: base.to_vec(), lines: Vec::new(), ms: 0 };
        r.t.set_catalog(Box::new(|i| (i == CORAL).then(|| "Pants".to_string())));
        r.run(4_000);
        r
    }
    fn run(&mut self, for_ms: u64) {
        let end = self.ms + for_ms;
        let (mut link, mut game) = (Link(self.calls.clone()), G(self.calls.clone()));
        let mut fit = |_: u8, _: u32| -> FitAnswer { Ok(Some(true)) };
        while self.ms < end {
            let worn = self.calls.borrow().wearing.clone();
            let s = StandIn { ped: 0x1000, ent: 1, mtype: 0, worn: Some(worn), base: Some(self.base.clone()) };
            let lines = &mut self.lines;
            let mut log = |ev: &str, kv: &[(&str, String)]| lines.push(format!("{ev} {kv:?}"));
            self.t.step(self.ms, 0x2000, Some(&s), &mut fit, &mut game, &mut link, &mut log);
            self.ms += 100;
        }
    }
    /// The menu's Refresh (a colour, colourway, eye or fur child made), with the children the look is dressed in now.
    fn refresh(&mut self, kids: &[(u32, u32)]) {
        self.calls.borrow_mut().kids = kids.to_vec();
        let mut noop = |_: &str, _: &[(&str, String)]| {};
        self.t.command(TakeoverCmd::Refresh, None, &mut noop);
    }
    fn cmd(&mut self, c: TakeoverCmd) {
        let lines = &mut self.lines;
        let mut log = |ev: &str, kv: &[(&str, String)]| lines.push(format!("{ev} {kv:?}"));
        self.t.command(c, None, &mut log);
    }
    /// (whole posts, single equips, piece loads) so far.
    fn counts(&self) -> (usize, usize, usize) {
        let c = self.calls.borrow();
        (c.posts.len(), c.equips.len(), c.loads.len())
    }
    fn said(&self, ev: &str) -> usize {
        self.lines.iter().filter(|l| l.starts_with(&format!("{ev} "))).count()
    }
    fn equips_since(&self, n: usize) -> Vec<u32> {
        let mut e = self.calls.borrow().equips[n..].to_vec();
        e.sort_unstable();
        e
    }
}

/// Colourway children of the test's pieces (the top of our colourway range; a child keeps its parent's low nibble,
/// so its slot), registered as live so the readback knows them for their parents (`worn_has_added_child`).
const TOP_CW: u32 = 0xFFFB_2F02;
const SHOES_CW: u32 = 0xFFFB_2F03;
const HEAD_CW: u32 = 0xFFFB_2F01;
const CORAL_CW: u32 = 0xFFFB_2F0A;

fn lock() -> std::sync::MutexGuard<'static, ()> {
    let g = TEST_COPY_SLOT_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    set_copy_slots(Vec::new());
    let mut live = crate::add_items_logic::LIVE_COLOURWAYS.write().unwrap_or_else(|e| e.into_inner());
    for (parent, id) in [(TOP, TOP_CW), (SHOES, SHOES_CW), (HEAD, HEAD_CW), (CORAL, CORAL_CW)] {
        if !live.iter().any(|l| l.id == Some(id)) {
            live.push(crate::add_items_logic::LiveColourway { parent, cw: cac_core::colourway::Colourway { palette: 1, rows: [1, 2, 3] }, id: Some(id) });
        }
    }
    g
}

#[test]
fn a_pick_loads_and_puts_on_only_its_own_piece_once() {
    let _g = lock();
    let r = Run::settled(HAT, &[HEAD, TOP, SHOES], 60);
    let c = r.calls.borrow();
    assert_eq!(c.posts.len(), 1, "the first dress only, whole: {:#?}", r.lines);
    assert_eq!(c.equips, vec![HAT], "the pick alone, once: {:#?}", r.lines);
    assert_eq!(c.loads, vec![vec![HAT]], "only the pick's pieces are loaded");
    assert!(c.unequips.is_empty());
    assert_eq!(r.said("takeover_recolour"), 0, "a piece put on alone is not dressed again: {:#?}", r.lines);
}

#[test]
fn a_refresh_that_changed_nothing_applies_nothing() {
    let _g = lock();
    let mut r = Run::settled(HAT, &[HEAD, TOP, SHOES], 60);
    let before = r.counts();
    r.refresh(&[]);
    r.run(3_000);
    assert_eq!(r.counts(), before, "{:#?}", r.lines);
    assert_eq!(r.said("takeover_refresh_unchanged"), 1, "{:#?}", r.lines);
}

#[test]
fn a_changed_colour_child_puts_on_only_its_piece() {
    let _g = lock();
    let mut r = Run::settled(HAT, &[HEAD, TOP, SHOES], 60);
    let (posts, equips, loads) = r.counts();
    r.refresh(&[(TOP, TOP_CW)]);
    r.run(3_000);
    assert_eq!(r.counts().0, posts, "no whole outfit: {:#?}", r.lines);
    assert_eq!(r.equips_since(equips), vec![TOP_CW], "{:#?}", r.lines);
    assert_eq!(r.calls.borrow().loads[loads..], [vec![TOP_CW]]);
    assert!(r.calls.borrow().unequips.iter().all(|&u| u == TOP), "only the piece it replaces may come off");
    assert_eq!(r.said("takeover_recolour"), 0);
}

#[test]
fn changed_children_put_on_only_their_pieces_and_refreshes_close_together_share_one_dress() {
    let _g = lock();
    let mut r = Run::settled(HAT, &[HEAD, TOP, SHOES], 60);
    let (posts, equips, _) = r.counts();
    r.refresh(&[(TOP, TOP_CW)]);
    r.run(200);
    r.refresh(&[(TOP, TOP_CW), (SHOES, SHOES_CW)]);
    r.run(3_000);
    assert_eq!(r.counts().0, posts, "no whole outfit: {:#?}", r.lines);
    assert_eq!(r.equips_since(equips), vec![TOP_CW, SHOES_CW], "{:#?}", r.lines);
    assert_eq!(r.said("takeover_refresh"), 1, "{:#?}", r.lines);
}

#[test]
fn a_refresh_on_the_base_look_puts_on_only_the_changed_piece() {
    let _g = lock();
    // the pick shown for 1 s, then the base again (its own whole dress: the pick came off, revert_to_base)
    let mut r = Run::settled(HAT, &[HEAD, TOP, SHOES], 1);
    r.run(3_000);
    let (posts, equips, _) = r.counts();
    r.refresh(&[(HEAD, HEAD_CW)]);
    r.run(3_000);
    assert_eq!(r.counts().0, posts, "{:#?}", r.lines);
    assert_eq!(r.equips_since(equips), vec![HEAD_CW], "{:#?}", r.lines);
}

#[test]
fn black_prone_pants_go_on_alone_never_with_the_whole_outfit() {
    let _g = lock();
    // pants (lower body) go on piece by piece too (owner 12-20: the whole outfit flashed the bare body)
    let mut r = Run::settled(CORAL, &[HEAD, TOP, SHOES], 60);
    r.run(2_000);
    let c = r.calls.borrow();
    assert_eq!(c.posts.len(), 1, "only the first dress is whole: {:#?}", r.lines);
    assert!(!c.equips.is_empty() && c.equips.iter().all(|&e| e == CORAL), "the pants alone: {:#?}", r.lines);
    let n = c.equips.len();
    drop(c);
    r.run(4_000);
    assert_eq!(r.counts().0, 1);
    assert_eq!(r.calls.borrow().equips.len(), n, "never again: {:#?}", r.lines);
}

const SUIT: u32 = 0x3006;

fn suit_catalog(i: u32) -> Option<String> {
    match i {
        SUIT => Some("Animal Suits".into()),
        TOP => Some("T-Shirts & Tops".into()),
        CORAL => Some("Pants".into()),
        _ => None,
    }
}

#[test]
fn a_pick_that_replaces_a_piece_of_another_slot_goes_on_before_that_piece_comes_off() {
    let _g = lock();
    // the suit takes the top's place (another slot): the top stays on until the suit reads back worn, then comes
    // off alone; never a frame without either, never the whole outfit
    let mut r = Run::settled(HAT, &[HEAD, TOP, SHOES], 60);
    r.t.set_catalog(Box::new(suit_catalog));
    let (posts, _, _) = r.counts();
    let from = r.calls.borrow().order.len();
    r.t.pinned = Some(SUIT);
    r.t.phase = TPhase::Idle;
    r.run(3_000);
    let c = r.calls.borrow();
    assert_eq!(c.posts.len(), posts, "{:#?}", r.lines);
    let order = &c.order[from..];
    let on = order.iter().position(|o| *o == (true, SUIT)).expect("the suit goes on");
    let off = order.iter().position(|o| *o == (false, TOP)).expect("the top comes off");
    assert!(on < off, "{order:?}");
    assert!(!c.wearing.contains(&TOP) && c.wearing.contains(&SUIT), "{:?}", c.wearing);
}

#[test]
fn a_pick_the_title_does_not_draw_leaves_the_pieces_it_replaces_on() {
    let _g = lock();
    let mut r = Run::settled(HAT, &[HEAD, TOP, SHOES], 60);
    r.t.set_catalog(Box::new(suit_catalog));
    r.calls.borrow_mut().undrawn = vec![SUIT];
    let (posts, _, _) = r.counts();
    r.t.pinned = Some(SUIT);
    r.t.phase = TPhase::Idle;
    r.run(4_000);
    assert_eq!(r.said("takeover_not_drawn_reverted"), 1, "{:#?}", r.lines);
    let c = r.calls.borrow();
    assert_eq!(c.posts.len(), posts, "the revert is no whole outfit: {:#?}", r.lines);
    assert!(!c.unequips.contains(&TOP), "the top never came off: {:#?}", r.lines);
    assert!(c.wearing.contains(&TOP), "{:?}", c.wearing);
}

#[test]
fn back_to_the_base_puts_a_pushed_out_base_piece_on_again_alone() {
    let _g = lock();
    // the hat pushes the top off (another slot); the base again: the hat off, the top on again, piece by piece
    MAT_OVERRIDE_DIRTY.store(false, std::sync::atomic::Ordering::Relaxed);
    let calls = Rc::new(RefCell::new(Calls { wearing: vec![HEAD, TOP, SHOES], displace: vec![(HAT, TOP)], ..Calls::default() }));
    let mut r = Run { t: Takeover::new(vec![HAT], 1, 5), calls, base: vec![HEAD, TOP, SHOES], lines: Vec::new(), ms: 0 };
    r.run(6_000);
    let c = r.calls.borrow();
    assert_eq!(c.posts.len(), 1, "only the first dress is whole: {:#?}", r.lines);
    assert!(c.unequips.contains(&HAT), "{:#?}", r.lines);
    assert!(c.equips.contains(&TOP), "{:#?}", r.lines);
    assert!(c.wearing.contains(&TOP) && !c.wearing.contains(&HAT), "{:?}", c.wearing);
}

#[test]
fn a_reset_that_changes_nothing_leaves_the_next_remove_piece_by_piece() {
    let _g = lock();
    // run 12-20: a Reset with the base already on kept its whole dress for a later single remove
    let mut r = Run::settled(HAT, &[HEAD, TOP, SHOES], 1);
    r.run(3_000);
    let (posts, _, _) = r.counts();
    r.cmd(TakeoverCmd::Reset);
    r.run(1_000);
    assert_eq!(r.said("takeover_whole_dropped"), 1, "{:#?}", r.lines);
    r.cmd(TakeoverCmd::Remove(TOP));
    r.run(2_000);
    let c = r.calls.borrow();
    assert_eq!(c.posts.len(), posts, "{:#?}", r.lines);
    assert!(c.unequips.contains(&TOP), "{:#?}", r.lines);
}

#[test]
fn the_look_already_worn_asked_again_is_no_whole_outfit() {
    let _g = lock();
    // pants (whole by lower_atomic) kept; a colour child made re-pins them (`bump_takeover_pick`)
    let mut r = Run::settled(CORAL, &[HEAD, TOP, SHOES], 60);
    r.run(2_000);
    let (posts, equips, _) = r.counts();
    r.calls.borrow_mut().kids = vec![(CORAL, CORAL_CW)];
    r.t.pinned = Some(CORAL);
    r.t.phase = TPhase::Idle;
    r.run(3_000);
    assert_eq!(r.counts().0, posts, "{:#?}", r.lines);
    assert_eq!(r.equips_since(equips), vec![CORAL_CW], "only the changed piece: {:#?}", r.lines);
    // asked again with nothing changed: nothing at all
    let (posts, equips, _) = r.counts();
    r.t.pinned = Some(CORAL);
    r.t.phase = TPhase::Idle;
    r.run(3_000);
    assert_eq!((r.counts().0, r.calls.borrow().equips.len()), (posts, equips), "{:#?}", r.lines);
}

#[test]
fn a_whole_outfit_settles_by_re_equipping_only_its_new_black_prone_piece() {
    let _g = lock();
    // the first dress puts the black-prone pants on whole (the copy wore other ones): only they go on again, alone
    MAT_OVERRIDE_DIRTY.store(false, std::sync::atomic::Ordering::Relaxed);
    let calls = Rc::new(RefCell::new(Calls { wearing: vec![HEAD, TOP], ..Calls::default() }));
    let mut r = Run { t: Takeover::new(vec![HAT], 60, 5), calls, base: vec![HEAD, TOP, CORAL], lines: Vec::new(), ms: 0 };
    // the hat is picked at once; the base's re-apply still comes once it settled, under the hat
    r.run(3_000);
    assert_eq!(r.counts().0, 1, "{:#?}", r.lines);
    assert_eq!(r.equips_since(0), vec![HAT, CORAL], "the pick, then the base's black-prone pants alone: {:#?}", r.lines);
    assert_eq!(r.said("takeover_recolour"), 1, "{:#?}", r.lines);
    r.run(4_000);
    assert_eq!((r.counts().0, r.calls.borrow().equips.len()), (1, 2), "never again: {:#?}", r.lines);
}

/// A Cat mask's female fur copy (Lucia), registered as live so the copy's id maps back to the mask.
const HEAD_FUR: u32 = crate::add_items_logic::FUR_LAST - 0x11;

#[test]
fn a_mask_colour_change_puts_on_only_the_mask() {
    let _g = lock();
    let mut r = Run::settled(HAT, &[HEAD, TOP, SHOES], 60);
    take_masks_recoloured();
    let (posts, equips, _) = r.counts();
    note_mask_recoloured(HEAD);
    r.run(2_000);
    assert_eq!(r.counts().0, posts, "no whole outfit: {:#?}", r.lines);
    assert_eq!(r.equips_since(equips), vec![HEAD], "the mask alone, once: {:#?}", r.lines);
    assert!(r.calls.borrow().unequips.is_empty());
    // nothing changed since: nothing more goes on
    r.run(2_000);
    assert_eq!(r.equips_since(equips), vec![HEAD], "{:#?}", r.lines);
}

#[test]
fn a_recoloured_mask_the_copy_does_not_wear_puts_nothing_on() {
    let _g = lock();
    let mut r = Run::settled(HAT, &[HEAD, TOP, SHOES], 60);
    take_masks_recoloured();
    let before = r.counts();
    note_mask_recoloured(0x0bad_0009);
    r.run(2_000);
    assert_eq!(r.counts(), before, "{:#?}", r.lines);
    assert_eq!(r.said("takeover_refresh_unchanged"), 1, "{:#?}", r.lines);
}

#[test]
fn a_female_fur_mask_is_never_dressed_whole_for_its_colour() {
    let _g = lock();
    {
        let mut live = crate::add_items_logic::LIVE_FUR.write().unwrap_or_else(|e| e.into_inner());
        if !live.iter().any(|f| f.id == HEAD_FUR) {
            live.push(crate::add_items_logic::LiveFur { item: HEAD, id: HEAD_FUR });
        }
    }
    // Lucia wears the mask as its female fur copy from the first dress on
    MAT_OVERRIDE_DIRTY.store(false, std::sync::atomic::Ordering::Relaxed);
    let calls = Rc::new(RefCell::new(Calls { wearing: vec![HEAD_FUR, TOP, SHOES], kids: vec![(HEAD, HEAD_FUR)], ..Calls::default() }));
    let mut r = Run { t: Takeover::new(vec![HAT], 60, 5), calls, base: vec![HEAD, TOP, SHOES], lines: Vec::new(), ms: 0 };
    r.run(4_000);
    take_masks_recoloured();
    let (posts, equips, _) = r.counts();
    note_mask_recoloured(HEAD);
    r.run(2_000);
    assert_eq!(r.counts().0, posts, "no whole outfit: {:#?}", r.lines);
    assert_eq!(r.equips_since(equips), vec![HEAD_FUR], "re-equips only the female mask copy in place: {:#?}", r.lines);
    assert_eq!(r.said("takeover_material_skipped"), 0, "{:#?}", r.lines);
    crate::add_items_logic::LIVE_FUR.write().unwrap_or_else(|e| e.into_inner()).retain(|f| f.id != HEAD_FUR);
}
