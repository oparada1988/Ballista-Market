# Ballista Wallpaper Pack Template (Zero Code Required)

Publish static (`.png`, `.jpg`, `.webp`) and animated (`.webp`, `.apng`, `.gif`) Stream Deck wallpaper packs directly to **Ballista Store → Icons & Wallpapers → Wallpapers**.

- Reference repo: **[Ballista Touch Strip Wallpapers (`Ballista-Wallpapers`)](https://github.com/oparada1988/Ballista-Wallpapers)** (Touch Strip-only static PNG + lossless animated `.webp` pack).

## Supported Targets (`"target"` / `"wallpaper_targets"`)
- `"full_deck"` — Spans keys + touchscreen strip (recommended `1200×720` or `1920×1080`)
- `"keys_only"` — Button grid only (recommended `1200×600` or `960×480`)
- `"touch_strip"` — Panoramic touchscreen strip (`800×100` for Stream Deck +, `1200×100` for Stream Deck + XL; packs listing only `["touch_strip"]` automatically show a **Touch Strip Only** badge in Ballista Store!)

## Tips & Storefront Specs
- **Animated Format**: Prefer **32-bit Lossless Animated `.webp`** (≤ 240 frames) or **`.apng`** over `.gif` for smooth gradients and zero macroblock/palette shimmer.
- **Sharp Picker Thumbnails**: Include a crisp full-resolution static PNG `"thumbnail"` (`800×100` for Touch Strip, `640×360` for Full Deck) for every animated wallpaper so Ballista's Wallpaper Picker loads razor-sharp previews instantaneously.
- **Storefront Artwork**: `assets/icon.png` (`512×512`), `assets/thumbnail.png` (`1168×420`), and `store/screenshots/01-static.png` / `02-animated.png` (`1920×1080`).

For the full creator walkthrough and automated GitHub Actions release workflow, see **[`docs/ICONS_AND_WALLPAPERS.md`](../../docs/ICONS_AND_WALLPAPERS.md)**.
