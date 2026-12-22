# Creating Icon Packs & Wallpaper Packs (Zero Code Required)

Ballista Store's **Icons & Wallpapers** category supports three creator-friendly, zero-code asset pack formats:

1. **Global Icon Packs** (`"runtime": "icon_pack"`, `"icon_scope": "global"`) — Browsable on **every** key, dial, folder, launcher, multi-action, and plugin key inside Ballista's Icon Picker (alongside *Browse Local Icons…*).
2. **Plugin-Exclusive Icon Themes** (`"runtime": "icon_pack"`, `"icon_scope": "plugin"`) — Dedicated live icon themes targeted to a specific plugin (such as **OBS Studio**), supporting 1-click whole-plugin theming, automatic state switching (Live/Offline, Record/Standby, Program/Preview, Muted/Unmuted), themed Live Stats & Stream Deck + dials via `theme_style`, and per-slot **Theme Color** recoloring in Ballista's Appearance tab.
3. **Static & Animated Wallpaper Packs** (`"runtime": "wallpaper_pack"`) — HD static (`.png`, `.jpg`, `.webp`) and animated (`.webp`, `.apng`, `.gif`) wallpapers for **Full Deck**, **Keys Only**, or **Touch Strip Only** (`Stream Deck +` & `Stream Deck + XL`).

---

## Official Reference Packs

