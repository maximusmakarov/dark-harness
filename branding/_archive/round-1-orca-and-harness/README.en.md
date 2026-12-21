[Русский](README.md) | English

# Dark Harness — logos

Five independent directions: four variants based on the original prompts (01–04) and one independent mark (05) built only from the name **Dark Harness** and the project's purpose.

![Overview sheet: five Dark Harness logo directions](./00-overview.png)

[Overview sheet in SVG](./00-overview.svg)

## Contents

| No. | Direction | Vector | Preview | Best for |
|---|---|---|---|---|
| 01 | Minimal Vector | [SVG](./01-minimal-vector.svg) | [PNG](./01-minimal-vector.png) | website, interface, documentation, light presentations |
| 02 | Esports Cyberpunk | [SVG](./02-esports-cyberpunk.svg) | [PNG](./02-esports-cyberpunk.png) | social media, streams, merch, avatars, dark promo |
| 03 | Dark Emblem | [SVG](./03-dark-emblem.svg) | [PNG](./03-dark-emblem.png) | patches, stickers, coins, posters, limited editions |
| 04 | Flat Icon | [SVG](./04-flat-icon.svg) | [PNG](./04-flat-icon.png) | favicon, avatar, app icon, minimal documentation |
| 05 | Harness Mark — independent concept | [SVG](./05-harness-mark.svg) | [PNG](./05-harness-mark.png) | primary brand mark, GitHub/social preview, website, presentations |

The [`extras/`](./extras) directory also contains standalone icons without captions:

- [`04-app-icon.svg`](./extras/04-app-icon.svg) / [`04-app-icon.png`](./extras/04-app-icon.png) — 1024×1024, transparent corners;
- [`05-harness-icon.svg`](./extras/05-harness-icon.svg) / [`05-harness-icon.png`](./extras/05-harness-icon.png) — 1024×1024, transparent corners.

## What is inside

- All main artworks are **1200×1200**, vector, with no raster images.
- Lettering is converted to outlines: the main SVGs have no `<text>` and do not depend on installed fonts.
- PNGs are ready 1200×1200 previews; icons in `extras/` are 1024×1024 RGBA.
- The SVGs have `title` and `desc`. Colours, shapes and groups are directly editable.
- Existing project icons and files were not changed — everything is in `branding/dark-harness/`.

## 01 · Minimal Vector — "The Hunting Orbit"

A light, clean, scalable mark: a dark-graphite orca holds a neon-blue seal in an open circular orbit. White cutouts (eye patch, belly, mouth opening) act as negative space; blue arcs set the motion.

- Palette: `#0C1624` graphite · `#1BC8F2` neon blue · `#DDEFF7` light outline · `#FFFFFF` background.
- Typography: dense geometric grotesk, uppercase, blue hyphen.
- Avoid: dark or busy backgrounds without a light backing and sizes below roughly 160 px.

## 02 · Esports Cyberpunk — "Steel Predator"

An angular orca with metal facets, a thick light outline and neon rim lighting. The background is a dark techno plate with a grid, targeting arcs and diagonal cuts; accents are cyan and magenta. The wordmark is a heavy oblique grotesk with glitch offset.

- Palette: `#030710` background · `#0B2031` plate · `#00E8FF` cyan · `#FF2F87` magenta · `#ECFCFF` light · `#385A76` metal.
- Reads well on dark themes; convert separately to CMYK for print.
- Avoid: tiny favicons and strict corporate documentation.

## 03 · Dark Emblem — "The Hunting Seal"

A round gothic badge: an engraved orca before a full moon, waves, rays and ornament. Only black and bone; hatching imitates woodcut engraving and tattoo art. Lettering follows the arc: `DARK HARNESS` on top and `LOCAL AGENT RUNTIME • RUST` below.

- Palette: `#0A0907` ink · `#E8DFC9` bone · `#F4EEDD` light bone · `#A99F87` hatching.
- Works best as a physical mark: patch, metal emblem, embossing, poster.
- At small sizes (< 96 px) it loses detail — use 04 or 05.

## 04 · Flat Icon — "Flat Icon"

A strict two-colour mark: a white orca holding a seal on a black rounded square, two orbit arcs and dots. Below is the lowercase `dark-harness` wordmark in a heavy grotesk. No gradients, textures or grey tones.

- Palette: `#08090C` and `#FFFFFF`.
- [extras/04-app-icon.svg](./extras/04-app-icon.svg) and [extras/04-app-icon.png](./extras/04-app-icon.png) contain only the square without the caption — the app-icon version.
- This is the most practical option for favicons, avatars and small sizes.

## 05 · Harness Mark — independent concept

A separate logo that does not use the original prompts, an orca or a seal. It is built from the project's name and purpose: an **H** made of two vertical straps, with an orange cross-strap passing over the left one and under the right one (so the letter looks woven), plus seam notches and a buckle slot. Orange rhymes with Rust and adds a warm accent to the near-black field; bone echoes the "dark" theme. The type pairing is an editorial serif `DARK HARNESS` with a technical grotesk caption.

- Palette: `#0B0D0F` near-black · `#F1ECE2` bone · `#F15A2B` rust orange · `#7A858E` steel.
- The caption includes the real repository URL: `github.com/maximusmakarov/dark-harness`.
- The idea: a harness holds and directs force; H reads both as an initial and as woven straps.
- [extras/05-harness-icon.svg](./extras/05-harness-icon.svg) and [extras/05-harness-icon.png](./extras/05-harness-icon.png) contain the mark without the caption for avatars and icons.

## Quick pick

- **Need one primary project mark** → 05 (name, character, scalability).
- **Light website or documentation** → 01.
- **Dark dev tool / social media / esports** → 02.
- **Printed merch and emblem** → 03.
- **Icon, favicon, minimal avatar** → 04.

## Verification

- SVGs were parsed with an XML parser and rendered through `resvg`; PNGs match the source dimensions.
- The main SVGs contain no `<text>` and no external images; the overview sheet intentionally embeds five SVGs as data URIs.
- Extra icons are transparent outside the rounded square (RGBA).
