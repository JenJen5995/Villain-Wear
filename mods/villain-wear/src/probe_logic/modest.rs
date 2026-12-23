use super::*;

/// The underwear every look wears under its clothes when it brings none of its own: (female chest, female hips, male
/// hips), Menyoo catalog items Black Bra #02, Black Briefs Underwear #01, Black Boxers Underwear #01.
pub const MODEST_FALLBACK: (u32, u32, u32) = (0x2e61_2e46, 0xafea_d15f, 0x4f17_7835);

/// Categories of clothes over the chest / over the hips: one the title leaves off leaves the base (`step_coll`).
// a fursuit body ("Animal Suits") covers both: no underwear goes on under it (owner 12-17)
pub(super) const CHEST_COVER: [&str; 12] = [
    "T-Shirts & Tops", "Shirts", "Sweatshirts", "Hoodies", "Jackets & Coats", "Dresses & Jumpsuits", "Bodysuits & Swimsuits",
    "Coveralls & Unitards", "Outfits & Uniforms", "Bras & Bikini Tops", "Vests & Gilets", "Animal Suits",
];
pub(super) const HIP_COVER: [&str; 9] = [
    "Pants", "Shorts", "Skirts", "Dresses & Jumpsuits", "Bodysuits & Swimsuits", "Coveralls & Unitards", "Outfits & Uniforms",
    "Bikini Bottoms & Leggings", "Animal Suits",
];

/// Whether a category covers the chest or the hips.
pub fn covers_body(cat: &str) -> bool {
    CHEST_COVER.contains(&cat) || HIP_COVER.contains(&cat)
}

/// Clothes the title left off a look this session (owner 12-16: "these casual shirts always dress nude and then bra
/// pops in"). Session only: what never draws is learned by the card capture (`card_capture::unwearable_on`, per
/// variant and body), since a live readback cannot tell a refused piece from one that lost its slot to another
/// (12-16: the bandeau and our own bra were learned that way and then stripped from every look).
pub(super) static UNDRAWN_COVER: std::sync::Mutex<Vec<(u8, u32)>> = std::sync::Mutex::new(Vec::new());

/// The body the learning is about: a piece that does not draw on one body may draw on the other.
pub(super) fn undrawn_body() -> u8 {
    match edited_body() {
        Some(cac_core::Gender::Male) => 1,
        Some(_) => 2,
        None => 0,
    }
}

/// The lead's own hairstyle (from their outfit at takeover), worn in place of one the title leaves off (0: unknown).
pub static LEAD_HAIR: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Categories that share the hair's slot: a hairstyle missing under one of these lost the slot, it was not refused.
pub fn is_headwear_cat(cat: &str) -> bool {
    matches!(cat, "Hats & Caps" | "Helmets" | "Masks")
}

/// Forgets what the previous lead taught this session (the lead's own hairstyle and the clothes the title left off):
/// a different lead model or a save load starts clean.
pub fn reset_lead_session() {
    LEAD_HAIR.store(0, std::sync::atomic::Ordering::Relaxed);
    UNDRAWN_COVER.lock().unwrap_or_else(|e| e.into_inner()).clear();
}

