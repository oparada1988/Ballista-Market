# Migrating a StreamController Plugin to a Native Ballista Rust Plugin

Ballista runs existing Python StreamController plugins out of the box via its built-in standalone Compatibility Bridge — you **do not** have to rewrite a working plugin to list it in Ballista Market.

However, migrating to a **Native Ballista Rust Plugin** (`"runtime": "ballista"`) gives you:
- **Zero Python / venv / RPyC overhead** — launches in milliseconds with a tiny memory footprint and live hot-restart on Store updates.
- **Crash isolation** — runs as its own lightweight out-of-process binary speaking newline-delimited JSONL over `stdin`/`stdout`.
- **20–30 FPS zero-disk animations (`SetFrame`)** — stream live RGBA or PNG frames directly to Ballista's Canvas and USB/LAN Stream Deck hardware without touching disk.
- **First-class Stream Deck + & + XL support** — render crisp `200×100` per-dial LCD cards **or** exclusive full-width panoramic Touch Strip dashboards (`800×100` / `1200×100`) with dirty-rect updates, exclusive dial ownership, and native Inspector controls.

> **Full Native Reference:** Starting from scratch or want the complete JSONL specification? Read the **[Native Rust Plugin Developer Guide](./NATIVE_RUST_PLUGINS.md)**.
>
> **Production Native References:**
> - **[Music Assistant (`MASS`)](https://github.com/oparada1988/MASS)** — migrated directly from a Python StreamController plugin to pure Rust (WebSockets, live artwork, `200×100` dial cards).
> - **[OBS Studio (`OBS-Ballista`)](https://github.com/oparada1988/OBS-Ballista)** — real-time 20–30 FPS `SetFrame` audio VU meters, 2-state keys, and rotary mixers.
> - **[Discord for Ballista (`DiscordSC`)](https://github.com/oparada1988/DiscordSC/tree/DiscordSC-Ballista)** — multi-state toggle keys (`SetMedia` + `SetState`) and live accent syncing (`theme_changed`).
> - **[Ballista Weather](https://github.com/oparada1988/Ballista-Weather)** — vector dial cards and interactive forecast scrubbers.
>
> **Starter Template:** Copy [`templates/native-rust-plugin/`](../templates/native-rust-plugin) to scaffold your new Rust repo in seconds.

---

## 1. Wire Protocol & Concept Mapping

Ballista communicates with native plugins using newline-delimited JSON (`BridgeCommand` on `stdin`, `BridgeEvent` on `stdout`). See [`templates/native-rust-plugin/src/protocol.rs`](../templates/native-rust-plugin/src/protocol.rs) for the complete Rust structs.

| StreamController (Python) | Native Ballista Protocol (`stdin` / `stdout` JSONL) |
| :--- | :--- |
| `PluginBase` (`main.py`) | Out-of-process binary reading `cmd` JSON lines from `stdin` and emitting `event` JSON lines to `stdout` |
| `ActionBase` subclass | Per-slot state entry (`HashMap<String, SlotState>`) + `BridgeActionMeta` in `plugin_initialized` |
| `on_key_down()` / `on_key_up()` / `on_key_hold_start()` | `{"cmd":"key_event","slot":...,"event":"down"\|"up"\|"short_up"\|"hold_start"\|"hold_stop"}` |
| `on_dial_turn()` / `on_dial_down()` / `on_dial_up()` | `{"cmd":"dial_event","slot":...,"event":"turn"\|"press"\|"release","delta":...}` |
| Per-dial touchscreen tap | `{"cmd":"dial_event","slot":...,"event":"tap","norm_x":0..1,"norm_y":0..1}` |
| Full-strip Touch Bar input (dials, taps, swipes) | `{"cmd":"touch_strip_event","slot":...,"event":"dial_turn"\|"dial_press"\|"dial_release"\|"tap"\|"long_tap"\|"swipe_left"\|"swipe_right",...}` |
| Static / animated GIF file icon (`set_media`) | `{"event":"set_media","slot":...,"media_path":...,"size":1.0,"state":0}` |
| High-FPS live animations / gauges / Touch Strips | `{"event":"set_frame","slot":...,"format":"rgba"\|"png","data":"<base64>","width":W,"height":H,"x":X,"y":Y}` |
| `set_top_label()` / `set_center_label()` / `set_bottom_label()` | `{"event":"set_label","slot":...,"text":...,"position":"top"\|"center"\|"bottom","color":...,"font_size":...,"font_family":...}` |
| Multi-state toggle (`set_state`) | Declare `states: Vec<BridgeActionStateMeta>` in `plugin_initialized` (and `"states"` in `manifest.json`), populate state `0`/`1` icons via `set_media` with `"state"`, then emit `{"event":"set_state","slot":...,"state":0\|1}` |
| User clicked **Reset Icon** in Appearance | Receive `{"cmd":"refresh_slot","slot":...}` → re-emit default `set_media` (per state), `set_state`, and live frame |
| `get_config_rows()` (GTK widgets) | `{"event":"action_config_rows","slot":...,"rows":[BridgeConfigRow, ...]}` (declarative JSON — no GTK bindings needed) |
| `get_settings_area()` (GTK widgets) | `{"event":"plugin_settings_rows","plugin_id":...,"rows":[BridgeConfigRow, ...]}` |
| `get_settings()` / `set_settings()` | Persist per-slot settings via `{"event":"set_settings","slot":...,"settings":{...}}` and global JSON in `$BALLISTA_DATA_DIR` |
| `let_user_select_asset(...)` | Emit `{"event":"request_file_picker","slot":...,"current_path":...,"title":...}` → receive `{"cmd":"file_picked","slot":...,"file_path":...}` |
| Theme accent sync | Receive `{"cmd":"theme_changed","color":"#RRGGBB"}` when desktop accent color changes |
| `backend/` (RPyC server process) | Single async Tokio runtime inside the same binary (no RPyC or separate daemon needed) |
| `__install__.py` / `requirements.txt` | Eliminated — compiled directly into `bin/linux-x86_64/<binary>` |

---

## 2. Environment Variables & Logging Provided by Ballista

When Ballista spawns your native plugin binary, it sets `current_dir` to your plugin folder and injects five environment variables:

| Variable | Purpose |
| :--- | :--- |
| `BALLISTA_PLUGIN_ID` | Your plugin's `"id"` from `manifest.json` |
| `BALLISTA_PLUGIN_DIR` | Installed plugin directory containing `manifest.json` and `assets/` |
| `BALLISTA_DATA_DIR` | Persistent writable config directory (`~/.local/share/ballista/plugin_data/<id>`) |
| `BALLISTA_CACHE_DIR` | Writable cache directory for downloaded artwork and temporary media (`~/.cache/ballista/plugins/<id>`) |
| `BALLISTA_ACCENT_COLOR` | Initial desktop/Ballista accent color (`#RRGGBB`) at launch (subsequent updates arrive via `cmd: "theme_changed"`) |

> **Logging:** Never print debug messages to `stdout` (it is strictly reserved for JSONL events). Log via `eprintln!(...)` to `stderr`, which Ballista captures automatically under `[plugin:<id>]` in `~/.local/share/ballista/logs/ballista.log`.

---

## 3. Preserving Existing User Deck Profiles

If users already have your StreamController plugin installed in Ballista, upgrades are completely seamless when you:
1. Keep the **exact same plugin `"id"`** in `manifest.json` and `Ballista-Market` (e.g., `com_oparada_MusicAssistant` or `com_oparada_TouchBarInfo`).
2. Keep the **exact same action IDs** (`<plugin_id>::<ActionClassName>`).
3. Keep the **same setting keys** in each slot's `settings` map (or read legacy keys as fallback during `create_action`).

Because Ballista stores profiles by plugin ID and action ID, every existing key, dial, and Touch Strip assignment keeps working automatically after switching `"runtime"` from `"streamcontroller"` to `"ballista"`.

---

## 4. Upgrading `manifest.json` (and Symbolic Sidebar Icons)

Add `"runtime": "ballista"`, `"entrypoint"`, `"surfaces"`, and an `"actions"` list so Ballista discovers your binary and its capabilities immediately. Always use **monochrome symbolic icons** (`*-symbolic` names or custom `assets/*-symbolic.svg`) for sidebar actions:

```json
{
  "id": "com_yourhandle_MyPlugin",
  "name": "My Plugin",
  "version": "1.0.0",
  "author": "yourhandle",
  "license": "GPL-3.0-or-later",
  "runtime": "ballista",
  "min_ballista_version": "0.1.16",
  "repository": "https://github.com/yourhandle/MyPlugin",
  "entrypoint": {
    "linux-x86_64": "bin/linux-x86_64/ballista-my-plugin",
    "linux-aarch64": "bin/linux-aarch64/ballista-my-plugin"
  },
  "icon": "assets/icon.png",
  "thumbnail": "assets/thumbnail.png",
  "surfaces": ["keys", "dials", "touchscreen", "touch_strip"],
  "actions": [
    {
      "id": "com_yourhandle_MyPlugin::MyAction",
      "name": "My Action",
      "description": "What this action does (declaring 2 states enables the Inspector's State 1 / State 2 dots)",
      "icon": "media-playback-start-symbolic",
      "surfaces": ["keys", "dials", "touchscreen"],
      "states": ["Off", "On"]
    },
    {
      "id": "com_yourhandle_MyPlugin::MyTouchStrip",
      "name": "My Touch Strip",
      "description": "Exclusive full-width panoramic Touch Strip dashboard",
      "icon": "view-dual-symbolic",
      "surfaces": ["touch_strip"]
    }
  ]
}
```

---

## 5. Declarative Inspector Settings Without GTK

Instead of building GTK/Adwaita widgets in Python, emit JSON `BridgeConfigRow` structs via `action_config_rows` (per-slot) or `plugin_settings_rows` (global `⚙` settings). Ballista renders native Libadwaita controls automatically and sends back `set_action_config_row`, `trigger_action_config_button`, `set_plugin_settings_row`, or `trigger_plugin_settings_button`.

Supported `row_type` values:
- `"ComboRow"` / `"SegmentedRow"` — dropdown or segmented option selector (`options`, `selected`)
- `"SwitchRow"` — toggle (`active`)
- `"EntryRow"` / `"PasswordRow"` — text or masked input (`text`)
- `"SpinRow"` / `"ScaleRow"` — numeric spinner or slider (`value`, `min`, `max`, `step`, `digits`)
- `"ColorRow"` — color swatch supporting `#RRGGBB` and `#RRGGBBAA` (`color`)
- `"FontRow"` — native GTK4 font & size picker (`text`, e.g. `"DejaVu Sans Bold 18"`)
- `"ButtonRow"` — action trigger (`button_label`, `button_icon`, `suggested`)
- `"ExpanderRow"` — collapsible section (`expanded`), with nested child rows using `depth: 1+` and `visible: expanded`
- `"SectionHeader"` / `"CalloutRow"` / `"ActionRow"` — section dividers, highlight banners, and static info rows

> **Tip:** Proactively emit `action_config_rows` at the end of `create_action` (and whenever options or collapsible sections change) so the Property Inspector updates instantaneously.

---

## 6. Zero-Disk Live Animations (`SetFrame`), Dial Cards & Panoramic Touch Strips

### Live Animated Keys & `200×100` Per-Dial Cards
For animated icons, audio VU meters, waveforms, or dynamic dial cards:
1. Render into an in-memory RGBA8888 buffer (or PNG bytes) using `image` / `tiny-skia` / `ab_glyph`.
2. Emit `BridgeEvent::SetFrame { slot, format: Some("rgba"), width: Some(w), height: Some(h), data: encode_base64(&rgba), x: None, y: None }`.
3. Ballista decodes off the GTK main thread, deduplicates repeat frames in its hardware JPEG cache, alpha-composites over custom key backgrounds or sliced Touch Strip wallpapers, and overlays user-configured Top/Center/Bottom labels automatically.
4. *(For static icons or multi-frame `.gif` animations on disk, you can still emit `SetMedia`.)*

### Multi-State Toggle Keys (Inspector State 1 / State 2 Dots)
To expose the two state-selector dots under a key's preview icon in Ballista's Inspector (so users can assign separate custom icons for Off/On, Unmuted/Muted, etc.):
1. Add `"states": ["Off", "On"]` to the action in `manifest.json` **and** populate `states: vec![BridgeActionStateMeta { label: "Off".into(), default_icon: ... }, BridgeActionStateMeta { label: "On".into(), default_icon: ... }]` in `plugin_initialized`. *(Important: `plugin_initialized` replaces manifest action metadata and requires `{ "label", "default_icon" }` objects, not plain strings. Ballista auto-upgrades existing saved keys once declared!)*
2. On `create_action` (and `refresh_slot`), populate both states' default icons via `{"event":"set_media","slot":...,"media_path":...,"size":1.0,"state":0}` and `"state": 1`.
3. Whenever state changes, emit `{"event":"set_state","slot":...,"state":0|1}` so the active dot moves and Ballista switches cleanly between default icons (or user custom icons, which are never overwritten).

See [Section 3 of the Native Rust Plugin Developer Guide](./NATIVE_RUST_PLUGINS.md#3-multi-state-keys--per-state-custom-icon-support) for full Rust examples.

### Controlling Label Visibility & Inspector Controls (`show_labels` / `editable_labels`, Ballista v0.2.10+)
Self-rendered actions (such as custom gauges, VU meters, or weather/sensor cards) can declare optional `show_labels` and `editable_labels` booleans on each action in `manifest.json` and `BridgeActionMeta` (`plugin_initialized`) — or on a Python `ActionHolder` / `ActionBase`:
- Omit both *(default)*: normal labels and editable Inspector Label/Font controls.
- `"show_labels": false`: hides default titles on drop **and** hides Inspector Label/Font rows (`editable_labels` inherits `false`).
- `"show_labels": false, "editable_labels": true`: starts clean with no label on drop while keeping Inspector Label/Font controls visible so users can still add/edit custom labels.
- `"show_labels": true, "editable_labels": false`: plugin-driven read-only labels via `set_label` with Inspector Label/Font rows hidden.

See [Controlling Label Visibility & Inspector Controls](./NATIVE_RUST_PLUGINS.md#controlling-label-visibility--inspector-controls-show_labels--editable_labels-ballista-v0210) for details.

### Simultaneous Multi-Position & Per-State Labels (`top`, `center`, `bottom`, Ballista v0.2.11+)
Keys and dials support **Top**, **Center**, and **Bottom** labels simultaneously, each with independent font, color, visibility, and user-override protection (for example, showing an entity name on `top` while dynamically updating `"ON"` / `"OFF"` on `bottom`). On multi-state keys (Ballista v0.2.11+), `set_label` accepts optional `state: 0 | 1` (target a specific state without flickering) or `all_states: true` (apply a shared label across all states) — and Python `set_top_label` / `set_center_label` / `set_bottom_label` also accept `state=` and `all_states=`. See [Simultaneous Multi-Position & Per-State Labels](./NATIVE_RUST_PLUGINS.md#simultaneous-multi-position--per-state-labels-top-center-bottom-ballista-v0211).

### Exclusive Panoramic Touch Strip Actions (`supports_touch_strip: true`)
For full-width Touch Strip plugins (like migrating **TouchPulse** to Rust):
1. Declare `"surfaces": ["touch_strip"]` in `manifest.json` and `supports_touch_strip: true` (`supports_key: false, supports_dial: false`) in `plugin_initialized`.
2. Read device geometry from `create_action`: `strip_width` (`800` on Stream Deck +, `1200` on Stream Deck + XL), `strip_height` (`100`), and `dial_count` (`4` or `6`).
3. Render full-strip frames via `SetFrame` (`x: None, y: None` — auto-scaled and 90° CCW rotated automatically for Stream Deck + XL!) or fast dirty-rectangle updates via `SetFrame` with explicit `x: Some(rx), y: Some(ry)`.
4. Handle `cmd: "touch_strip_event"` for exclusive page control:
   - `"dial_turn"` (`dial_index`, `delta`), `"dial_press"` / `"dial_release"` (`dial_index`)
   - `"tap"` / `"long_tap"` (`x`, `y`, `norm_x`, `norm_y`, `is_long`)
   - `"swipe_left"` / `"swipe_right"` (delivered when the user selects **Send to Touch Strip Action** in Ballista's Touch Strip swipe dropdown)
5. Optionally emit `HighlightDials { slot, dials: vec![0] }` when expanding a section in the Inspector so Ballista highlights the corresponding rotary dials on the Studio Canvas, `SetBrightness` to adjust deck backlight, or `RequestFilePicker` for wallpaper/asset selection.

---

## 7. Packaging & Updating `Ballista-Market`

1. Reuse [`build-package.sh`](../templates/native-rust-plugin/build-package.sh) and [`.github/workflows/release.yml`](../templates/native-rust-plugin/.github/workflows/release.yml) from the starter template.
2. Keep your Storefront `assets/icon.png` (`512×512`), `assets/thumbnail.png` (`1168×420`), symbolic sidebar icons, and up to 6 `16:9` screenshots (PNG, WebP, or animated GIF) in `store/screenshots/`.
3. Tag a release (`git tag v1.0.0 && git push origin v1.0.0`) so GitHub Actions publishes `<Plugin>-v1.0.0.zip`.
4. Open a PR in `Ballista-Market` updating `plugins/<id>/plugin.json`:
   - Change `"runtime": "streamcontroller"` → `"runtime": "ballista"`
   - Update `"version"`, `"min_ballista_version"` (`"0.1.16"` if using `"touch_strip"`), and `"download_url"`
   - Run `python3 scripts/validate.py`

See [Publishing a Plugin to Ballista Market](./PUBLISHING.md) for the full PR checklist and Spotlight rules.
