# Villain Wear — Sources & Attribution

## Author & Reuse Policy

**Villain Wear** — Copyright (c) 2026 **Villain** (`Villain-GH`, <https://github.com/Villain-GH>).  
Licensed under **GPL-3.0-or-later** (open-source).

**Attribution requirement:** Anything taken from or built upon Villain Wear (code, data tables, tooling, assets, or derivative works) **MUST** credit **Villain (`Villain-GH` — <https://github.com/Villain-GH>)** and preserve this attribution notice.

---

## Upstream Sources & Credits

Every project and author whose research, data, or code informed Villain Wear:

Paths in the last column refer to the Windows source archive of each release (see "Source code" in `README.md`). In the Linux archive, `dll/src/` is `mods/villain-wear/src/` and the other crates are under `mods/villain-wear/cac-menu/`. `tools/`, `findings/` and `research/` are the author's working notes and generators; they are not part of the source archives.

| Project / Author | License | What Was Used | Where in Villain Wear |
|---|---|---|---|
| **Modmee Character Editor** (v0.30.1–v0.31.11) by **KLVS and Z-ROX** (<https://github.com/Modmee/modmee-character-editor>) | GPL-3.0-or-later (`NOTICE-Z-ROX.md` included) | Preview copy, section & editor cameras, outfit collection dressing (`coll_*`), body shape sliders, face sculpt bones/pose-slot hook (`sculpt.inc`, `posehook.inc`), per-axis pose bases & jiggle (`jiggle.inc`), custom hair colour ramp baking & wheel UI (`haircol.inc`, `haircol_game.inc`), in-memory 0x4042 mesh patching (`clothmesh.inc`, `facemesh.inc`), Vodka 0.6.3 / Larp renderer vertex-buffer range refresh (`face_display.inc`), card capture black-frame/readiness rules (`thumbcap.cpp`, `thumbs.inc`), people/adult/pubic/bare-layer tables, tattoo places, None/Default wardrobe reset cards, character import/export format (`impex`), cutscene guard (`dressgate.inc`) | `body-pure/src/face.rs`, `body-pure/src/jiggle.rs`, `body-pure/src/haircol.rs`, `core/src/people.rs`, `core/src/people_facts.rs`, `core/src/tattoo_places.rs`, `core/src/wardrobe_reset.rs`, `core/src/impex.rs`, `dll/src/coll_dress.rs`, `dll/src/face_sculpt.rs`, `dll/src/hair_colour.rs`, `dll/src/mesh_patch.rs`, `dll/src/vb_refresh.rs`, `dll/src/card_capture_logic.rs`, `dll/src/hook.rs`, `dll/src/characters.rs`, `ui/src/face_panel.rs`, `ui/src/hair_colour_panel.rs`, `tools/gen_people.py`, `tools/meshpatch/pack.py` |
| **Kerosene** (up to v0.11.0) by **ACDevkit & Kerosene contributors** (incl. **woxa99** PR #20) | MIT (Copyright 2026 ACDevkit & contributors) | Wardrobe catalog data, model-change method, peds list, inventory equip/wardrobe tree walk (`wardrobe.cpp`), nearby-ped scan & animal/NPC combat/flee/cower call shapes (`game.cpp`, `animals.cpp`, `npc.cpp`), teleport landing/ground probe (`teleport.cpp`), whole-look dressing & "Wear Their Look" watcher (`looks.cpp`, `wearlook.cpp`), Play as Nearest NPC & NPC refusals (`playAsNpc`), story-outfit numbering | `catalog-kerosene.tsv`, `dll/src/player_wear.rs`, `dll/src/furry_aggro.rs`, `dll/src/fur_hostility.rs`, `dll/src/photo_spot.rs`, `dll/src/appearance.rs`, `dll/src/target.rs`, `dll/src/outfits.rs` |
| **VISE** by **letilav0** | MIT (Copyright 2026 letilav0) | Script-thread native ABI (`vise.h`) and native hashes | `dll/src/vise_link.rs`, `vise-bridge/`, native hash tables across `dll/src/` |
| **Protagonist Swap** by **Sweet-Victory** | GPL-3.0-or-later | Model look-list walk (`DEFAULT_LOOK` + composer read) and whole-look lead swap concept (`LUCIA_BODY` part list) | `dll/src/outfits_logic.rs`, `core/src/outfits.rs`, `dll/src/appearance.rs` |
| **holdmysocks** by **SixNG** | GPL-3.0 | Body shape control names and groups (`bodyshape.rs`) | `body-pure/`, `ui/` body slider labels |
| **Menyoo** | (catalog naming) | Item catalog names and category labels | `catalog-menyoo.tsv` |
| **GTA VI Landmarks Data** by **gtadb.org & contributors** | CC BY 4.0 (<https://creativecommons.org/licenses/by/4.0/>) | Default photo spot coordinates (Southpoint Airfield `-2776.2, -4421.3`) | `dll/src/photo_spot_logic.rs` |
| **windows-sys / windows-link / windows** (Microsoft) | MIT OR Apache-2.0 | Rust Win32 API bindings | `dll/Cargo.toml` |

For full per-file provenance and license notes, see [NOTICE.md](NOTICE.md) and [NOTICE-Z-ROX.md](NOTICE-Z-ROX.md).
