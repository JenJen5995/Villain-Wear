# Villain Wear for Windows (works with most launchers)

Villain Wear is a Create-A-Character studio you can open anywhere in the game. You can change clothing, hair, face, body, makeup, tattoos and fursuits on a live preview of your character, then press **Wear** to put the look on. It ships as one drop-in plugin, **`villain-wear.dll`**. It loads from the launcher's `mods\` folder, so it never conflicts with another `winmm.dll` or ASI loader.

**Download:** get `Villain-Wear-v<version>.zip` from the **[latest release](https://github.com/Villain-GH/Villain-Wear/releases/latest)**.

**Author:** Villain ([Villain-GH](https://github.com/Villain-GH))
**License:** GNU General Public License v3.0 or later (`GPL-3.0-or-later`)

## See it in action

| Characters and Random | Face, hair and makeup |
| :---: | :---: |
| ![Characters and Random](demos/demo-characters-and-random.gif) | ![Face, hair and makeup](demos/demo-face-hair-makeup.gif) |

| Clothing | Headwear and tattoos |
| :---: | :---: |
| ![Clothing](demos/demo-clothing.gif) | ![Headwear and tattoos](demos/demo-headwear-and-tattoos.gif) |

| Fursuits |
| :---: |
| ![Fursuits](demos/demo-fursuits.gif) |

## What you can do

### Characters
- **Edit either lead.** You can edit the character you play or the other lead, and swap between them from the Character tab.
- **Wear another character.** You can wear another character's look, or switch to a different character model.
- **Random look and Random character.** A random look picks a hairstyle, top, bottom, shoes, hair colour and garment dyes. Random never picks pieces known to show nudity or pieces the game does not draw on that body.
- **Undo, Redo and Reset.** Each step goes back one change; Reset returns to the look of your last Wear.

### Clothing
- **Every piece the game ships, as cards.** Tops, shirts, hoodies, jackets, dresses, pants, shorts, skirts, shoes, underwear, swimwear, outfits and more. Hovering a card previews it, clicking keeps it, and a held click combines it with what you wear.
- **Variations.** Every colour and pattern of a piece is shown in a strip on its card. Variations the game does not draw on your body are left off.
- **Garment Dye.** A colour wheel for each worn piece, opened from the Clothing header.
- **Clothes Fit.** Fit sliders in centimetres, plus garment jiggle and hip lift.
- **NPC outfits.** NPC kits can be worn, and their styles load ahead of time.
- **Saved outfits.** Save whole looks and put them back on later.

### Face, body and skin
- **Body sliders:** chest, waist, hips, butt, arms, legs and more, previewed live.
- **Face sculpt:** 34 controls. Head, eyes, iris, pupil, ears, teeth and neck move the face bones. Jaw, chin, cheeks, nose and lips reshape the head mesh.
- **Skin:** tone, warmth and skin match on the Body tab.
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
- **Fur colours:** mask and fur colour zones with their own colour wheels.

### Modesty guard
- The preview is never left bare. Underwear goes on only where nothing else covers. Pieces that show nudity are covered or skipped, and pieces the game does not draw on that body are learned and hidden.
- The optional NSFWear add-on (below) turns this off.

## Quick install
1. Extract the zip anywhere.
2. Run **`install.bat`** and point it at your launcher's **`mods`** folder (or its `bin` folder: `install.bat` then installs into `mods\`). It copies:
   - `villain-wear.dll`
   - the `villain-wear-meshpatch-fur` folder (the fursuit fit, about 3.5 MB)
   - `villain-wear-render.txt` (only if you don't have one)
   - `download-assets.bat` and `diagnose.bat`

   To install by hand instead, put those files and the `villain-wear-meshpatch-fur` folder in `mods\`.
3. **Optional:** let `install.bat` run **`download-assets.bat`** (or run it yourself later) for the HD card pictures from [villain-wear-assets](https://github.com/Villain-GH/villain-wear-assets). Villain Wear works without them; cards then show their names.
4. Start the game and press **`F3`**, or hold **`RB`** and then press **`D-pad Left`**, to open or close Villain Wear.

**Upgrading from 0.1.9 or older:** delete the old Villain Wear `winmm.dll` from `bin\`, so the mod doesn't load twice. `install.bat` checks it by SHA-256 and offers to remove it. It never touches another mod's `winmm.dll`.

**Older launcher without a `mods\` loader:** rename `villain-wear.dll` to `winmm.dll` in `bin\`, or to `villain-wear.asi` in your ASI loader's `plugins\` folder.

## Controls
- **Open or close:** `F3`, or hold **`RB`** first and then press **`D-pad Left`**. The order matters, so the vehicle radio (`D-pad Left` + `RB`) is never interrupted.
- **Mouse:**
  - Hovering a card previews it, a click keeps it, and a held click combines it.
  - A right click or `Esc` reverts, and `[` / `]` undo and redo.
  - `F3` closes the studio.
- **Controller:**
  - `LB` and `RB` (or `Tab`) highlight a tab, and `A` or `Enter` opens it.
  - On a card with variations, the first `A` opens its strip and the second wears the highlighted variation. On a card without variations, `A` wears it.
  - `B` reverts, and `X` / `Y` undo and redo.
  - Hold `Menu` to Wear, and `LB` + `D-pad Down` closes the studio.
- **Animation wheel (optional):** set `anim_wheel_mode = standalone` in `villain-wear-render.txt`. The default chord is `LB` + `D-pad Up`: hold the first button, then press the second.

## Optional NSFWear add-on
- Get it from **[NSFWear](https://github.com/Villain-GH/NSFWear)**. `villain-wear.dll` loads `nsfwear.dll` when it sits beside it in `mods\`. It adds the NSFW tab, bare body layers, presets, strip rules, an adult gate and adult animations.
- **To stay 100% SFW:** delete `nsfwear.dll` from `mods\`.
- The GPU texture customizers (areola and vulva) need PengVIn's D3D12 texture hook, so they are off on Windows.

## Troubleshooting
- **Windows Defender or SmartScreen blocks the DLL:** add your `mods\` folder to the Windows Security exclusions. Before extracting, right-click the zip, choose **Properties** and tick **Unblock**. You can check the hashes against `SHA256SUMS.txt`.
- **Something doesn't work:** run **`diagnose.bat`** in `mods\`. It writes `villain-wear-diag.txt` with hashes, the Zone.Identifier check, sibling mods and VISE, your config and the end of `villain-wear.log`. Post that file in Discord.
- **Fursuits look like the stock male fit:** check that `villain-wear-meshpatch-fur\index.tsv` is in `mods\`. `villain-wear.log` lists what it loaded at start (`mesh_patch: ... patch(es) indexed`).

## Self-contained
All item catalogs, wear styles, fur palettes, the story cast, animations and the 1.0.2.1 native table are built into `villain-wear.dll`, so you don't need VISE or catalog files. The only extras are the fursuit fit folder that ships with it and the optional card pictures.

## Also on Linux
On Linux, Villain Wear is built into PengVIn as the `villain-wear` mod. To get the newest version before PengVIn ships it, download `Villain-Wear-v<version>-PengVIn.tar.gz` from the **[latest release](https://github.com/Villain-GH/Villain-Wear/releases/latest)**, close the title and run `./install.sh` from the extracted folder. Then switch Villain Wear on in the PengVIn Launcher's **Mods** tab. `INSTALL.txt` in the archive has the details.

## Credits
See `NOTICE.md`, `NOTICE-Z-ROX.md` and `SOURCES.md`.
