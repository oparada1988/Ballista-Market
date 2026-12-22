# Ballista Icon Pack Template (Zero Code Required)

Ballista supports two types of Icon Packs in the **Icons & Wallpapers** Store category:

1. **Global Icon Packs (`"scope": "global"`)** — Browsable on every key, dial, folder, launcher, and multi-action inside Ballista's Icon Picker.
2. **Plugin-Exclusive Icon Packs (`"scope": "plugin"`, `"target_plugin": "com_oparada_BallistaOBS"`)** — Shown in a dedicated plugin tab inside the Icon Picker AND selectable as a live whole-plugin theme (automatically swapping live action states like Live/Offline, Recording/Standby, Muted/Unmuted, Program/Preview).

## Recommended Asset Specs
- **Dimensions**: `144×144` or `256×256` PNG / SVG / WebP (transparent or full-bleed rounded tile).
- **Animated Icons**: Use **32-bit Lossless Animated `.webp`** (or `.apng`) for silky-smooth neon glows with zero 256-color GIF banding. Variable per-frame delays (e.g. `2800ms` calm hold + `70ms` burst frames) are natively honored with zero idle USB traffic. `.gif` is also supported.
- **Release ZIP Structure**:
  ```text
  MyIconPack-v1.0.0.zip
  ├── pack.json
  ├── assets/
  │   ├── icon.png         (256x256 Store card icon)
  │   └── thumbnail.png    (640x360 Store banner)
  └── icons/
      └── *.png / *.webp / *.svg / *.gif
  ```
