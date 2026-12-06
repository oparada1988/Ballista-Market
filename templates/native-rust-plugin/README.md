# Native Ballista Rust Plugin Template

A minimal, zero-bloat starter template for building **Native Ballista Plugins** in Rust (`Ballista v0.1.16+` protocol).

> **Documentation:** Read the full **[Native Rust Plugin Developer Guide](../../docs/NATIVE_RUST_PLUGINS.md)** for the complete JSONL protocol, 2-state custom icon setup, `BridgeConfigRow` catalog, and debugging tips.
>
> **Production Native Reference Plugins:**
> - **[Music Assistant (`MASS`)](https://github.com/oparada1988/MASS)** — async WebSockets, album artwork caching, `200×100` Stream Deck + dial cards, and touchscreen skip zones.
> - **[OBS Studio (`OBS-Ballista`)](https://github.com/oparada1988/OBS-Ballista)** — 20–30 FPS zero-disk `SetFrame` audio VU meters, scene/source controls, and Stream Deck + dial mixers.
> - **[Ballista Weather](https://github.com/oparada1988/Ballista-Weather)** — live vector weather cards, 24-hour forecast scrubbing dials, and AQI/UV/radar gauges.
> - **[Discord for Ballista (`DiscordSC`)](https://github.com/oparada1988/DiscordSC/tree/DiscordSC-Ballista)** — multi-state toggle keys (`SetMedia` + `SetState`), voice channel telemetry, and live accent adaptation (`theme_changed`).

---

## Included Starter Actions

1. **`CounterAction`** (`keys`, `dials`, `touchscreen`) — zero-disk live `SetFrame` rendering (`120×120` key / `200×100` dial), short-press (`"short_up"`) increment + long-press (`"hold_start"`) reset, dial rotation, and touchscreen tap.
2. **`QuickAction`** (`keys`) — two-state toggle action (`states: ["Off", "On"]` in both `manifest.json` and `plugin_initialized`) demonstrating `set_media_for_state`, `set_state`, `refresh_slot`, and automatic per-state custom icon override protection.
3. **`TouchStripBannerAction`** (`touch_strip`) — exclusive full-width panoramic Touch Strip action (`800×100` on Stream Deck +, `1200×100` on Stream Deck + XL) demonstrating `strip_width`/`strip_height`/`dial_count`, `touch_strip_event`, collapsible `ExpanderRow` (`depth`), `FontRow`, `ColorRow` (`#RRGGBBAA`), and Canvas `HighlightDials`.

---

## Quick Start

1. Copy this folder into your new plugin repository.
2. Replace `com_yourhandle_MyPlugin`, `My Plugin`, `yourhandle`, and `ballista-my-plugin` in:
   - `Cargo.toml`
   - `manifest.json`
   - `src/main.rs`
3. Add your artwork:
   - `assets/icon.png` — **`512 × 512 px`** (`1:1` PNG for Ballista Store)
   - `assets/thumbnail.png` — **`1168 × 420 px`** (`~2.78:1` Store Spotlight banner PNG)
   - **Sidebar Action Icons** — use standard Freedesktop `*-symbolic` names in `icon_name` / `manifest.json` (recommended) or custom monochrome `assets/*-symbolic.svg` files so icons adapt automatically to Midnight Dark, System Dark, and System Light themes.
   - `store/screenshots/01-*.png` *(or `.webp` / animated `.gif`)* — **`1920 × 1080 px`** (or `1280 × 720 px`, `16:9`, up to 6)
4. Build and package locally:
   ```bash
   chmod +x build-package.sh
   ./build-package.sh
   ```
5. Test in Ballista via **Plugin Store → Install Local → Install from ZIP (.zip)...** and pick the generated archive in `dist/`.
6. Tag a release (`git tag v1.0.0 && git push origin v1.0.0`) so `.github/workflows/release.yml` builds and publishes your `.zip` to GitHub Releases, then follow the **[Publishing Guide](../../docs/PUBLISHING.md)** to submit your plugin to [Ballista-Market](https://github.com/oparada1988/Ballista-Market) using `templates/plugin-entry.json`.

> Porting an existing Python StreamController plugin? See **[Migrating from StreamController](../../docs/MIGRATING_FROM_STREAMCONTROLLER.md)**.

---

## Zero-Disk Live Animations (`SetFrame`)

Use `emitter.set_frame_rgba(slot, width, height, &rgba)` or `emitter.set_frame_png(slot, &png_bytes)` for smooth 20–30 FPS animations, VU meters, gauges, and Touch Strip frames without touching disk:
- Ballista decodes frames off the GTK main thread, deduplicates repeated frames in its hardware JPEG cache, alpha-composites over custom key backgrounds / Touch Strip wallpapers, and overlays user-configured Top/Center/Bottom labels automatically.
- For panoramic Touch Strips, use `emitter.set_frame_region_rgba(slot, x, y, w, h, &rgba)` to push fast partial dirty-rectangle updates.

---

## Environment Variables Provided by Ballista

When Ballista spawns your plugin binary, it sets:
- `BALLISTA_PLUGIN_ID` — your `manifest.json` `"id"`
- `BALLISTA_PLUGIN_DIR` — installed plugin directory (contains `manifest.json` and `assets/`)
- `BALLISTA_DATA_DIR` — persistent writable settings directory (`~/.local/share/ballista/plugin_data/<id>`)
- `BALLISTA_CACHE_DIR` — cache directory for downloaded artwork & temporary media (`~/.cache/ballista/plugins/<id>`)
- `BALLISTA_ACCENT_COLOR` — initial Ballista/desktop accent color (`#RRGGBB`) before any `theme_changed` event arrives

> **Logging:** Keep `stdout` strictly for JSONL `BridgeEvent` lines. Write debug logs with `eprintln!(...)` — Ballista automatically captures `stderr` under `[plugin:<id>]` in `~/.local/share/ballista/logs/ballista.log`.
