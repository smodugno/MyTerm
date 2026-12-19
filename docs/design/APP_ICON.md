# App icon

The MyTerm icon, "Trail": on a dark glass tile, a white `>` chevron and a blue cursor bar `_` whose end trails into a
thin path that climbs to a small remote node (a ring). The prompt says "terminal"; the trail says "to a remote host".
It is drawn on Apple's icon grid so that it sits in the macOS Dock like a native utility. This page records what Apple asks for, what
was measured on a real system, what is shipped, how to rebuild it and how to replace the design.

![The flattened Mac icon](../../packaging/icon/png/mac-1024.png)

## Goal

The owner's requirement: the icon must look natural in the macOS Dock next to Apple's own apps, not like a visitor.
That rules out custom silhouettes, full-bleed squares, badges, neon colours and flat clip-art. What is left is
deliberately plain: Apple's shape and margins, a soft top-down gradient, one glyph with one accent colour, the system's
own lighting.

The owner picked Trail from four dark-glass variants (trail, two panes, arc, node), which came out of six earlier
concepts; the first shipped draft (white `>_` on a blue tile) is replaced by it.

## Design

| Part | Choice | Why |
|---|---|---|
| Mark | `>` chevron (white, 92 units wide, round caps and join) + cursor pill `_` (156 x 92) that runs into a 26-wide trail, bends (radius 96) and climbs into a ring (radii 73 and 39) | The app's `>_` mark plus the one thing a remote workstation adds: a path from your prompt to another host. Reads as "terminal" first at every size. |
| Background | Graphite glass, `#30333F` at the top to `#0D0E12` at the bottom | Dark like the neighbours it belongs with (Terminal, iTerm2, Ghostty), set apart from them by the blue accent and the trail. |
| Accent | One colour family only: the app's blue, `#B3C3FF` to `#6F8BFF` top to bottom across cursor, trail and node (`#8FA6FF` solid in the hinted sizes) | One accent keeps it calm in a Dock full of colour. |
| Glow | One restrained radial pool of `#5673FF` (50 % at the centre, gone by 440 units) under the cursor and trail; dropped from the hinted 16-32 px drawings, where it only blurs into a halo | Gives the glass depth without a second colour or a neon look. |
| Glyph size | 572 x 410 units, inside the middle 60 % | About the share Mail's envelope and App Store's "A" take. |
| Depth | On macOS 26 the system adds the glass edge, highlight and shadows (chevron: neutral shadow; accent: shadow in its own colour). In the flattened icon render.py adds a faint sheen, a top edge light and a soft black glyph shadow | Apple: "let the system handle blurring and other visual effects". |
| Dark appearance | The same drawing on a deeper graphite (`#262833` to `#09090C`) | Apple: keep the features, make it more subdued. The default is already dark, so dark only deepens it. |
| Tinted / clear | Nothing custom: the system derives them from the white chevron and the blue accent | Checked with Apple's `ictool` (see "Verified"). |
| Small sizes | Redrawn on the pixel grid: chevron, blue cursor bar and a blue dot for the node; the trail drops out | A 1-2 px curve only blurs at 16 and 32 px. |

The three earlier drafts in `docs/design/logo/` (split panes, crossed chevrons, hop chain) were not used.

Every shape in the layers is a filled outline: no strokes, no text. An earlier render of this design from stroked
paths showed two artifacts in Apple's glass renderer (a thin vertical line beside the chevron and a chord across the
curved link); outlining the strokes removed both. The cursor, trail and ring are one outline (the ring's hole a
second sub-path), so nothing overlaps.

## What Apple asks for (researched 2026-12-02)

Sources: Human Interface Guidelines, "App icons" (change log to 2026-10-28); "Creating your app icon using Icon
Composer" (Xcode documentation); WWDC25 sessions 220 and 361.

- **Canvas**: 1024 x 1024 px for iOS, iPadOS and macOS. Layers are **square and unmasked**; the system applies the
  rounded shape. Pre-masked layers make edges jagged and break the specular highlight.
- **Layers**: one background plus one or more foreground layers. Background should be a solid colour or gradient set
  in Icon Composer, not an imported image. Foreground layers: clearly defined edges, vector (SVG), text converted to
  outlines, no baked shadows, blurs, bevels or highlights. At most four groups.
- **Liquid Glass**: specular highlight, blur, translucency, shadow (and refraction from macOS 27) are set per group in
  Icon Composer and drawn by the system, differently per OS version.
- **Appearances**: default, dark, clear light, clear dark, tinted light, tinted dark. Icon Composer annotates
  default, dark and mono; the system derives clear and tinted from mono. Keep the same features in every appearance.
- **Simplicity**: one idea, few shapes, a simple background; avoid thin lines and sharp corners; no photos, no UI
  replicas, text only if it is the brand.
- **Format**: a layered Icon Composer file (`.icon`) is preferred. A plain bitmap still works: the system tries to
  split it into two layers itself. Xcode's `actool` compiles the `.icon` into `Assets.car` and also emits a flattened
  `.icns` for older systems.
