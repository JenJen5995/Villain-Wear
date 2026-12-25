//! Story-body repair, live part (rules and tables: `story_body_logic.rs`). When the title equips a hollow story body on
//! the played lead or on the partner, the absent anatomy is put back on that exact actor through the same whole-outfit
//! force apply the look machines use; the worn pieces keep their variants and order, and no stored wardrobe, selection
//! or visibility flag is read or written. Once per hollow episode per actor. Render config `story_body_repair` (on).
//!
//! Port of Modmee 0.41.1 `bed_body.inc` / `story_body.inc` (GPL-3.0-or-later). Script thread, both platforms (the
//! natives are VISE's, as appearance.rs / coll_dress.rs).

use crate::preview_copy::{now_ms, partner_handle, player, H};
use crate::probe_logic as pl;
use crate::story_body_logic as sl;
use crate::vise_link::invoke;
use std::sync::atomic::{AtomicBool, Ordering::*};
use std::sync::Mutex;

const REQUEST_OUTFIT_COLLECTION: u64 = 0xF3C8_7E2F_9F2F_F6B1;
const INSERT_OUTFIT_COLLECTION_ITEM: u64 = 0x7022_29C7_0178_11F7;
const RELEASE_OUTFIT_COLLECTION: u64 = 0x8D7F_C247_5110_7432;
const COPY_PED_OUTFIT_TO_COLLECTION: u64 = 0xB50C_7619_AE6B_8700;
const FORCE_APPLY_OUTFIT_AND_OV_FROM_COLL: u64 = 0xE8D8_0305_04D1_80D3;
const FORCE_APPLY_OUTFIT_FROM_COLL: u64 = 0x445E_49C5_5E96_BD9E;
/// A look at each actor this often.
const EVERY_MS: u64 = 1_500;

/// The body the game is about to put a look together over (the swap's hook): what it should hold instead, when it is
/// Lucia's own and holds another person's pieces while she plays as herself. The body itself is mended, not the look
/// worn: a look applied over it was taken and dropped by the title (2026-12-25), and it is used for every dressing.
pub fn mended_base(base: &[(u32, u32)]) -> Option<Vec<(u32, u32)>> {
    if !ON.load(Acquire) || !crate::pswap::plays_as_herself() {
        return None;
    }
    sl::give_back(base, base)
}

static ON: AtomicBool = AtomicBool::new(true);
struct St {
    next: u64,
    episode: [sl::Episode; 2],
}
static ST: Mutex<Option<St>> = Mutex::new(None);

/// Start-up, with the render config's text.
pub fn configure(cfg: &str) {
    let on = sl::repair_enabled(cfg);
    ON.store(on, Release);
    crate::log(if on { "story body: repair on (story_body_repair = off to disable)" } else { "story body: repair off (story_body_repair = off)" });
}

/// Save-load teardown: resets per-episode state and poll timer.
pub fn on_save_load() {
    if let Ok(mut g) = ST.lock() {
        if let Some(st) = g.as_mut() {
            st.next = 0;
            st.episode = Default::default();
        }
    }
}

fn release(c: u32) {
    if pl::coll_valid(c) {
        let _ = invoke(RELEASE_OUTFIT_COLLECTION, &[u64::from(c)]);
    }
}

/// The actor's worn (item, variant) pairs.
fn read(h: H) -> Option<Vec<(u32, u32)>> {
    let c = invoke(REQUEST_OUTFIT_COLLECTION, &[]).map(|r| r[0] as u32).filter(|c| pl::coll_valid(*c))?;
    let ok = invoke(COPY_PED_OUTFIT_TO_COLLECTION, &[h.0, h.1, u64::from(c)]).is_some_and(|r| (r[0] & 1) != 0);
    let pairs = if ok { crate::coll_dress::coll_items(c) } else { None };
    release(c);
    pairs.filter(|p| !p.is_empty())
}

/// `pairs` put on `h` whole (the force apply of appearance.rs `coll_begin`).
fn put_on(h: H, pairs: &[(u32, u32)]) -> bool {
    let Some(c) = invoke(REQUEST_OUTFIT_COLLECTION, &[]).map(|r| r[0] as u32).filter(|c| pl::coll_valid(*c)) else { return false };
    for (item, var) in pairs.iter().take(pl::COLL_MAX_ITEMS) {
        if invoke(INSERT_OUTFIT_COLLECTION_ITEM, &[u64::from(c), pl::coll_pair(*item, *var)]).is_none() {
            release(c);
            return false;
        }
    }
    let ok = match invoke(FORCE_APPLY_OUTFIT_AND_OV_FROM_COLL, &[u64::from(c), 0, h.0, h.1, 0, 0, 0]) {
        Some(r) if (r[0] & 1) != 0 => true,
        _ => invoke(FORCE_APPLY_OUTFIT_FROM_COLL, &[u64::from(c), 0, h.0, h.1, 0]).is_some_and(|r| (r[0] & 1) != 0),
    };
    release(c);
    ok
}

fn check(h: H, slot: usize, st: &mut St) {
    let row = read(h);
    let who = row.as_deref().and_then(sl::who_of);
    let hollow_row = who.and(row.as_deref());
    if !st.episode[slot].should_repair(hollow_row, now_ms()) {
        return;
    }
    let (Some(who), Some(row)) = (who, row) else { return };
    let add = sl::missing_anatomy(who, &row);
    if add.is_empty() {
        return;
    }
    crate::log(&sl::log_line(who, row.len(), &add));
    let mut all = row.clone();
    all.extend_from_slice(&add);
    let ok = put_on(h, &all);
    // read what is shown back: still hollow = the episode backs off and retries (max sl::MAX_TRIES), as Modmee
    // dressgate.inc 2576-2600 re-reads, discards and retries; whole = the episode ends
    let after = read(h);
    let still = after.as_deref().and_then(sl::who_of).and(after.as_deref());
    st.episode[slot].read_back(still);
    crate::log(&format!("story body: {} added {} piece(s), applied={ok}, still hollow={}", if slot == 0 { "player" } else { "partner" }, add.len(), still.is_some()));
}

/// Script thread, every tick.
pub fn tick() {
    if !ON.load(Acquire) || !crate::vise_link::attached() {
        return;
    }
    let now = now_ms();
    let Ok(mut g) = ST.try_lock() else { return };
    let st = g.get_or_insert_with(|| St { next: 0, episode: Default::default() });
    if now < st.next {
        return;
    }
    st.next = now + EVERY_MS;
    let Some(me) = player() else { return };
    // not while the title or the menu owns the player (pause, cutscene, a menu wear in flight)
    if crate::player_wear::blocked(me).is_some() || crate::player_wear::busy() || crate::preview_copy::WANT.load(Relaxed) {
        return;
    }
    check(me, 0, st);
    if let Some(p) = partner_handle().filter(|&p| crate::preview_copy::exists(p)) {
        check(p, 1, st);
    } else {
        st.episode[1].should_repair(None, now_ms());
    }
}
