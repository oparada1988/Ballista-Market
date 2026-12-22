# Ballista Icon Pack Template (Zero Code Required)

Ballista supports two types of Icon Packs in the **Icons & Wallpapers** Store category:

1. **Global Icon Packs (`"scope": "global"`)** — Browsable and searchable on every key, dial, folder, launcher, multi-action, and plugin key inside Ballista's Icon Picker (**Appearance → Browse Icon… → Global Packs**).
2. **Plugin-Exclusive Icon Themes (`"scope": "plugin"`, `"target_plugin": "com_oparada_BallistaOBS"`)** — Shown in a dedicated plugin tab inside the Icon Picker AND selectable as a live whole-plugin theme (automatically swapping live action states, framing Live Stats & Stream Deck + Dials via `theme_style`, and supporting per-slot **Theme Color** overrides).
   - Reference repos: **[OBS Twitch Broadcast](https://github.com/oparada1988/OBS-Twitch-Icons)** · **[OBS Cyberpunk Netrunner](https://github.com/oparada1988/OBS-Cyberpunk-Icons)**

## Recommended Asset Specs
- **Icon Dimensions**: `144×144` or `256×256` PNG / SVG / WebP (transparent or full-bleed rounded tile).
- **Animated Icons**: Use **32-bit Lossless Animated `.webp`** (or `.apng`) for silky-smooth neon glows with zero 256-color GIF banding. Variable per-frame delays (e.g. `2800ms` calm hold + `70ms` burst frames) are natively honored with zero idle USB traffic. `.gif` is also supported.
- **Storefront Artwork**:
  - `assets/icon.png` — **`512×512`** PNG (e.g. 2×2 mini-deck emblem)
  - `assets/thumbnail.png` — **`1168×420`** PNG (`~2.78:1` Store Hero Banner)
  - `store/screenshots/01-showcase.png` — **`1920×1080`** PNG (`16:9`)
- **Release ZIP Structure**:
  ```text
  MyIconPack-v1.0.0.zip
  ├── pack.json
  ├── LICENSE
  ├── README.md
  ├── assets/
  │   ├── icon.png         (512x512 Store card icon)
  │   └── thumbnail.png    (1168x420 Store hero banner)
  └── icons/
      └── *.png / *.webp / *.svg / *.gif
  ```

For the full creator walkthrough (including Global vs Plugin-Exclusive `plugin.json` entries, `theme_style`, and OBS slot mappings), see **[`docs/ICONS_AND_WALLPAPERS.md`](../../docs/ICONS_AND_WALLPAPERS.md)**.
