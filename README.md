# Villain Wear + NSFWear — Windows Drop-In Plugin

An open-source, anywhere-accessible Create-A-Character wardrobe, appearance, and studio overlay (**`villain-wear.dll`** drop-in plugin) for **VODKA, Tequila, LARP, and Jaxe** on Windows — zero `winmm.dll` conflicts with other modloaders or ASI loaders.

**Download:** Grab `Vodka-Villain-Wear-v<version>.zip` from **[Latest Release](https://github.com/Villain-GH/Vodka-Villain-Wear/releases/latest)**.

| Body Sliders | Hair & Styling | Fur & Masks |
| :---: | :---: | :---: |
| ![Body Sliders Demo](demos/demo-body-sliders.gif) | ![Hair & Eyes Demo](demos/demo-hair-and-eyes.gif) | ![Fur & Masks Demo](demos/demo-fur-and-masks.gif) |

**Author:** Villain ([Villain-GH](https://github.com/Villain-GH))  
**License:** GNU General Public License v3.0 or later (`GPL-3.0-or-later`)

## Quick Install (VODKA / Tequila / LARP / Jaxe)
1. Extract this archive anywhere.
2. Run **`install.bat`** and point it to your launcher's **`mods`** folder (or `bin` folder — `install.bat` automatically targets `mods\`) — **or** drop `villain-wear.dll`, `villain-wear-render.txt`, and `download-assets.bat` directly into `mods\`.
   - *Upgrading from an older `winmm.dll` Villain Wear install?* Delete your old Villain Wear `winmm.dll` from `bin\` so Villain Wear does not load twice.
   - *Using an older runner without a `mods\` auto-loader?* Rename `villain-wear.dll` to `winmm.dll` in `bin\` (or `villain-wear.asi` in your ASI loader's `plugins\` folder).
3. Run **`download-assets.bat`** (or let `install.bat` run it) to download and verify the `villain-wear-assets` pack (`villain-wear-meshpatch/`, `villain-wear-styles.tsv`, and `villain-wear-captures-cutout/` — 6,805 SFW card captures) from GitHub.
4. Launch the game and press **`F3`** or hold **`RB` then press `D-pad Left`** to open/close Villain Wear.

## Optional NSFWear Add-on
- `nsfwear.dll` is loaded automatically by `villain-wear.dll` when present beside it in `mods\` (unlocks the NSFW tab, 27 bare body layers, 2 presets, strip rules, adult gate, adult animations, and vulva material fix).
- **To disable NSFW and stay 100% SFW:** simply delete `nsfwear.dll` from your `mods\` folder.
- *Note:* GPU BC7 UV texture shaders (Areola / Vulva customizers and eye iris tint) require PengVIn's D3D12 texture hook and are automatically disabled on Windows/Vodka.

## Controls
- **Open / Close Studio:** `F3` or hold **`RB`** first, then press **`D-pad Left`** (order-sensitive so vehicle radio controls `D-pad Left` + `RB` are never interrupted).
- **Animation Wheel (optional):** Set `anim_wheel_mode = standalone` in `villain-wear-render.txt`. Default `LB + D-pad Up` (or any custom `anim_wheel_pad` chord) requires the first listed button held before the remaining button(s).

## Troubleshooting & Diagnostics
- **Windows Defender / SmartScreen blocks `villain-wear.dll`:** Add your launcher `mods\` folder to Windows Security Exclusions and right-click the `.zip` (before extracting) or `villain-wear.dll` → **Properties → Unblock**. Verify hashes against `SHA256SUMS.txt`.
- **Mod not working / need support:** Run **`diagnose.bat`** in your `mods\` folder — it generates `villain-wear-diag.txt` (hashes, Zone.Identifier check, sibling mods/VISE check, config, and `villain-wear.log` tail) ready to upload in Discord.

## Self-Contained
All item catalogs, fur palettes, story cast, animations, and the 1.0.2.1 native table are embedded inside `villain-wear.dll` — no VISE or external catalog files are required.

## Credits
See `NOTICE.md`, `NOTICE-Z-ROX.md`, and `SOURCES.md`.
