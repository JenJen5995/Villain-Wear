# Villain Wear: credits and notices

## Project Author & Attribution Requirement

**Villain Wear** — Copyright (c) 2026 **Villain** (`Villain-GH`, <https://github.com/Villain-GH>).

Licensed under the **GNU General Public License v3.0 or later (GPL-3.0-or-later)**, Section 7(b) attribution preservation applies:

- This project is open-source. You may use, study, modify, and redistribute it under GPL-3.0-or-later.
- **Attribution required:** Any code, data, assets, tools, or derivative works taken from or based on Villain Wear **MUST** clearly credit **Villain (`Villain-GH` — <https://github.com/Villain-GH>)** and keep this notice intact.

---

## Third-Party Credits

Collected 2026-12-10 from findings/CF-license-audit.md and findings/CJ-body-shape.NOTICE-additions.md. All modules
of Villain Wear, including dll/src/section_cam.rs, are GPL-3.0-or-later; Menyoo's catalog names are GPL-3.0-or-later
(both settled 2026-12-17, after the 0.2.1 release; this copy of the notice is updated to say so).

- Preview copy, section camera, editor camera numbers, body shape sliders (method, game routine addresses, store chain):
  **KLVS and Z-ROX** (Modmee, GPL-3.0-or-later). NOTICE-Z-ROX.md is shipped beside this file, unchanged.
- Preview copy dressing by outfit collection (dll/src/coll_dress.rs, findings/CL-collection-dressing.md): method,
  outfit pool layout, OUTFIT_REQUEST routine and collection lock/lookup addresses from **KLVS and Z-ROX** (Modmee,
  GPL-3.0-or-later; plugin.cpp coll_* / internal_request / apply_request); native hashes from **VISE** (MIT).
- Body control names and groups: **SixNG** (bodyshape.rs, holdmysocks, GPL-3.0).
- Script-thread natives: **VISE** (MIT, Copyright 2026 letilav0): vise.h ABI in dll/src/vise_link.rs, vise-bridge.
- Wardrobe catalog data, model-change method, peds list: **Kerosene** (MIT, Copyright 2026 ACDevkit and the Kerosene
  contributors).
- Wear on the player (dll/src/player_wear.rs, dll/src/player_wear_logic.rs, findings/CM-wear-on-player.md): inventory
  natives (GET_INVENTORY_ID, GUID_FROM_ITEM, GET_ITEM, GET_CHILD, _INVENTORY_EQUIP_ITEM_WITH_GUID), the wardrobe tree
  walk, the record layout, the take-off / put-on rule and the body item rule (issue #13) from **Kerosene**
  `src/wardrobe.cpp` (MIT, Copyright 2026 ACDevkit and the Kerosene contributors); the live look by outfit collection
  as in the preview copy dressing (**KLVS and Z-ROX**, Modmee, GPL-3.0-or-later; native hashes **VISE**, MIT).
- Furry aggro (dll/src/furry_aggro.rs, dll/src/furry_aggro_logic.rs, findings/CP-furry-predators.md): the nearby-ped
  array layout (`scanManaged`, src/game.cpp), the animal charge, combat and clear-tasks call shapes (src/animals.cpp,
  src/engine_vicehook.cpp) and the rule to avoid IS_PED_DEAD_OR_DYING on every-tick scans from **Kerosene** (MIT,
  Copyright 2026 ACDevkit and the Kerosene contributors); no code copied. Native hashes from **VISE** (MIT).
- Fur hostility (dll/src/fur_hostility.rs, dll/src/fur_hostility_logic.rs, findings/DL-fur-hostility.md): the call
  shapes of TASK_COMBAT_PED / TASK_FLEE_PED / TASK_COWER (src/npc.cpp), the population-type rule (src/game.cpp,
  src/world.cpp) and the COP relationship group (research/bodyguards/POLICE.md) from **Kerosene** (MIT, Copyright 2026
  ACDevkit and the Kerosene contributors); no code copied. Native hashes and argument layouts from **VISE** (MIT).
- Card capture photo session (dll/src/photo_spot.rs, dll/src/photo_spot_logic.rs): the default photo spot, Southpoint
  Airfield (x -2776.2, y -4421.3), from the **GTA VI Landmarks Data** by gtadb.org and contributors (CC BY 4.0,
  https://creativecommons.org/licenses/by/4.0/), as shipped in Kerosene data/locations.txt; the teleport landing
  method (hold heights, ground probe, settle and sink watch) from **Kerosene** `src/teleport.cpp` (MIT, Copyright 2026
  ACDevkit and the Kerosene contributors), re-implemented, no code copied. Native hashes and the weather call shape from
  **VISE** (MIT).
- Outfits category (dll/src/outfits.rs, dll/src/outfits_logic.rs, core/src/outfits.rs, findings/CR-outfits.md): the
  look walk (DEFAULT_LOOK by model number and index, the filed-hash end rule) and the composer read of a look's pieces
  (alloc, clear, add_look, lookup, release under the outfit lock), first shipped by the **protagonist-swap mod**
  (Sweet-Victory, GPL-3.0-or-later; wears.rs `take`, `look_pieces`), re-derived, no code copied; composer routine
  prologues from **KLVS and Z-ROX** (Modmee, GPL-3.0-or-later; dressgate.inc); "Look N" numbering and the story outfit
  read from **Kerosene** (MIT, Copyright 2026 ACDevkit and the Kerosene contributors); story-outfit native hashes from
  **VISE** (MIT, Copyright 2026 letilav0).
- Edit target and Play as NPC (dll/src/target.rs, dll/src/target_logic.rs, dll/src/preview_copy.rs, dll/src/model_swap.rs,
  ui/src/target_select.rs, findings/CQ-character-switch.md): VI_GET_SECONDARY_PLAYER_PED / perschar natives and the
  story-character test, the nearby-ped array layout (`scanManaged`, src/game.cpp), the refusals for taking a person
  over (npcRefused: story characters, the dead, animals, vehicles, population types 1 to 5), the spot in front of the
  player (spawnBeside) and Play as Nearest NPC with fresh = FALSE (playAsNpc, woxa99's pull request #20) from
  **Kerosene** (MIT, Copyright 2026 ACDevkit and the Kerosene contributors), re-implemented, no code copied; the safe
  partner resolve (no fallback to the played ped) from findings/CQ D8; native hashes from **VISE** (MIT).
- Modmee port, owner decision 12-11 (findings/CZ-modmee-port.md), from **Modmee Character Editor v0.30.1 by KLVS and
  Z-ROX** (GPL-3.0-or-later, https://github.com/Modmee/modmee-character-editor; their copyright notices kept, each
  porting file says "Ported from Modmee <file> (KLVS, Z-ROX), GPL-3.0-or-later"):
  - Card capture (dll/src/card_capture_logic.rs): the black-picture test and the retake twice at most (thumbcap.cpp,
    thumbs.inc), the readiness floor after the piece shows (thumbs.inc).
  - Face sculpt (body-pure/src/face.rs, dll/src/face_sculpt.rs, ui/src/face_panel.rs, dll/src/hook.rs
    `after_stub` / `hook_entry_after`): the face bone control table and ranges, the head frame and bone offset maths,
    the pose-slot write on top of the game's values (sculpt.inc), the skeleton layout, the five game routines and
    their bytes and the post-call pose stub with its unwind data (posehook.inc).
- Modmee port, agent B (12-11; findings/CZ-modmee-port.md "Port log (agent B)"): **KLVS and Z-ROX** (Modmee Character
  Editor v0.30.1, GPL-3.0-or-later, https://github.com/Modmee/modmee-character-editor; NOTICE-Z-ROX.md applies).
  Each ported file names its Modmee source in its header ("Ported from Modmee <file> v0.30.1 (KLVS, Z-ROX),
  GPL-3.0-or-later"):
  core/src/people.rs (people_pieces.inc, people_adult.inc, people_tags.inc, wear_ui.inc wd_extra_build, plugin.cpp
  people_load / src_adult), core/src/people_facts.rs (zrox_tables.hpp: HEADS, BODY_UPPER, BODY_LOWER, PUBIC,
  BARE_LAYERS), core/src/tattoo_places.rs (ui1.inc SU_TAT_PLACES), core/src/wardrobe_reset.rs (cat_reset.inc, wear_ui.inc
  None / Default cards), core/src/impex.rs and dll/src/characters.rs (impex_fmt.h, impex.inc), tools/gen_people.py (the
  people data tables, wd_extra_build, WD_ONE names), and the data files catalog-people.tsv and catalog-people-models.tsv
  made from them.
- Appearance swap (dll/src/appearance.rs, dll/src/appearance_logic.rs, core/src/outfits.rs `over_body`,
  findings/DV-appearance-swap.md): the whole-look dressing order, routine prologues and timing (looks.cpp
  `looks::wearFrom`), the "Wear Their Look" watcher, its more-than-half test, the 3 s spacing and the pause after
  5 put-backs a minute, per-lead persistence and Restore by item (wearlook.cpp, wear_look.ini), body / head / hair
  category names (metaped.cpp, ped_bodies.inc) from **Kerosene 0.11.0** (MIT, Copyright 2026 ACDevkit and the Kerosene
  contributors), re-implemented, no code copied. The idea of a lead dressed in another character's whole look, and the
  `LUCIA_BODY` part list, from **Protagonist Swap** (Sweet-Victory, GPL-3.0-or-later): the idea and facts only, no code.
  The outfit collection request routine from **Modmee** (KLVS and Z-ROX, GPL-3.0-or-later); native hashes from
  **VISE** (MIT).
- Custom hair colour (body-pure/src/haircol.rs, dll/src/hair_colour.rs, ui/src/hair_colour_panel.rs,
  findings/DY-hair-colour.md): strand hair colour set and ramp table layout, 4-ramp x 16-colour HSV/tip/streak baking,
  stock black ramp layout check, per-ped hair handle walk, and colour wheel UI method from **Modmee Character Editor
  v0.31.0 by KLVS and Z-ROX** (GPL-3.0-or-later, https://github.com/Modmee/modmee-character-editor; `haircol.inc`,
  `haircol_game.inc`), re-implemented from verified binary facts, credit "KLVS and Z-ROX".
- In-memory mesh patch (dll/src/mesh_patch.rs, dll/src/mesh_patch_logic.rs, tools/meshpatch/pack.py,
  findings/DZ-mesh-patch.md): ped draw handler -> appearance -> element array walk (`cm_walk`), resource allocation
  range search (`fm_res_range`), 0x4042 vertex block header/stream-table parsing (`fm_parse`), and in-place vertex
  block patching rules from **Modmee Character Editor v0.31.0 by KLVS and Z-ROX** (GPL-3.0-or-later,
  https://github.com/Modmee/modmee-character-editor; `clothmesh.inc`, `facemesh.inc`), re-implemented from verified
  facts, credit "KLVS and Z-ROX".
- Per-axis pose base, r18h (body-pure/src/face.rs `pose_base` / `pose_apply`, body-pure/src/jiggle.rs `pose_bone`):
  **KLVS and Z-ROX** (Modmee Character Editor v0.31.4, GPL-3.0-or-later; NOTICE-Z-ROX.md applies). Ported from
  `sculpt.inc` `pose_base()` (finite check first, then per-axis base update) and `fs_adjust()` (work on base copies,
  check outputs finite before saving bases and writing the slot), and the same per-axis update in `jiggle.inc` `jg_pose`.
- Cutscene guard (dll/src/player_wear.rs `blocked()`): IS_CUTSCENE_PLAYING usage cross-checked against Modmee v0.31.4
  `dressgate.inc` (**KLVS and Z-ROX**) and Kerosene.
- windows-sys, windows-link, windows (MIT OR Apache-2.0).

Suggested credits line (body sliders): "Body shape sliders: method and game routines by KLVS and Z-ROX (Modmee);
control names by SixNG."

Suggested credits line (face, capture): "Face sliders and card capture readiness ported from Modmee by KLVS and Z-ROX."


---

### ExtendedShops v1.1.2 (GPL-3.0)

- **Source**: `iMex6K/ExtendedShops`, tag `v1.1.2` (<https://github.com/iMex6K/ExtendedShops>, `GPL-3.0`).
- **What is adapted**:
  - Live character-switch wheel portrait refresh (`portrait_refresh.rs`, `portrait_refresh_logic.rs`, adapted from `src/styles/portrait_refresh.cpp`).
  - Direct NPC outfit-by-model preload without spawning peds (`pack_hold.rs`, `villain-wear-pack-owners.tsv`, adapted from `src/styles/npc_outfits.cpp` and `src/generated/npc_kit_models.hpp`).
  - Native save-persistence sorted item table extension (`save_tables.rs`, `save_tables_logic.rs`, adapted from `src/shop/item_tables.cpp`).
  - Cross-body Type-88 hair strand suffixes, UV-paired head surface displacement field, and U-arch per-jaw-row grillz alignment (`cross_body_fit_logic.rs`, `dll/data/hair_suffixes.txt`, adapted from `tools/esconvert/src/{field.rs,teeth.rs,hair_suffixes.txt}`).
  - Grillz material-set/palette constants and native streaming registration RVAs (`grillz_logic.rs`, `body_copies_logic.rs`, adapted from `src/fit/body_fit.cpp`).
  - Unlocked Makeup & Nails appearance/virtual style kit hashes and duplicate NPC style list (`catalog-kerosene.tsv`, `dll/data/identical_styles.txt`, adapted from `src/generated/{appearance_items.hpp,virtual_styles.hpp,identical_styles.hpp}`, originating from Z-ROX by KLVS and contributors, GPL-3.0-or-later).
  - Chainable `NtTerminateProcess` clean-exit guard (`vodka_guard.rs`, `vodka_guard_logic.rs`, adapted from `src/game/process_end.cpp`).