/// Bumped whenever the list changes: Random leaves these pieces out at once. Their cards are never hidden (owner 12-23).
pub static UNDRAWN_REV: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Notes clothes the title left off; true if any is new.
pub fn note_undrawn_cover(items: &[u32]) -> bool {
    let mut v = UNDRAWN_COVER.lock().unwrap_or_else(|e| e.into_inner());
    let mut new = false;
    let body = undrawn_body();
    for &i in items {
        if !v.contains(&(body, i)) && v.len() < 2048 {
            v.push((body, i));
            new = true;
        }
    }
    if new {
        UNDRAWN_REV.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
    new
}

/// A piece chosen again is tried again, whatever was learned about it.
pub fn forget_undrawn(items: &[u32]) {
    let mut v = UNDRAWN_COVER.lock().unwrap_or_else(|e| e.into_inner());
    let (body, n) = (undrawn_body(), v.len());
    v.retain(|(b, i)| *b != body || !items.contains(i));
    if v.len() != n {
        UNDRAWN_REV.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
}

/// Clothes and hairstyles the title left off a look this session.
pub fn undrawn_items() -> Vec<u32> {
    let body = undrawn_body();
    UNDRAWN_COVER.lock().unwrap_or_else(|e| e.into_inner()).iter().filter(|(b, _)| *b == body).map(|(_, i)| *i).collect()
}


/// Whether an Underwear item is worn on the chest (a bra) rather than the hips.
pub(super) fn underwear_on_chest(name: &str) -> bool {
    name.contains("Bra") && !name.contains("Underwear")
}

/// A part of the body no piece of the look covers gets underwear (owner 12-16: "they should never be fully bare"). The
/// look's own clothes are trusted: a top or bottom is never doubled with ours, since ours could take its slot and win
/// (owner 12-16: Wear gave Lucia the bra instead of her tank top). A piece that does not draw on this body
/// (`undrawn`: the card capture's record, and pieces the title left off this session) counts as bare and stays out,
/// since it would take the underwear's slot and draw nothing. `info` answers an item's (category, name).
/// Unknown body: as female. Never with the add-on (NSFWear) installed.
pub fn modest(look: &mut Vec<u32>, male: bool, undrawn: &dyn Fn(u32) -> bool, info: &dyn Fn(u32) -> Option<(String, String)>) {
    if cac_core::addon::is_loaded() {
        return;
    }
    look.retain(|i| !undrawn(*i));
    let (mut chest, mut hips) = (male, false);
    for i in look.iter() {
        let Some((cat, name)) = info(*i) else { continue };
        // a piece the card pictures caught showing nudity covers nothing there (cac_core::bare, owner 12-17)
        let (bare_chest, bare_hips) = cac_core::bare::of(*i);
        if cat == "Underwear" {
            if underwear_on_chest(&name) {
                chest |= !bare_chest;
            } else {
                hips |= !bare_hips;
            }
            continue;
        }
        chest |= CHEST_COVER.contains(&cat.as_str()) && !bare_chest;
        hips |= (HIP_COVER.contains(&cat.as_str()) || cat == "Leggings") && !bare_hips;
    }
    // first in the look, never twice
    let under = if male { MODEST_FALLBACK.2 } else { MODEST_FALLBACK.1 };
    if !hips && !look.contains(&under) {
        look.insert(0, under);
    }
    if !chest && !look.contains(&MODEST_FALLBACK.0) {
        look.insert(0, MODEST_FALLBACK.0);
    }
}

/// How long a kit taken off the player stays out of the worn base (ms). The game works a removal off a moment after
/// the call, so a worn read right after still lists the kit (ExtendedShops 1.2.1 behaviour, own implementation).
pub const TAKEN_OFF_MS: u64 = 5_000;
pub(super) static TAKEN_OFF: std::sync::Mutex<Vec<(u32, u64)>> = std::sync::Mutex::new(Vec::new());
pub(super) static TAKEN_OFF_CLOCK: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();

pub(super) fn taken_off_now() -> u64 {
    TAKEN_OFF_CLOCK.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64
}

/// A new look for the player: `off` was just taken off, `look` is what it wears now (worn again = no longer off).
pub fn note_dressed(look: &[u32], off: &[u32]) {
    if let Ok(mut l) = TAKEN_OFF.lock() {
        taken_off_update(&mut l, look, off, taken_off_now());
    }
}

/// The player's worn items without those just taken off.
pub fn drop_taken_off(worn: &mut Vec<u32>) {
    if let Ok(l) = TAKEN_OFF.lock() {
        taken_off_filter(&l, worn, taken_off_now());
    }
}

pub(super) fn taken_off_update(l: &mut Vec<(u32, u64)>, look: &[u32], off: &[u32], now: u64) {
    l.retain(|(i, at)| now.saturating_sub(*at) < TAKEN_OFF_MS && !look.contains(i) && !off.contains(i));
    l.extend(off.iter().filter(|i| **i != 0 && !look.contains(i)).map(|i| (*i, now)));
}

pub(super) fn taken_off_filter(l: &[(u32, u64)], worn: &mut Vec<u32>, now: u64) {
    worn.retain(|w| !l.iter().any(|(i, at)| i == w && now.saturating_sub(*at) < TAKEN_OFF_MS));
}

/// The leads' own brow kits (Jason, Lucia): no catalog item, part of every base face. A brows kit brings its own,
/// and two on one face are refused (ExtendedShops GPL b8a3078 `kept_styles_tied_hair`, GPL-3.0).
pub const BASE_BROW_KITS: [u32; 4] = [0xF63C_8256, 0x025F_155A, 0x2E50_B2E8, 0xAACA_11B0];
/// The leads' own lash kits (Jason, Lucia), the same way for a lashes kit.
pub const BASE_LASH_KITS: [u32; 4] = [0x1C25_D5E8, 0x5D08_BCE5, 0x5305_781B, 0xD76E_68C3];

/// The base face kits a kit of this category takes the place of.
pub(super) fn own_face_of(cat: &str) -> &'static [u32] {
    match cat {
        "Brows" | "Eyebrows" => &BASE_BROW_KITS,
        "Lashes" => &BASE_LASH_KITS,
        _ => &[],
    }
}
