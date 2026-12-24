<a name="top"></a>

<h1 align="center">Villain Wear</h1>

<h3 align="center">A Create-A-Character studio you can open anywhere in the game.<br>Clothing, hair, face, body, makeup, tattoos and fursuits on a live preview, native on Windows and Linux.</h3>

<p align="center">
  <a href="https://github.com/Villain-GH/Villain-Wear/releases/latest"><img src="https://img.shields.io/github/v/release/Villain-GH/Villain-Wear?style=for-the-badge&label=latest&color=b91c1c" alt="Latest release"></a>
  <a href="https://github.com/Villain-GH/Villain-Wear/releases/tag/v0.2.2"><img src="https://img.shields.io/badge/stable-v0.2.2-2f855a?style=for-the-badge" alt="Stable release v0.2.2"></a>
  <a href="https://github.com/Villain-GH/Villain-Wear/releases"><img src="https://img.shields.io/github/downloads/Villain-GH/Villain-Wear/total?style=for-the-badge&label=downloads&color=2f855a" alt="Downloads"></a>
  <a href="https://github.com/Villain-GH/Villain-Wear/stargazers"><img src="https://img.shields.io/github/stars/Villain-GH/Villain-Wear?style=for-the-badge&color=ffd678" alt="Stars"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-8a5cff?style=for-the-badge" alt="License: GPL-3.0-or-later"></a>
  <br>
  <img src="https://img.shields.io/badge/game-1.0.2.1-1f1f2e?style=for-the-badge" alt="Game version 1.0.2.1">
  <img src="https://img.shields.io/badge/runs%20on-Windows%20%7C%20Linux%20(PengVIn)-1f1f2e?style=for-the-badge" alt="Runs on Windows and Linux (PengVIn)">
  <img src="https://img.shields.io/badge/VISE-not%20needed-1f1f2e?style=for-the-badge" alt="VISE not needed">
  <a href="https://ko-fi.com/villaininthisgame"><img src="https://img.shields.io/badge/support%20me-1f1f2e?style=for-the-badge&logo=kofi&logoColor=ff5e5b" alt="Support me on Ko-fi"></a>
</p>

<p align="center"><b>
  <a href="#quick-install">Install</a> ·
  <a href="#what-you-can-do">Features</a> ·
  <a href="#see-it-in-action">Demos</a> ·
  <a href="#controls">Controls</a> ·
  <a href="#troubleshooting">Troubleshooting</a> ·
  <a href="https://github.com/Villain-GH/Villain-Wear/issues">Report a bug</a> ·
  <a href="#source-code">Source</a> ·
  <a href="https://github.com/Villain-GH/NSFWear">NSFWear</a>
</b></p>

---

Villain Wear is a Create-A-Character studio you can open anywhere in the game. You can change clothing, hair, face, body, makeup, tattoos and fursuits on a live preview of your character, then press **Wear** to put the look on. It runs natively on both systems:

- **Windows:** one drop-in plugin, **`villain-wear.dll`**, for most Windows launchers. It loads from the launcher's `mods\` folder, so it never conflicts with another `winmm.dll` or ASI loader.
- **Linux:** a native PengVIn mod, **`libvillain_wear.so`**, switched on in the PengVIn Launcher's **Mods** tab.