- **Plugin-Exclusive Icon Theme (Glass + Animated Live/Rec):** **[OBS Twitch Broadcast (`OBS-Twitch-Icons`)](https://github.com/oparada1988/OBS-Twitch-Icons)** — 33 state-mapped OBS icons, `theme_style` for glass Live Stats & Dials, and 32-bit lossless animated `.webp` Stream LIVE & Record REC icons.
- **Plugin-Exclusive Icon Theme (HUD + Burst-Glitch FX):** **[OBS Cyberpunk Netrunner (`OBS-Cyberpunk-Icons`)](https://github.com/oparada1988/OBS-Cyberpunk-Icons)** — 33 chamfered tactical HUD icons with calm standby PNGs + staggered periodic variable-delay animated `.webp` VHS burst-glitch active states (keeping USB HID traffic `<8%` so 30 FPS dials stay smooth).
- **Touch Strip-Only Wallpaper Pack (Static + Animated):** **[Ballista Touch Strip Wallpapers (`Ballista-Wallpapers`)](https://github.com/oparada1988/Ballista-Wallpapers)** — 4 crisp native `800×100` static PNGs and 3 zero-jitter 32-bit lossless animated `.webp` backgrounds exclusively for the Stream Deck + / + XL Touch Strip.

---

## Storefront Artwork Specs (All Asset Packs)

| Asset | Repo Path | Required Size & Format | Notes |
| :--- | :--- | :--- | :--- |
| **Pack Icon** | `assets/icon.png` | `512 × 512 px` PNG | Square emblem (e.g., 2×2 mini-deck grid for icon packs, or stacked Touch Strip bars for strip wallpaper packs). |
| **Store Hero Banner** | `assets/thumbnail.png` | `1168 × 420 px` PNG (`~2.78:1`) | Panoramic Spotlight & category card banner. Keep text & icons comfortably inside margins so nothing crops. |
| **Store Screenshots (1–6)** | `store/screenshots/01-*.png` | `1920 × 1080 px` PNG / WebP / GIF | Full-bleed `16:9` previews (e.g., `01-static.png` & `02-animated.png`, or a full icon showcase grid). |

---

## 1. Global Icon Packs (`"icon_scope": "global"`)

Global Icon Packs work like Elgato Stream Deck icon packs — once installed from **Ballista Store → Icons & Wallpapers → Global Icons**, every icon in the pack is immediately searchable and selectable from **Appearance → Browse Icon… → Global Packs** on **any** key or dial (including plugin actions).

### Repository Layout
```text
MyGlobalIconPack/
├── pack.json
├── LICENSE
├── README.md
├── .github/workflows/release.yml
├── assets/
│   ├── icon.png                 # 512×512 PNG
│   └── thumbnail.png            # 1168×420 PNG
├── store/screenshots/
│   └── 01-showcase.png          # 1920×1080 PNG
└── icons/
    ├── play.png                 # 144×144 or 256×256 PNG / SVG / WebP
    ├── pause.png
    ├── mute.png
    └── live.webp                # Optional 32-bit lossless animated WebP
```

### Example `pack.json` (Global Icon Pack)
Copy [`templates/icon-pack/pack.json`](../templates/icon-pack/pack.json) into your repository root:

```json
{
  "id": "com_yourname_MinimalNeonIcons",
  "name": "Minimal Neon Icons",
  "version": "1.0.0",
  "author": "yourname",
  "license": "MIT",
  "type": "icon_pack",
  "scope": "global",
  "target_plugin": null,
  "target_plugin_name": null,
  "animated": true,
  "description": "Crisp minimalist neon icons for media, gaming, apps, productivity, and streaming.",
  "preview": "assets/icon.png",
  "icons": [
    {
      "id": "media_play",
      "name": "Play",
      "file": "icons/play.png",
      "tags": ["media", "music", "playback"],
      "animated": false
    },
    {
      "id": "live_pulse",
      "name": "Live Pulse",
      "file": "icons/live.webp",
      "tags": ["stream", "live", "animated"],
      "animated": true
    }
  ]
}
```

### Example `Ballista-Market` Entry (`plugins/com_yourname_MinimalNeonIcons/plugin.json`)
```json
{
  "id": "com_yourname_MinimalNeonIcons",
  "name": "Minimal Neon Icons",
  "author": "yourname",
  "license": "MIT",
  "version": "1.0.0",
  "runtime": "icon_pack",
  "min_ballista_version": "0.4.3",
  "category": "Icons & Wallpapers",
  "icon_scope": "global",
  "animated": true,
  "tags": ["Icons", "Global", "Neon", "Minimal"],
  "short_description": "120+ crisp global icons for every Stream Deck key, folder, launcher, and plugin action.",
  "description": "A clean global icon library usable across every key, dial, folder, launcher, and plugin in Ballista.\n\nBrowse and search every icon directly inside Appearance → Browse Icon… → Global Packs.",
  "github_url": "https://github.com/yourname/Minimal-Neon-Icons",
  "download_url": "https://github.com/yourname/Minimal-Neon-Icons/releases/download/v1.0.0/Minimal-Neon-Icons-v1.0.0.zip",
  "icon": "https://raw.githubusercontent.com/yourname/Minimal-Neon-Icons/main/assets/icon.png",
  "thumbnail": "https://raw.githubusercontent.com/yourname/Minimal-Neon-Icons/main/assets/thumbnail.png",
  "screenshots": [
    "https://raw.githubusercontent.com/yourname/Minimal-Neon-Icons/main/store/screenshots/01-showcase.png"
  ],
  "surfaces": ["keys", "dials"],
  "compatible_devices": [
    "StreamDeckPlus",
    "StreamDeckPlusXL",
    "StreamDeckXL",
    "StreamDeckMK2",
    "StreamDeckMini",
    "StreamDeckNeo"
  ]
}
```

### Design Tips for Global Icon Packs
- **Resolution**: `144×144` or `256×256` PNG (or crisp vector `.svg`). Avoid upscaling tiny `<96px` icons so previews stay sharp in Ballista's HiDPI Icon Picker.
- **Transparent vs Full-Bleed Tiles**: Transparent-background icons let users customize **Button Color** in Ballista's Appearance tab; full-bleed rounded glass/HUD tiles deliver a cohesive visual set out of the box.
- **Rich Search Tags**: Add clear `tags` (`"audio"`, `"mic"`, `"discord"`, `"gaming"`, `"browser"`, `"folder"`, `"arrow"`, etc.) so users can instantly filter large icon packs by keyword.
- **Animated Icons**: Prefer **32-bit Lossless Animated `.webp`** (or `.apng`) over `.gif` to eliminate 256-color banding and dithering noise around neon glows.

---

## 2. Plugin-Exclusive Icon Themes (`"icon_scope": "plugin"`)

Plugin-Exclusive Icon Themes target a specific Ballista plugin (such as `com_oparada_BallistaOBS` for **OBS Studio**). When installed, they appear:
- In **Appearance → Browse Icon… → `<Plugin>` Packs** with a **1-click "Apply as Theme"** button (plus per-key individual picking).
- Inside the target plugin's **Plugin Settings → Icon Theme** dropdown (synced two-way with Ballista).

### Required Fields
- In `pack.json`: `"scope": "plugin"`, `"target_plugin": "com_oparada_BallistaOBS"`, `"target_plugin_name": "OBS Studio"`.
- In `plugins/<id>/plugin.json`: `"runtime": "icon_pack"`, `"category": "Icons & Wallpapers"`, `"icon_scope": "plugin"`, `"target_plugin": "com_oparada_BallistaOBS"`, `"target_plugin_name": "OBS Studio"`.

### State Slot Mapping (`"slot"`) — OBS Studio Reference
Map each icon in `pack.json` to its live OBS state slot (leave a clean ~24px bottom label band so live OBS timers & scene names stay legible):

| Action | Idle / Inactive Slot | Active / Live Slot | Extra Slot |
| :--- | :--- | :--- | :--- |
| Stream | `stream.idle` | `stream.live` | — |
| Record | `record.idle` | `record.active` | — |
| Record Pause | `pause.idle` | `pause.active` | — |
| Mic Audio | `mic.unmuted` | `mic.muted` | — |
| Desktop Audio | `audio.unmuted` | `audio.muted` | — |
| Scene Switcher | `scene.idle` | `scene.program` | `scene.preview` |
| Source Visibility | `source.hidden` | `source.visible` | — |
| Replay Buffer | `replay.idle` | `replay.active` | — |
| Chapter Marker | `chapter.idle` | `chapter.active` | — |
| Virtual Camera | `vcam.idle` | `vcam.active` | — |
| Studio & Transition | `studio.idle` | `studio.active` | — |
| Media Source | `media.stopped` | `media.playing` | — |
| Source Filter | `filter.disabled` | `filter.enabled` | — |
| Screenshot | `screenshot.idle` | `screenshot.active` | — |
| Collection / Profile | `collection.idle` | `collection.active` | — |
| Live Stats *(optional fallback)* | `stats.idle` | `stats.active` | — |

### Declarative `theme_style` (Themes Live Stats & Stream Deck + Dials Automatically!)
Include an optional `"theme_style"` block in `pack.json` so plugins like **OBS Studio** automatically frame data-driven **Live Stats** (`Percentage`, `Live Graph`, `Radial Gauge`) and **`200×100` Stream Deck + Dials** (while keeping classic green/amber/red broadcast VU bars!) in your pack's exact visual aesthetic:

```json
"theme_style": {
  "frame": "glass",
  "bg_top": "#1A0F30",
  "bg_bottom": "#0D0818",
  "border": "#9146FF",
  "accent": "#9146FF",
  "accent_secondary": "#C084FC",
  "muted_accent": "#FF3B5C",
  "text_primary": "#F6F5FF",
  "text_secondary": "#B9A8DE",
  "scanlines": false,
  "hud_prefix": ""
}
```
*(Supported `"frame"` values: `"glass"` for translucent rounded glass tiles, or `"cyberpunk_hud"` for chamfered tactical HUD frames with optional `"scanlines": true` and `"hud_prefix": "SYS //"`.)*

### Performance Best Practice for Animated Themes
For themes where many keys are active at once (like **[OBS Cyberpunk Netrunner](https://github.com/oparada1988/OBS-Cyberpunk-Icons)**), use **variable-delay Lossless Animated `.webp`**: keep frame 0 calm for `2500–4100 ms` followed by 3–4 short `50–70 ms` effect frames. Ballista & `OBS-Ballista` emit **zero USB frames during calm holds**, keeping hardware bandwidth under `8%` even with four 30 FPS VU dials running!

---

## 3. Wallpaper Packs (`"runtime": "wallpaper_pack"`)

Wallpaper Packs deliver static (`.png`, `.jpg`, `.webp`) and animated (`.webp`, `.apng`, `.gif`) backgrounds directly into **Ballista's Wallpaper Picker** (opened via **Page Settings → Choose Wallpaper…** or **Touch Strip → Browse Wallpaper…**).

### Wallpaper Targets (`"target"` / `"wallpaper_targets"`)
| Target Value | Intended Surface | Recommended Resolution |
| :--- | :--- | :--- |
| `"full_deck"` | Full Stream Deck (keys + touchscreen strip) | `1200×720` or `1920×1080` |
| `"keys_only"` | Button grid only | `1200×600` or `960×480` |
| `"touch_strip"` | Stream Deck + (`800×100`) & + XL (`1200×100`) Touch Strip **only** | **`800×100`** (`8:1` native) or **`1200×100`** (`12:1`) |

> **Touch Strip-Only Packs:** If your pack contains **only** Touch Strip wallpapers (like **[Ballista Touch Strip Wallpapers](https://github.com/oparada1988/Ballista-Wallpapers)**), set `"wallpaper_targets": ["touch_strip"]`, `"surfaces": ["touch_strip"]`, and `"compatible_devices": ["StreamDeckPlus", "StreamDeckPlusXL"]` in `plugin.json`. Ballista Store will automatically display a **"Touch Strip Only"** badge on the detail page!

### Thumbnail & Animation Best Practices
- **Full Native Thumbnails**: For every animated `.webp` wallpaper, include a crisp **full-resolution static PNG `"thumbnail"`** (e.g. `800×100` for Touch Strip, `640×360` for Full Deck — avoid tiny `<400px` thumbnails) so Ballista's Wallpaper Picker renders razor-sharp previews instantaneously.
- **Animation Frame Cap**: Keep animated wallpapers to **≤ 240 frames** (`MAX_ANIM_FRAMES = 240` in Ballista) so loops connect seamlessly with zero truncation.
- **Zero-Jitter Smooth Motion**: Prefer **32-bit Lossless Animated `.webp`** (`VP8L`) at `12–15 FPS` over lossy WebP or `.gif` to prevent macroblock shimmer and 256-color dithering on dark/gradient backgrounds.

### Repository Layout & GitHub Actions Release Workflow
```text
MyWallpaperPack/
├── pack.json
├── LICENSE
├── README.md
├── .github/workflows/release.yml
├── assets/
│   ├── icon.png                 # 512×512 PNG
│   └── thumbnail.png            # 1168×420 PNG
├── store/screenshots/
│   ├── 01-static.png            # 1920×1080 PNG
│   └── 02-animated.png          # 1920×1080 PNG
├── thumbnails/                  # Crisp static PNG preview for every wallpaper
│   └── *.png
└── wallpapers/
    └── *.png / *.webp / *.apng / *.gif
```

Drop this minimal `.github/workflows/release.yml` into any Icon Pack or Wallpaper Pack repo so tagging `v1.0.0` automatically publishes the release `.zip`:

```yaml
name: Release Asset Pack
on:
  push:
    tags: ['v*']
permissions:
  contents: write
jobs:
  package:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: Package Release ZIP
        run: |
          TAG="${GITHUB_REF_NAME}"
          REPO_NAME="${GITHUB_REPOSITORY#*/}"
          ZIP_NAME="${REPO_NAME}-${TAG}.zip"
          # For icon packs use: pack.json icons assets README.md LICENSE
          # For wallpaper packs use: pack.json wallpapers thumbnails assets README.md LICENSE
          zip -r "${ZIP_NAME}" pack.json icons assets README.md LICENSE
          echo "ZIP_NAME=${ZIP_NAME}" >> "$GITHUB_ENV"
      - name: Create GitHub Release
        uses: softprops/action-gh-release@v2
        with:
          files: ${{ env.ZIP_NAME }}
          generate_release_notes: true
```

---

## Submitting to Ballista Market

1. Push your pack repo and tag a release (`git tag v1.0.0 && git push origin v1.0.0`).
2. Fork `Ballista-Market` and create `plugins/<your_pack_id>/plugin.json` using `"category": "Icons & Wallpapers"` and `"runtime": "icon_pack"` or `"wallpaper_pack"`.
3. Validate locally:
   ```bash
   python3 scripts/validate.py
   ```
4. Open a Pull Request — once merged, your pack automatically goes live in **Ballista Store → Icons & Wallpapers**!
