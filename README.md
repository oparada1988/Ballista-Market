<p align="center">
  <img src="assets/ballista-market-icon.png" alt="Ballista Market Icon" width="128" height="128" />
</p>

<h1 align="center">Ballista Market</h1>

The official community plugin catalog for **[Ballista](https://github.com/oparada1988/Ballista)** — a fast, native Linux controller for Elgato Stream Deck hardware.

Ballista Market supports four catalog runtimes, clearly badged in the Store UI:
- **`ballista` (Ballista Native):** First-class native Rust plugins running directly as isolated out-of-process binaries with zero Python runtime overhead (full keys, rotary dials, `200×100` per-dial touchscreen cards, full-width panoramic Touch Strip dashboards, live plugin-exclusive icon theming, and 30 FPS zero-disk `SetFrame` animations).
- **`streamcontroller` (StreamController):** Existing StreamController plugins running seamlessly via Ballista's built-in standalone Compatibility Bridge — including panoramic Touch Strip plugins such as **TouchPulse** — with no StreamController installation required.
- **`icon_pack` (Global & Plugin-Exclusive Icon Packs):** Zero-code icon packs installed into Ballista's unified Icon Picker — supporting both **Global Icon Packs** (usable on every key & dial across Ballista) and **Plugin-Exclusive Icon Themes** (live state-mapped themes with animated `.webp` support, themed dials/telemetry, and per-slot Theme Color overrides).
- **`wallpaper_pack` (Static & Animated Wallpaper Packs):** Zero-code Stream Deck wallpaper packs for **Full Deck**, **Keys Only**, or **Touch Strip Only** (`Stream Deck +` / `+ XL`), supporting crisp static PNGs and 32-bit lossless animated `.webp` / `.apng` / `.gif`.

---

## Documentation & Starter Templates

- **[Icons & Wallpapers Creator Guide (`docs/ICONS_AND_WALLPAPERS.md`)](./docs/ICONS_AND_WALLPAPERS.md)** — zero-code guide for building and publishing **Global Icon Packs**, **Plugin-Exclusive Icon Themes** (with live state slots, `theme_style` for dials/stats, and lossless animated `.webp`), and **Static/Animated Wallpaper Packs** (Full Deck, Keys Only, and Touch Strip Only).
- **[Native Rust Plugin Developer Guide (`docs/NATIVE_RUST_PLUGINS.md`)](./docs/NATIVE_RUST_PLUGINS.md)** — complete reference for writing Native Ballista Rust plugins (JSONL IPC lifecycle, environment variables, 2-state keys & custom icon protection, Icon Theme protocol, exact key hold / dial / Touch Strip events, `SetFrame` animations, `BridgeConfigRow` catalog, and debugging).
- **[Publishing Guide (`docs/PUBLISHING.md`)](./docs/PUBLISHING.md)** — end-to-end walkthrough for packaging, testing, validating, submitting, and updating plugins, icon packs, and wallpaper packs.
- **[Migrating from StreamController (`docs/MIGRATING_FROM_STREAMCONTROLLER.md`)](./docs/MIGRATING_FROM_STREAMCONTROLLER.md)** — port an existing Python StreamController plugin (including panoramic Touch Strip plugins) to a Native Ballista Rust binary.
- **[Contributing Guidelines (`CONTRIBUTING.md`)](./CONTRIBUTING.md)** — PR rules, symbolic action icon requirements, and licensing policy.
- **Starter Templates:**
  - [`templates/native-rust-plugin/`](./templates/native-rust-plugin) — ready-to-build Native Rust plugin template (`Ballista v0.1.16+` JSONL protocol, packaging script, and release workflow).
  - [`templates/icon-pack/`](./templates/icon-pack) — zero-code **Global** or **Plugin-Exclusive** Icon Pack template (`pack.json` + guide).
  - [`templates/wallpaper-pack/`](./templates/wallpaper-pack) — zero-code **Static & Animated** Wallpaper Pack template (`pack.json` + guide).
  - [`templates/plugin-entry.json`](./templates/plugin-entry.json) — copy into `plugins/<your_id>/plugin.json` when submitting a PR.
- **Production Native Reference Plugins & Asset Packs:**
  - **[OBS Studio (`OBS-Ballista`)](https://github.com/oparada1988/OBS-Ballista)** — 20–30 FPS zero-disk `SetFrame` VU meters, 2-state keys, scene/source controls, rotary audio mixers, and full live Icon Theme + per-slot Theme Color support.
  - **[Music Assistant (`MASS`)](https://github.com/oparada1988/MASS)** — async WebSockets, live album artwork caching, `200×100` Stream Deck + dial cards, and touchscreen skip zones.
  - **[Ballista Weather](https://github.com/oparada1988/Ballista-Weather)** — anti-aliased vector weather cards, 24-hour forecast scrubbing dials, and AQI/UV/radar gauges.
  - **[Discord for Ballista (`DiscordSC`)](https://github.com/oparada1988/DiscordSC/tree/DiscordSC-Ballista)** — multi-state toggles (`SetMedia` + `SetState`), voice channel telemetry, and live system accent adaptation (`theme_changed`).
  - **[OBS Twitch Broadcast (`OBS-Twitch-Icons`)](https://github.com/oparada1988/OBS-Twitch-Icons)** — official OBS-exclusive Icon Theme with 33 glass tiles, `theme_style` for dials/stats, and 32-bit lossless animated `.webp` Live/Rec icons.
  - **[OBS Cyberpunk Netrunner (`OBS-Cyberpunk-Icons`)](https://github.com/oparada1988/OBS-Cyberpunk-Icons)** — official OBS-exclusive HUD Icon Theme with calm standby PNGs and staggered periodic animated `.webp` burst-glitch active states.
  - **[Ballista Touch Strip Wallpapers (`Ballista-Wallpapers`)](https://github.com/oparada1988/Ballista-Wallpapers)** — official Touch Strip-only Wallpaper Pack (`800×100`) with 4 static PNGs and 3 zero-jitter lossless animated `.webp` backgrounds.

---

## Storefront Artwork & Icon Standards

| Asset | Path in Plugin Repo | Recommended Size / Format | Aspect Ratio |
| :--- | :--- | :--- | :---: |
| **Plugin Icon** | `assets/icon.png` | `512 × 512 px` PNG *(min `256 × 256`)* | `1:1` |
| **Spotlight Banner** | `assets/thumbnail.png` | `1168 × 420 px` PNG *(or `584 × 210`)* | `~2.78:1` |
| **Screenshots (1–6)** | `store/screenshots/01-*.png` | `1920 × 1080 px` *(or `1280 × 720`)* PNG, WebP, or **animated GIF** | `16:9` |
| **Sidebar Action Icons** | Freedesktop `*-symbolic` name or `assets/*-symbolic.svg` | `16 × 16` monochrome vector SVG | `1:1` |
| **Hardware Key / Strip Art** *(optional)* | `assets/<art>.png` / `.gif` or live `SetFrame` | `144 × 144` (key), `200 × 100` (dial card), `800 × 100` / `1200 × 100` (Touch Strip) | Matches target |

> **Symbolic Sidebar Icons Required:** Every action listed in Ballista's right-hand Actions sidebar must use a crisp monochrome symbolic icon (either a standard Freedesktop `*-symbolic` icon name or a custom monochrome `*-symbolic.svg` file) so it adapts automatically to Midnight Dark, System Dark, and System Light themes. Reserve rich full-color artwork and animations for the Store (`icon.png`, `thumbnail.png`, screenshots) and rendered Stream Deck LCD keys, dials, and Touch Strips.

---

## Surface Capabilities (`surfaces`)

| Surface Value | Hardware Target | Notes |
| :--- | :--- | :--- |
| `"keys"` | All Stream Deck LCD keys & Foot Pedals | Supports static PNG/SVG/JPEG/WebP, animated `.gif` (up to 240 frames), 30 FPS `SetFrame`, key hold detection, multi-state keys, and independent Top/Center/Bottom multi-line labels. |
| `"dials"` | Stream Deck + (4 dials), + XL (6 dials), Studio (2 encoders) | Supports turn delta, press/release, and per-dial LCD feedback. |
| `"touchscreen"` | Stream Deck + / + XL per-dial `200×100` touchscreen cards | Individual dial-zone cards with normalized `(norm_x, norm_y)` tap zones. |
| `"touch_strip"` | Stream Deck + (`800×100`) & + XL (`1200×100`) panoramic Touch Strip | **Exclusive full-width Touch Strip action** (`min_ballista_version: "0.1.16"`). Claims all dials, short/long touch taps, and optional swipe events on the page while masking underlying per-dial actions non-destructively. |

---

## Plugin Repository Directory Structure

Separating storefront screenshots into `store/screenshots/` keeps runtime deck icons clean while maintaining full StreamController compatibility.

### Native Ballista Plugin (Rust)
```text
MyNativePlugin/
├── Cargo.toml
├── manifest.json            # Includes "runtime": "ballista", "entrypoint", "license", "actions"
├── LICENSE
├── README.md
├── build-package.sh
├── .github/workflows/release.yml
├── src/
│   ├── main.rs
│   └── protocol.rs
├── assets/                  # Store icon/banner, symbolic sidebar SVGs, optional hardware art
│   ├── icon.png             # 512×512 PNG
│   ├── thumbnail.png        # 1168×420 Spotlight banner PNG
│   └── *-symbolic.svg       # Optional custom monochrome sidebar action icons
└── store/
    └── screenshots/         # Up to 6 full-bleed 16:9 PNG, WebP, or animated GIF screenshots
        ├── 01-overview.png
        ├── 02-actions.gif
        └── 03-settings.png
```
*(In GitHub Releases, the packaged `.zip` ships `manifest.json`, `bin/linux-x86_64/<binary>`, `assets/*.png`, `assets/*.svg`, `LICENSE`, and `README.md`.)*

### StreamController-Compatible Plugin (Python)
```text
MyPlugin/
├── manifest.json            # Required: id, name, version, author, descriptions
├── main.py                  # Required: PluginBase entry point
├── __install__.py           # Optional: pip / venv hook (auto-run by Ballista)
├── LICENSE                  # Recommended: SPDX license file
├── README.md
├── actions/                 # Action modules
├── backend/                 # Optional: RPyC backend service
├── locales/                 # Optional: en_US.json, etc.
├── assets/                  # Runtime deck icons + Store icon/thumbnail
│   ├── icon.png             # 512×512 PNG
│   └── thumbnail.png        # 1168×420 Spotlight banner PNG
└── store/
    └── screenshots/         # Optional: up to 6 full-bleed 16:9 PNG, WebP, or GIF screenshots
```

---

## `Ballista-Market` Registry Structure

To avoid PR merge conflicts, each plugin lives in its own folder under `plugins/<plugin_id>/plugin.json`. On merge to `main`, GitHub Actions compiles all manifests into root [`catalog.json`](./catalog.json) automatically.

```text
Ballista-Market/
├── plugins/
│   ├── com_oparada_BallistaCore/plugin.json
│   ├── com_oparada_BallistaDiscord/plugin.json
│   ├── com_oparada_BallistaOBS/plugin.json
│   ├── com_oparada_BallistaWallpapers/plugin.json
│   ├── com_oparada_BallistaWaveController/plugin.json
│   ├── com_oparada_BallistaWeather/plugin.json
│   ├── com_oparada_GoveeStreamController/plugin.json
│   ├── com_oparada_MusicAssistant/plugin.json
│   ├── com_oparada_ObsCyberpunkIcons/plugin.json
│   ├── com_oparada_ObsTwitchIcons/plugin.json
│   └── com_oparada_TouchBarInfo/plugin.json
├── templates/
│   ├── icon-pack/
│   ├── native-rust-plugin/
│   ├── wallpaper-pack/
│   └── plugin-entry.json
├── scripts/
│   ├── build_catalog.py
│   └── validate.py
└── catalog.json             # Auto-generated catalog fetched by Ballista
```

---

## `plugin.json` Schema Reference

| Field | Required | Type | Description |
| :--- | :---: | :--- | :--- |
| `id` | Yes | `string` | Unique plugin ID matching folder name and `manifest.json` (e.g. `com_author_MyPlugin`). |
| `name` | Yes | `string` | Human-readable display name shown in the Store. |
| `author` | Yes | `string` | Author handle or display name. |
| `license` | Yes | `string` | SPDX license identifier (e.g. `"MIT"`, `"GPL-3.0-or-later"`, `"Apache-2.0"`). |
| `version` | Yes | `string` | Semantic version without `v` prefix (e.g. `"1.0.0"`), matching `manifest.json`. |
| `runtime` | Yes | `string` | `"ballista"` (Native Rust), `"streamcontroller"` (Bridge), `"icon_pack"` (Icon Pack), or `"wallpaper_pack"` (Wallpaper Pack). |
| `min_ballista_version` | No | `string` | Minimum compatible Ballista version (e.g. `"0.1.0"`, `"0.1.16"` for `"touch_strip"`, `"0.4.3"` for icon/wallpaper packs). |
| `category` | Yes | `string` | One of: `Utility`, `System`, `Audio`, `Streaming`, `Productivity`, `Developer`, `Icons & Wallpapers`. |
| `icon_scope` | For `icon_pack` | `string` | `"global"` (usable on all keys/dials) or `"plugin"` (exclusive theme for a specific plugin). |
| `target_plugin` | When `icon_scope="plugin"` | `string` | Target plugin ID (e.g. `"com_oparada_BallistaOBS"`). |
| `target_plugin_name` | When `icon_scope="plugin"` | `string` | Human-readable target plugin name shown in the Store badge (e.g. `"OBS Studio"`). |
| `wallpaper_targets` | For `wallpaper_pack` | `string[]` | Supported wallpaper targets: `"full_deck"`, `"keys_only"`, `"touch_strip"`. Packs listing only `["touch_strip"]` receive the **Touch Strip Only** Store badge. |
| `animated` | No | `boolean` | `true` when an icon pack or wallpaper pack includes animated `.webp`, `.apng`, or `.gif` assets. |
| `tags` | No | `string[]` | Extra keywords/tags displayed as highlights and used for discovery. |
| `short_description` | No | `string` | Concise 1-line tagline shown under the detail title and on catalog cards. |
| `description` | Yes | `string` | Full description shown on the plugin detail page (supports paragraphs via `\n\n`). |
| `github_url` | Yes | `string` | Public repository or homepage URL (`https://...`), linked as **Source & Issues**. |
| `download_url` | Yes | `string` | Direct `https://` URL to the downloadable `.zip` archive (GitHub Release `.zip` for Native Rust plugins). |
| `icon` | Yes | `string` | Direct `https://` URL to square PNG icon (`512×512`), or standard GTK symbolic icon name. |
| `thumbnail` | Yes | `string` | Direct `https://` URL to Store Spotlight banner PNG (`1168×420`). |
| `screenshots` | No | `string[]` | Up to 6 `https://` URLs to full-bleed `16:9` PNG, WebP, or animated GIF screenshots (`1920×1080` or `1280×720`). |
| `surfaces` | No | `string[]` | Supported hardware surfaces: `"keys"`, `"dials"`, `"touchscreen"` (per-dial `200×100` cards), `"touch_strip"` (exclusive panoramic Touch Strip). |
| `compatible_devices` | No | `string[]` | Supported Stream Deck models (`StreamDeckPlus`, `StreamDeckPlusXL`, `StreamDeckXL`, `StreamDeckMK2`, `StreamDeckMini`, `StreamDeckNeo`, `StreamDeckOriginal`, `StreamDeckPedal`, `StreamDeckStudio`). |
| `actions` | No | `object[]` | Preview list of included actions (`{ "name", "description", "surfaces" }`). |
| `rating` | No | `number \| null` | Optional community rating (`0.0`–`5.0`); cleanly hidden in UI when `null`. |
| `rating_count` | No | `integer` | Number of community ratings. |

*(Do not manually set `added_at` in `plugin.json` — `build_catalog.py` stamps it automatically from Git history.)*

---

## Spotlight Rules

Spotlight banners at the top of the Ballista Store are computed automatically by [`scripts/build_catalog.py`](./scripts/build_catalog.py) into the top-level `spotlight` list in `catalog.json`:

1. **7-Day New Arrivals:** Newly submitted plugins automatically appear at the front of Spotlight for **7 days** from the UTC date their `plugins/<id>/plugin.json` manifest was first merged to `main` (newest first, prioritizing Native Ballista plugins on same-day ties).
2. **Banner Requirement:** A plugin must provide a valid HTTPS `thumbnail` (`1168 × 420 px`) to be eligible for Spotlight.
3. **Rotating Fallback:** Whenever fewer than 6 new plugins qualify (or during quiet weeks with no submissions), remaining slots backfill automatically using a deterministic weekly rotation across all eligible plugins so Spotlight stays full and balanced (6–9 slots in 3-card slides).
4. **Daily Refresh:** [`build-catalog.yml`](./.github/workflows/build-catalog.yml) runs on every merge and once daily at `00:00 UTC` (committing only when `catalog.json` actually changes).

---

## How to Submit or Update a Plugin

1. **Test Locally in Ballista First**
   - Open Ballista → **Plugin Store** → **Install Local** and verify actions, Property Inspector rows, global settings, live frames/animations, and hardware presses.
2. **Fork & Create `plugins/<your_plugin_id>/plugin.json`**
   - Copy `templates/plugin-entry.json` into `plugins/<your_plugin_id>/plugin.json` and fill in your plugin details.
3. **Validate Locally**
   ```bash
   python3 scripts/validate.py
   ```
   *(Optionally run `python3 scripts/build_catalog.py` to preview the compiled `catalog.json`.)*
4. **Open a Pull Request**
   - Automated checks verify schema, unique IDs, valid categories/surfaces/devices, and live HTTPS asset URLs.
   - Once merged to `main`, `build-catalog.yml` updates `catalog.json` automatically and Ballista users receive the new listing or one-click update (with live hot-restart for Native Rust plugins).

For full step-by-step instructions (including GitHub Release packaging, direct image URLs, and publishing version updates), see **[`docs/PUBLISHING.md`](./docs/PUBLISHING.md)**.

---

## License

`Ballista-Market`, its build scripts, and official starter templates are licensed under **[GNU GPL v3.0 or later (`GPL-3.0-or-later`)](./LICENSE)**. Individual community plugins listed in `plugins/` retain their own declared open-source SPDX licenses.