**Download** the **[latest release](https://github.com/Villain-GH/Villain-Wear/releases/latest)** (v0.2.3-beta.7) or the **[stable release](https://github.com/Villain-GH/Villain-Wear/releases/tag/v0.2.2)** (v0.2.2).

| System | File |
|---|---|
| Windows | `Villain-Wear-v<version>.zip` |
| Linux (PengVIn) | `Villain-Wear-v<version>-PengVIn.tar.gz` |

**Author:** Villain ([Villain-GH](https://github.com/Villain-GH))
**License:** GNU General Public License v3.0 or later (`GPL-3.0-or-later`)

## See it in action

| Characters and Random | Face, hair and makeup |
| :---: | :---: |
| ![Characters and Random](demos/demo-characters-and-random.gif) | ![Face, hair and makeup](demos/demo-face-hair-makeup.gif) |

| Clothing | Headwear and tattoos |
| :---: | :---: |
| ![Clothing](demos/demo-clothing.gif) | ![Headwear and tattoos](demos/demo-headwear-and-tattoos.gif) |

| Fursuits | Skin tone |
| :---: | :---: |
| ![Fursuits](demos/demo-fursuits.gif) | ![Skin tone](demos/demo-skin-tone.gif) |

## What you can do

### Characters
- **Edit either lead.** You can edit the character you play or the other lead, and swap between them from the Character tab.
- **Wear another character.** You can wear another character's look, or switch to a different character model.
- **Random look and Random character.** A random look picks a hairstyle, top, bottom, shoes, hair colour and garment dyes. Random never picks pieces known to show nudity or pieces the game does not draw on that body.
- **Undo, Redo and Reset.** Each step goes back one change; Reset returns to the look of your last Wear.
- **Move characters between installs**. Export on the Looks tab writes the whole character (body, face, eye and hair colour, colourways and material colours) to one file; Import reads it on another install or launcher. NSFWear pieces and tones ride along in an encoded block, read back only where NSFWear is installed.
- **Built-in Protagonist Swap**. Play as another character; outfits from a home wardrobe or the car trunk go onto that character.

### Clothing
- **Every piece the game ships, as cards.** Tops, shirts, hoodies, jackets, dresses, pants, shorts, skirts, shoes, underwear, swimwear, outfits and more. Hovering a card previews it, clicking keeps it, and a held click combines it with what you wear.
- **Variations.** Every colour and pattern of a piece is shown in a strip on its card. Variations the game does not draw on your body are left off.
- **Garment Dye.** A colour wheel for each worn piece, opened from the Clothing header.
- **Clothes Fit.** Fit sliders in centimetres, plus garment jiggle and hip lift.
- **NPC outfits.** NPC kits can be worn, and their styles load ahead of time.
- **Saved outfits.** Save whole looks and put them back on later.
- **The game's own wardrobe**. Wear adds stock clothes you don't own yet to the character's wardrobe, so the game's Saved Outfits and the car trunk keep the look. Villain Wear's own and add-on items are never added to the save.

### Face, body and skin
- **Body sliders:** chest, waist, hips, butt, arms, legs and more, previewed live.
- **Face sculpt:** 34 controls. Head, eyes, iris, pupil, ears, teeth and neck move the face bones. Jaw, chin, cheeks, nose and lips reshape the head mesh.
- **Skin:** ten tone swatches from Porcelain to Ebony, plus tone, warmth and head, upper and lower body match sliders on the Skin tab.
- **Eyes:** custom eye colours.

### Hair, makeup and nails
- **Hairstyles and facial hair**, with a hair colour wheel and the game's own hair colour swatches.
- **Makeup & Nails tab:** lipstick, eyeshadow, eyeliner, blush, brows, lashes, all 103 full-face makeup looks, fingernails and toenails. You can wear them together; previewing toenails moves the camera to the feet and takes off shoes and socks.

### Headwear, accessories and tattoos
- **Hats, helmets, masks, glasses, jewellery, bags and gloves.**
- **Grillz:** one card per set. The character opens their mouth while trying them on, and four sets have a colour wheel with metal and gem presets.
- **Tattoos** by body zone.

### Fursuits
- **Full sets and single pieces:** Fox, Cat, Wolf and German Shepherd suits, masks, gloves, tails and feet.
- **HD fit for both bodies.** The suits are refitted to Lucia's and Jason's bodies by the included `villain-wear-meshpatch-fur` folder, so arms, masks, chests and tails sit right.
- **Lucia's own fit**. The `villain-wear-furcopies` folder holds female-fitted copies of the suits, so Lucia and Jason each wear their own fit.
- **Fur colours:** mask and fur colour zones with their own colour wheels.

### Modesty guard
- The preview is never left bare. Underwear goes on only where nothing else covers. Pieces that show nudity are covered or skipped, and pieces the game does not draw on that body are learned and hidden.
- The optional NSFWear add-on (below) turns this off.

## Quick install

### Windows
1. Extract the zip anywhere.
2. Run **`install.bat`** and point it at your launcher's **`mods`** folder (or its `bin` folder: `install.bat` then installs into `mods\`). It copies:
   - `villain-wear.dll`
   - the `villain-wear-meshpatch-fur` folder (the fursuit fit, about 3.5 MB)
   - the `villain-wear-furcopies` folder (Lucia's fursuit fit, about 5.5 MB)
   - `villain-wear-render.txt` (only if you don't have one)
   - `download-assets.bat` and `diagnose.bat`

   To install by hand instead, put those files and folders in `mods\`.
3. **Optional:** let `install.bat` run **`download-assets.bat`** (or run it yourself later) for the HD card pictures from [villain-wear-assets](https://github.com/Villain-GH/villain-wear-assets). Villain Wear works without them; cards then show their names.
4. Start the game and press **`F3`**, or hold **`RB`** and then press **`D-pad Left`**, to open or close Villain Wear.

**Upgrading from 0.1.9 or older:** delete the old Villain Wear `winmm.dll` from `bin\`, so the mod doesn't load twice. `install.bat` checks it by SHA-256 and offers to remove it. It never touches another mod's `winmm.dll`.

**Older launcher without a `mods\` loader:** rename `villain-wear.dll` to `winmm.dll` in `bin\`, or to `villain-wear.asi` in your ASI loader's `plugins\` folder.

### Linux (PengVIn)
PengVIn already offers Villain Wear in its Launcher's **Mods** tab. The drop-in update gets you the newest version before PengVIn ships it. It needs an x86-64-v2 CPU and glibc 2.35 or newer (Ubuntu 22.04, Fedora 36, Arch and newer).

1. Close the title.
2. Extract and run the installer:
   ```sh
   tar xzf Villain-Wear-v<version>-PengVIn.tar.gz
   cd Villain-Wear-v<version>-PengVIn
   ./install.sh
   ```
   It installs into the mods folder set in `~/.config/PengVIn/config.toml` (`[title] mods = ...`), or `~/.local/share/PengVIn/mods`. To pick another folder: `./install.sh /path/to/mods`. Your saved looks and settings are kept.
3. In the PengVIn Launcher's **Mods** tab, switch Villain Wear on if it isn't on yet.
4. Start the title and press **`F5`**, or hold **`RB`** and then press **`D-pad Left`**, to open or close Villain Wear.

PengVIn updates leave the drop-in alone. To go back to the Villain Wear PengVIn builds itself, delete `<mods>/villain-wear` and switch it on again in the **Mods** tab. `INSTALL.txt` in the archive has manual install steps.

## Controls
- **Open or close:** `F3` on Windows, `F5` on Linux (`F3` is PengVIn's performance overlay there; rebind it in **Pause > Settings > PengVIn > Mods**), or hold **`RB`** first and then press **`D-pad Left`**. The order matters, so the vehicle radio (`D-pad Left` + `RB`) is never interrupted.
- **Mouse:**
  - Hovering a card previews it, a click keeps it, and a held click combines it.
  - A right click or `Esc` reverts, and `[` / `]` undo and redo.
  - `F3` (Windows) or `F5` (Linux) closes the studio.
- **Controller:**
  - `LB` and `RB` (or `Tab`) highlight a tab, and `A` or `Enter` opens it.
  - On a card with variations, the first `A` opens its strip and the second wears the highlighted variation. On a card without variations, `A` wears it.
  - `B` reverts, and `X` / `Y` undo and redo.
  - Hold `Menu` to Wear, and `LB` + `D-pad Down` closes the studio.
- **Animation wheel (optional):** set `anim_wheel_mode = standalone` in `villain-wear-render.txt`. The default chord is `LB` + `D-pad Up`: hold the first button, then press the second.

## Optional NSFWear add-on
- Get the **[latest NSFWear release](https://github.com/Villain-GH/NSFWear/releases/latest)**: `nsfwear.dll` on Windows (beside `villain-wear.dll` in `mods\`), or the `NSFWear` folder in your PengVIn mods folder. It adds the NSFW tab, bare body layers, genital cards, presets, strip rules and adult animations; Villain Wear's Settings get an **NSFW content** on/off row while it is installed.
- **To stay 100% SFW:** delete `nsfwear.dll` (or the `NSFWear` folder).
- The texture customizers (areola, vulva lips, penis tone) need PengVIn's texture hook, so they are off on Windows.

## Troubleshooting
- **Windows Defender or SmartScreen blocks the DLL:** add your `mods\` folder to the Windows Security exclusions. Before extracting, right-click the zip, choose **Properties** and tick **Unblock**. You can check the hashes against `SHA256SUMS.txt`.
- **Something doesn't work:** run **`diagnose.bat`** in `mods\`. It writes `villain-wear-diag.txt` with hashes, the Zone.Identifier check, sibling mods and VISE, your config and the end of `villain-wear.log`. Post that file in Discord.
- **Linux:** check the mod's status in the PengVIn Launcher's **Mods** tab and its log in `<mods>/.pengvin/logs/villain-wear.log`.
- **Fursuits look like the stock male fit:** check that `villain-wear-meshpatch-fur\index.tsv` is in `mods\` (on Linux: `<mods>/villain-wear/villain-wear-meshpatch-fur/index.tsv`). `villain-wear.log` lists what it loaded at start (`mesh_patch: ... patch(es) indexed`).

## Self-contained
All item catalogs, wear styles, fur palettes, the story cast, animations and the 1.0.2.1 native table are built into `villain-wear.dll` and `libvillain_wear.so`, so you don't need VISE or catalog files. The only extras are the fursuit fit folder that ships with it and the optional card pictures.

## Source code
The full Rust source tree (`mods/villain-wear`, `crates/pengvin-mod`, `Cargo.toml`, `build.sh`, `Containerfile`, `PROVENANCE.txt`) lives directly in this repository, and the corresponding source archive is also attached to each release. From **0.2.2-alpha.1** on it is one archive for both systems, `villain-wear-<version>-source.tar.gz`: the tree both binaries were built from, with `build.sh` (a container build for the portable Linux `.so`), `PROVENANCE.txt` (commit, build steps, binary hashes), `LICENSE` and the third-party license texts. Check it against `SHA256SUMS-source.txt` on that release.

**v0.2.1** shipped one archive per system:

| Archive | Builds | How it was established |
|---|---|---|
| `villain-wear-0.2.1-linux-source.tar.gz` | `libvillain_wear.so` (Linux, PengVIn) | Taken from the commit the binary was built from. Rebuilt in the original build directory, that commit gives a byte-identical `.so`. |
| `villain-wear-0.2.1-windows-source-build-verified-snapshot.tar.gz` | `villain-wear.dll` (Windows) | A **build-verified source snapshot**: no archive was kept when the DLL was built, so the tree was put back together after the release and rebuilt. The rebuild differs from the released DLL in 12 bytes only, all in the link timestamp and PDB GUID fields. |

Each archive has a `PROVENANCE.txt` (what it is, how it was checked, build environment, known gaps), build instructions, a script to compare your own build with the released binary, `LICENSE` and the third-party license texts. Check the archives against `SHA256SUMS-source.txt` on the release. Local file paths in tests, developer tools and comments were removed for publication; `PROVENANCE.txt` lists each edit.

In the `SOURCES.md` and `NOTICE.md` tables, paths such as `dll/src/...` and `core/src/...` refer to the Windows archive. In the Linux archive, `dll/src/` is `mods/villain-wear/src/` and the other crates are under `mods/villain-wear/cac-menu/`.

## Credits
See `NOTICE.md`, `NOTICE-Z-ROX.md` and `SOURCES.md`. Full license texts for the fonts, catalogs and libraries built into the binaries are in `THIRD-PARTY-LICENSES.txt` and `RUST-STD-COPYRIGHT.txt`.