- **The `.icon` format** is a folder: `icon.json` plus `Assets/`. Apple does not publish the JSON schema; the keys
  used here were taken from documents saved by Icon Composer and checked by loading the result in Apple's tools.

Terminal-app icons considered (only Terminal's was inspected on this machine; the others are described as commonly
shipped, from memory): Terminal (black tile, small white prompt top-left, as a window), iTerm2 (black tile,
green `$` prompt), Ghostty (dark tile, blue ghost holding a prompt), Warp (dark tile, abstract mark), WezTerm (dark
tile, letters). What the good ones share: one glyph, high contrast, no text beyond the prompt, nothing that depends
on fine detail.

## What was measured on a real system (macOS 26.6.2, Xcode's Icon Composer 1.2)

These numbers come from reading pixels, not from documentation.

| Fact | Measurement |
|---|---|
| Body on the canvas | System icons (Terminal, Finder, Mail) drawn at 1024 px: body 824 x 824 at (100, 100). Same margins as the macOS 11-15 template. |
| Shape on macOS 26 | Rounder than before: the body's corner starts 62 px in along the diagonal, against 54 px for the macOS 11-15 shape (continuous corner, radius 185.4 on the 824 body). |
| Shadow before 26 | Fitted to the system's own pre-26 `Terminal.icns`: about 10 px down, Gaussian sigma 16, black at 20 %. |
| Small sizes before 26 | Apple did not scale the template: `Terminal.icns` at 16 px has a 12 px body with 2 px margins. |
| A `.icns`-only app on macOS 26 | At large sizes the system re-masks a correctly shaped icon into the new shape and adds a glass edge. **At 16 and 32 px it puts the icon on a grey plate, shrunk** (it does this even to Apple's own old `Terminal.icns` at 16 px). |
| `Assets.car` + `CFBundleIconName` on macOS 26 | Drawn as a native layered icon at every size, no grey plate. |

The consequence: **on macOS 26 the bundle needs `Assets.car`**; the `.icns` alone is only correct before 26.

## What is shipped

Everything is generated from `packaging/icon/src/` by `packaging/icon/build.sh` and committed, so release builds need
no design tools.

| File | Use |
|---|---|
| `packaging/icon/src/background.svg`, `background-dark.svg` | Full-bleed graphite gradient (default, dark). |
| `packaging/icon/src/glow.svg` | The blue glow on a transparent canvas (ships in the `.icon` as `glow.png`). |
| `packaging/icon/src/chevron.svg` | The white `>`, one filled outline. |
| `packaging/icon/src/accent.svg` | Cursor, trail and node in the accent gradient, one filled outline. |
| `packaging/icon/src/highlight.svg` | Top sheen, flattened icon only. |
| `packaging/icon/src/glyph-grid12.svg`, `glyph-grid14.svg`, `glyph-grid26.svg` | Chevron, cursor bar and node dot redrawn on a pixel grid for a 12, 14 and 26 px body (small raster sizes). |
| `packaging/icon/macos/AppIcon.icon/` | The layered Icon Composer document: gradient fill (default and dark) and three groups: Prompt (`chevron.svg`, glass), Trail (`accent.svg`, glass, shadow in its own colour), Glow (`glow.png`, not glass). Opens in Icon Composer. |
| `packaging/icon/macos/Assets.car` | `AppIcon.icon` compiled by `actool`. **macOS 26 and later.** About 2.2 MB (the glow bitmap is most of the growth). |
| `packaging/icon/macos/AppIcon.icns` | The flattened icon. **macOS before 26.** |
| `packaging/icon/png/mac-1024.png`, `mac-dark-1024.png` | The flattened Mac icon as PNG (README, store listings). |
| `packaging/icon/png/tile-<n>.png` | The tile without margin art or shadow, for Windows, the web and the MSIX logos (`scripts/website/icons.py` reads them). |
| `packaging/windows/MyTerm.ico` | 16, 20, 24, 32, 40, 48, 64, 128, 256 px. |
| `website/favicon.ico` (16/32/48), `favicon.svg`, `apple-touch-icon.png` (180, full-bleed square) | Browser tab and iOS home screen. |

### Putting it in the macOS bundle

Copy both files into `MyTerm.app/Contents/Resources/` and set both keys in `Info.plist`:

```xml
<key>CFBundleIconFile</key><string>AppIcon</string>
<key>CFBundleIconName</key><string>AppIcon</string>
```

`CFBundleIconName` makes macOS 26 read the layered icon from `Assets.car`; `CFBundleIconFile` is what older systems
read. The names must stay `AppIcon` (it is the name compiled into `Assets.car`).

### Sizes of the flattened icon

`AppIcon.icns` holds 16, 32, 128, 256 and 512 pt at 1x and 2x (ten images, up to 1024 px).

| Image | Body | Glyph master |
|---|---|---|
| 16 px (`icon_16x16`) | 12 px at (2, 2) | `glyph-grid12.svg` |
| 32 px (`icon_16x16@2x`) | 24 px at (4, 4) | `glyph-grid12.svg` |
| 32 px (`icon_32x32`) | 26 px at (3, 3) | `glyph-grid26.svg` |
| 64 px (`icon_32x32@2x`) | 52 px at (6, 6) | `glyph-grid26.svg` |
| 128 px and up | 824/1024 of the canvas, 100/1024 margin | `chevron.svg` + `accent.svg`, with the glow |

The hinted sizes are composed at 8x and box-filtered, so the body's edges, the cursor bar and the node dot land
exactly on pixel boundaries (cursor 3 x 2 px and dot 2 x 2 px at 16 px; 6 x 3 and 3 x 3 at 32 px). They carry no
glow and no trail. Windows and web tiles have no grid to follow; they keep a one-sixteenth margin (a 14 px body at 16 px)
and use `glyph-grid14.svg` up to 32 px.

## Rebuilding

```sh
packaging/icon/build.sh
```

- Needs Python 3 with Pillow, and an SVG rasteriser: `rsvg-convert` on PATH, or the CairoSVG package (which needs
  libcairo, for example Homebrew's). If the Python at hand lacks them, the script creates a private venv under
  `$MyTerm_ICON_VENV` (default `$TMPDIR/MyTerm-icon-venv`) and installs Pillow and CairoSVG there. Nothing is
  installed system-wide.
- `AppIcon.icns` needs `iconutil` (macOS). `Assets.car` needs `actool` from Xcode 26 or later. Without them the script
  says so and leaves the committed file in place.
- The PNG bytes can differ between Pillow or Cairo versions, so nothing in CI compares them; review the images.
- To look at the layered icon the way Apple draws it:
  `"/Applications/Xcode.app/Contents/Applications/Icon Composer.app/Contents/Executables/ictool" packaging/icon/macos/AppIcon.icon --export-image --output-file out.png --platform macOS --rendition Default --width 1024 --height 1024 --scale 1`
  (renditions: `Default`, `Dark`, `TintedLight`, `TintedDark`, `ClearLight`, `ClearDark`).

## Swapping the design

- **Colour**: edit the two stops in `src/background.svg` (and `background-dark.svg`), and the same colours in
  `macos/AppIcon.icon/icon.json` (`fill-specializations`, components 0 to 1); the accent is the gradient in
  `src/accent.svg` and the fill of the `glyph-grid*.svg` cursor and dot; the glow is `src/glow.svg`. Run `build.sh`.
- **Glyph**: replace the paths in `src/chevron.svg` and `src/accent.svg` (1024 canvas, filled outlines only, no
  strokes or text, no overlapping sub-paths, keep it inside the middle 60 %), and redraw the three `glyph-grid*.svg`
  files on their pixel grids. `build.sh` copies both layers and the rendered glow into the `.icon`.
- **Liquid Glass settings** (shadow, translucency, specular): open `macos/AppIcon.icon` in Icon Composer, adjust,
  save, run `build.sh` to recompile `Assets.car`. If you edit `icon.json` by hand: Icon Composer 1.2 refused the
  document ("not in the correct format") when it carried `"color-space-for-untagged-svg-colors": "srgb"`; leave that
  key out.
- **Shape or margins**: do not change them. They are Apple's, in `render.py` (`BODY`, `CORNER`, `MAC_HINTS`).

## Verified, and not

Verified on the development Mac (macOS 26.6.2, Apple silicon):

- `AppIcon.icon` loads in Apple's `ictool` and renders all six appearances at 1024, 128, 32 and 16 px with no stray
  lines or chords (2026-12-03, after outlining every stroke); `actool` compiles it.
- The flattened icon's hinted 16 and 32 px drawings were inspected magnified: cursor bar and node dot on whole pixels.
- A test bundle with `Assets.car` + `AppIcon.icns` + both plist keys is drawn by the system (`NSWorkspace` icon) as a
  native layered icon at 16, 32, 64, 128, 256 and 1024 px, with the same body box and corner as Terminal, Finder and Mail.
- A test bundle with only `AppIcon.icns` is re-masked correctly at large sizes and put on a grey plate at 16 and 32 px
  (the reason `Assets.car` is shipped).
- The `ictool` default and dark renders were compared with the real Finder, Terminal and System Settings icons at
  Dock size on light and dark backgrounds.
- `scripts/release/msix_assets.py` writes its 40 images from the new tiles.

Not verified:

- The real `MyTerm.app` in the real Dock, Finder, Launchpad and the app switcher (the bundle is wired up separately).
- Any macOS before 26: the flattened icon follows the measured template but was not seen on such a system.
- The clear and tinted appearances on a real desktop (only `ictool` renders).
- On macOS 26 the system draws the layered icon at 16 and 32 px from the full drawing (the hinted drawings are only in
  the `.icns`); there the trail is a soft blur. Icon Composer has no per-size layers for macOS.
- Windows: the `.ico` in Explorer, the taskbar and Add/Remove Programs at 100 to 200 % scaling; the MSIX logos in
  the Start menu.
- Browsers: the favicon in a real tab; `apple-touch-icon.png` on an iOS home screen.
- Display P3: all colours are sRGB.
