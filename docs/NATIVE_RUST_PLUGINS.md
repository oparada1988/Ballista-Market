# Native Ballista Rust Plugin Developer Guide

Build fast, zero-dependency, crash-isolated plugins for **[Ballista](https://github.com/oparada1988/Ballista)** in Rust (`"runtime": "ballista"`).

> **Starter Template:** Copy [`templates/native-rust-plugin/`](../templates/native-rust-plugin) to scaffold a working plugin in seconds.
>
> **Production Native Reference Plugins:**
> - **[OBS Studio (`OBS-Ballista`)](https://github.com/oparada1988/OBS-Ballista)** — 20–30 FPS `SetFrame` audio VU meters, 2-state keys with custom icon protection, scene/source controls, and rotary dial mixers.
> - **[Discord for Ballista (`DiscordSC`)](https://github.com/oparada1988/DiscordSC/tree/DiscordSC-Ballista)** — 2-state toggle keys (`SetMedia` + `SetState`), one-shot animations, call mixer dials, and live accent syncing (`theme_changed`).
> - **[Music Assistant (`MASS`)](https://github.com/oparada1988/MASS)** — async WebSockets, cached album artwork, `200×100` dial cards, and touchscreen tap zones.
> - **[Ballista Weather](https://github.com/oparada1988/Ballista-Weather)** — anti-aliased vector weather cards, 3D stack (`shuffle_*`) key transitions, horizontal `carousel_*` forecast dials, `device_sleep`-aware auto-scroll tours, and AQI/UV gauges.
>
> Porting an existing Python StreamController plugin? See **[Migrating from StreamController](./MIGRATING_FROM_STREAMCONTROLLER.md)**.
> Ready to ship to the Store? See **[Publishing a Plugin to Ballista Market](./PUBLISHING.md)**.

---

## 1. Architecture & Process Lifecycle

A Native Ballista plugin is a standalone Linux binary spawned as a child process by Ballista. All communication happens over **newline-delimited JSON (JSONL)**:

- **`stdin`** — Ballista sends one JSON [`BridgeCommand`](#5-inbound-commands-ballista--plugin) per line.
- **`stdout`** — Your plugin writes one JSON [`BridgeEvent`](#6-outbound-events-plugin--ballista) per line and flushes immediately.
- **`stderr`** — Reserved for diagnostic logging (`eprintln!()`). Ballista automatically captures `stderr` lines and writes them to `~/.local/share/ballista/logs/ballista.log` tagged with `[plugin:<your_plugin_id>]`.

> **Critical Rule — Keep `stdout` Strictly JSONL:**
> Never use `println!()` for debug output, and wrap `stdout` writes in a `Mutex` if multiple threads or Tokio tasks emit events concurrently so JSON lines never interleave.

### Environment Variables & Working Directory

Ballista spawns your binary with `current_dir` set to the installed plugin directory (`~/.local/share/ballista/plugins/<id>`) and injects five environment variables:

| Variable | Value / Purpose |
| :--- | :--- |
| `BALLISTA_PLUGIN_ID` | Your plugin's `"id"` from `manifest.json` |
| `BALLISTA_PLUGIN_DIR` | Installed plugin directory containing `manifest.json` and `assets/` |
| `BALLISTA_DATA_DIR` | Persistent writable config directory (`~/.local/share/ballista/plugin_data/<id>`) — created automatically |
| `BALLISTA_CACHE_DIR` | Writable cache directory for generated icons & downloaded artwork (`~/.cache/ballista/plugins/<id>`) — created automatically |
| `BALLISTA_ACCENT_COLOR` | Current desktop/Ballista accent color at launch (`#RRGGBB`, e.g. `#9146ff`); subsequent live changes arrive via `cmd: "theme_changed"` |

### Startup, Hot-Restart & Shutdown Flow

1. Ballista launches your binary (automatically `chmod +x`-ing it if needed) and sends `{"cmd":"init_plugin","plugin_id":"...","plugin_path":"..."}`.
2. Your plugin responds with `{"event":"plugin_initialized", ...}` describing its metadata, global settings flag, and every action (including `states` and supported surfaces).
   - If initialization fails fatally, emit `{"event":"plugin_init_error","plugin_id":"...","error":"..."}` so Ballista surfaces the error cleanly.
3. For each active key, dial, Touch Strip, or Multi-Action step assigned to your plugin across connected decks, Ballista sends `{"cmd":"create_action", ...}`.
4. When a user updates your plugin from Ballista Store, Ballista detects the modified binary on disk, sends `{"cmd":"shutdown"}` + closes `stdin` (EOF), spawns the new binary, waits for `plugin_initialized`, and automatically re-registers all active slots — **zero app restart required**.
5. On `{"cmd":"shutdown"}` or `stdin` EOF, flush any pending global config to `$BALLISTA_DATA_DIR` and exit cleanly within 150 ms.

---

## 2. `manifest.json` & Symbolic Sidebar Icons

Place `manifest.json` at the root of your plugin package. Ballista resolves your executable using `entrypoint["linux-<arch>"]` (for example `linux-x86_64` or `linux-aarch64`), a single relative string `"entrypoint": "bin/my-plugin"`, or as fallback the first file inside `bin/linux-<arch>/`.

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
  "short_description": "Concise one-line description.",
  "description": "Full plugin description.",
  "tags": ["Utility", "Native Rust"],
  "surfaces": ["keys", "dials", "touchscreen", "touch_strip"],
  "actions": [
    {
      "id": "com_yourhandle_MyPlugin::ToggleLightAction",
      "name": "Toggle Light",
      "description": "Turn a smart bulb on or off with 2-state icon support",
      "icon": "display-brightness-symbolic",
      "surfaces": ["keys"],
      "states": ["Off", "On"]
    }
  ]
}
```

### Sidebar Action Icons (Symbolic Only)

Every action shown in Ballista's right-hand **Actions** sidebar must use a crisp monochrome **symbolic icon** so it adapts automatically to Midnight Dark, System Dark, and System Light themes:

- **Recommended:** A standard Freedesktop `-symbolic` icon name (e.g. `"audio-input-microphone-symbolic"`, `"weather-few-clouds-symbolic"`, `"media-playback-start-symbolic"`) via `icon` in `manifest.json` and `icon_name` in `plugin_initialized` (leaving `icon_path: ""`).
- **Custom vector:** A monochrome `assets/*-symbolic.svg` file referenced by `icon` in `manifest.json` and its full path in `icon_path` in `plugin_initialized`.
- Reserve full-color artwork for the Store (`assets/icon.png` `512×512`, `assets/thumbnail.png` `1168×420`) and live rendered Stream Deck keys, dials, and Touch Strips.

---

## 3. Multi-State Keys & Per-State Custom Icon Support

To get the **two state-selector dots** under the key preview in Ballista's Inspector (just like **Discord Mute** — Unmuted / Muted, or a smart bulb — Off / On) so users can inspect and customize icons for each state independently, wire up **all four steps** below.

### Step 1 — Declare `"states"` in `manifest.json`

Add `"states"` to the action entry so Ballista knows it is multi-state immediately on startup:

```json
{
  "id": "com_yourhandle_MyPlugin::ToggleBulbAction",
  "name": "Toggle Bulb",
  "icon": "display-brightness-symbolic",
  "surfaces": ["keys"],
  "states": ["Off", "On"]
}
```

*(In `manifest.json`, `"states"` accepts either plain strings `["Off", "On"]` or objects `[{"label": "Off", "default_icon": "..."}]`.)*

### Step 2 — Declare `states` in `plugin_initialized` (Critical!)

When your binary emits `plugin_initialized`, **Ballista replaces the manifest's `actions` list with the `actions` array from `plugin_initialized`**. If you omit `states` (or leave it empty `Vec::new()`) in `plugin_initialized`, the manifest's `"states"` are overwritten and the state dots will **not** appear in the UI.

> **Schema Gotcha:** Unlike `manifest.json`, `plugin_initialized` strictly deserializes `states` as an array of `BridgeActionStateMeta` **objects** (`{ "label": "...", "default_icon": "..." }`), **not** plain strings.

```rust
BridgeActionMeta {
    action_id: format!("{PLUGIN_ID}::ToggleBulbAction"),
    action_name: "Toggle Bulb".into(),
    icon_path: String::new(),
    icon_name: "display-brightness-symbolic".into(),
    supports_key: true,
    supports_dial: false,
    supports_touchscreen: false,
    supports_touch_strip: false,
    states: vec![
        BridgeActionStateMeta {
            label: "Off".into(),
            default_icon: resolve_asset(&plugin_dir, "bulb_off.png").unwrap_or_default(),
        },
        BridgeActionStateMeta {
            label: "On".into(),
            default_icon: resolve_asset(&plugin_dir, "bulb_on.png").unwrap_or_default(),
        },
    ],
    show_labels: true,
    editable_labels: None,
    show_in_sidebar: true,
}
```

- Ballista's Inspector currently renders **2 state dots** (`State 1` = index `0`, `State 2` = index `1`, with hover tooltips `"State 1 — Off"` and `"State 2 — On"`) on **Key** slots only (dials and Touch Strips are single-state).
- When `plugin_initialized` declares `states.len() > 1`, Ballista **automatically upgrades existing saved keys** in user profiles to 2 states — users do not have to delete and re-drag their keys.

### Step 3 — Populate Default Previews for Both States via `set_media`

On `create_action` (and when handling `refresh_slot`), send the default icon for **both** State `0` and State `1` using the optional `"state"` field on `set_media`:

```rust
// Populates State 0 (Off) and State 1 (On) resting previews in Ballista's Appearance panel:
emitter.set_media_for_state(slot, 0, &bulb_off_path, Some(1.0));
emitter.set_media_for_state(slot, 1, &bulb_on_path, Some(1.0));
```

Why this matters:
- Clicking either state dot in Ballista's Inspector immediately previews the correct Off or On default icon (even if you dynamically render icons into `$BALLISTA_CACHE_DIR` rather than shipping static files).
- Ballista **never overwrites** a state where the user picked a custom icon (`custom_icon_override == true`), and writing to the inactive state does **not** cause canvas/hardware flicker.

### Step 4 — Switch Active State with `set_state`

Whenever the live state changes (key press, WebSocket/IPC push, polling update), emit `set_state`:

```rust
let live_state = if bulb_is_on { 1 } else { 0 };
emitter.set_state(slot, live_state);
```

This single event:
1. Moves the active dot in Ballista's Inspector UI in real time.
2. Switches the LCD key & Studio Canvas to State `0` or State `1` — automatically displaying the user's custom icon (or GIF!) if they customized that state, or your default icon otherwise.
3. Mirrors properly onto parent **Multi-Action** keys when **"Use Action Icon"** is enabled.

### Combining Multi-State Keys with Live `SetFrame` Rendering

If your action also renders dynamic visuals or one-shot animations via `set_frame` (like Discord Mute or OBS Record):
1. Still populate State `0` and State `1` resting previews via `set_media_for_state` on `create_action` and `refresh_slot`.
2. Emit `emitter.set_state(slot, live_state)` whenever the binary state changes.
3. Emit `set_frame` for live frames — Ballista automatically **suppresses `set_frame`** on any state where the user chose a custom icon (`custom_icon_override == true`), while rendering your live frames on states using the default icon!

### Supporting "Reset Icon" (`refresh_slot`)

When a user clears their custom icon via **Appearance → Reset Icon**, Ballista clears `custom_icon_override` and sends `{"cmd":"refresh_slot","slot":"<slot>"}`. Handle `refresh_slot` by re-emitting `set_media_for_state` for both states, `set_state`, and any live frame so the key immediately restores its default artwork.

### Controlling Label Visibility & Inspector Controls (`show_labels` & `editable_labels`, Ballista v0.2.10+)

Each action in `manifest.json` and `BridgeActionMeta` (`plugin_initialized`) can optionally control whether Ballista shows default titles and exposes the **Appearance → Label & Font** rows in the Inspector. Both fields are optional and 100% backwards-compatible (older Ballista versions safely ignore unknown fields):

| Fields in `BridgeActionMeta` / `manifest.json` | Behavior | Best Used For |
| :--- | :--- | :--- |
| *(omit both — default)* | **Standard:** Default title & `set_label` shown; Inspector Label & Font controls visible and editable. | Standard buttons (e.g., Home Assistant Light where users can rename `light.living_room...` → `"Living Room"`), Discord, Music Assistant |
| `"show_labels": false` | **Self-Rendered:** No default title on drop and Inspector Label & Font rows **hidden** (matches built-in Clock / System Metrics / Volume Control; `editable_labels` inherits `false`). Explicit plugin `set_label` calls still render if emitted. | Self-rendered cards drawing their own text inside PNG/`set_frame` (Weather, VU meters, gauges, thermostats) |
| `"show_labels": false, "editable_labels": true` | **Clean Default, User-Editable:** Starts with **no label** on drop (`show_title = false`), while keeping Inspector Label & Font rows **visible** so users can optionally add or edit a custom label. | Clean icon-only keys where users may still want to type a custom label in Appearance |
| `"show_labels": true, "editable_labels": false` | **Read-Only Plugin Label:** Plugin renders labels via `set_label`, while Inspector Label & Font rows stay hidden so users don't accidentally override live plugin readouts. | Plugin-owned dynamic status badges |

> **Tip:** Declare `"show_labels"` (and optional `"editable_labels"`) in **both** `manifest.json` and `BridgeActionMeta` in `plugin_initialized` so the policy is active immediately on startup and stays authoritative once initialized.
>
> *(Python StreamController plugins can also set `show_labels = False` and optional `editable_labels = True/False` on their `ActionHolder` or `ActionBase` subclass.)*

### Hiding Internal Folder Sub-Actions (`show_in_sidebar`)

When a plugin creates folder contents via [`open_folder` or `create_folder`](#9-host-side-plugin-folders-open_folder-close_folder-create_folder), you often want internal sub-actions (such as `HomeAssistant::EntityToggle` or `HomeAssistant::RoomDimmer`) registered so Ballista knows their `show_labels`, `editable_labels`, `states`, and surface capabilities — **without cluttering the right-hand Actions sidebar**.

Set `"show_in_sidebar": false` on those sub-actions in both `manifest.json` and `BridgeActionMeta` (`plugin_initialized`). The field defaults to `true`, so existing plugins need no changes.

### Simultaneous Multi-Position & Per-State Labels (`top`, `center`, `bottom`, Ballista v0.2.11+)

Every key and dial supports **three independent simultaneous label positions** (`"top"`, `"center"`, and `"bottom"`), each with its own text, visibility (`👁`), font, size, color, and user-override lock. Optional `state` and `all_states` targeting on `set_label` requires **Ballista v0.2.11+** (older hosts safely ignore unknown fields).

For example, a 2-state **Home Assistant Light** action can display the light's name on **Top** across both states while showing per-state `"OFF"` / `"ON"` status on **Bottom**:

```rust
// Shared light name on Top across State 0 (Off) and State 1 (On):
emitter.set_label_all_states(slot, "top", "Living Room", None, Some(11), None);

// Pre-populate per-state Bottom status labels (zero flicker on inactive states):
emitter.set_label_for_state(slot, 0, "bottom", "OFF", Some("#94a3b8"), Some(12), None);
emitter.set_label_for_state(slot, 1, "bottom", "ON", Some("#4ade80"), Some(12), None);
```

- **Per-slot override protection:** If the user edits **Top** in Ballista's Inspector (e.g., renaming `light.living_room_overhead` → `"Living Room"`), only **Top** is locked as a user override — your plugin can keep updating **Bottom** (`"OFF"` ↔ `"ON"`) live.
- **Explicit hide protection:** If the user clicks the Inspector eye (`👁`) toggle to hide **Bottom**, future `set_label` calls still update its stored text while respecting the user's hidden choice.
- **Auto-reveal on icon-backed actions:** On normal (`show_labels: true`) actions that ship a default icon asset, emitting a non-empty `set_label` automatically reveals that position unless the user explicitly hid it.

---

## 4. Multi-Device Slots, Multi-Action Virtual Slots & Atomic File Caching

Ballista supports multiple Stream Decks simultaneously and scopes every slot string by device key:

| Target | Example `slot` String |
| :--- | :--- |
| Key on a device | `usb:AL12345::key_0` or `lan:192.168.1.50::key_4` |
| Dial / per-dial touchscreen | `usb:AL12345::dial_0` |
| Panoramic Touch Strip | `usb:AL12345::touchscreen` |
| Multi-Action virtual step | `usb:AL12345::key_2::multi_<step_id>` |

### Best Practices

- **Treat `slot` as an opaque HashMap key** — never hardcode `"key_0"` or assume a single device. Multi-Action virtual slots automatically work out of the box when you key by the full `slot` string.
- **Detecting surface type from `slot`:**
  ```rust
  fn is_dial_slot(slot: &str) -> bool {
      slot.contains("::dial_") || slot.contains("::touch_") || slot.starts_with("dial_")
  }

  fn action_stem(action_id: &str) -> &str {
      action_id.rsplit("::").next().unwrap_or(action_id)
  }
  ```
- **Handle `clear_device_actions`:** When a device switches pages, changes profiles, or disconnects, Ballista sends `{"cmd":"clear_device_actions","slot":"<device_key>"}`. Remove only slots belonging to that device:
  ```rust
  let prefix = format!("{device_key}::");
  slots.retain(|s, _| !s.starts_with(&prefix));
  ```
- **Atomic cache writes for `set_media`:** When writing dynamically generated PNGs into `$BALLISTA_CACHE_DIR`, sanitize `slot` (replacing `:` and non-alphanumerics with `_`) and write to a `.tmp.png` file before `std::fs::rename` so Ballista never reads a half-written image:
  ```rust
  let safe: String = key.chars()
      .map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '_' })
      .collect();
  let tmp = cache_dir.join(format!("{safe}.tmp.png"));
  let dst = cache_dir.join(format!("{safe}.png"));
  std::fs::write(&tmp, png_bytes)?;
  std::fs::rename(&tmp, &dst)?;
  ```

---

## 5. Inbound Commands (Ballista → Plugin)

Every command arrives as one JSON object on `stdin` with `"cmd"`:

| `cmd` | Key Fields | When Sent / Expected Behavior |
| :--- | :--- | :--- |
| `"init_plugin"` | `plugin_id`, `plugin_path` | Sent once on launch (and on plugin reload). Emit `plugin_initialized` with all action metadata. |
| `"create_action"` | `slot`, `plugin_id`, `action_id`, `settings`, `rows?`, `cols?`, `key_width?`, `key_height?`, `strip_width?`, `strip_height?`, `dial_count?` | Action placed on active page or profile loaded. Store slot state (and optional deck grid/resolution metadata added in v0.1.18+), proactively emit `action_config_rows`, and render initial visuals (`set_media` / `set_state` / `set_frame`). |
| `"destroy_action"` | `slot` | Action deleted or replaced. Remove slot and stop any slot-specific timers/subscriptions. |
| `"clear_device_actions"` | `slot` *(contains `device_key`)* | Device changed page/profile or disconnected. Drop all slots starting with `"{device_key}::"`. |
| `"device_sleep"` | `slot` *(contains `device_key`)*, `sleeping` (`bool`) | *(v0.1.18+)* Sent when a deck sleeps/wakes, the desktop screen locks/unlocks, or the system suspends/resumes. Pause active `set_frame` animation timers for `"{device_key}::*"` while `sleeping == true` so your plugin uses 0% CPU while asleep. |
| `"update_action_settings"` | `slot`, `settings` | Persisted settings updated externally (e.g. profile reload). Replace slot settings and re-render. |
| `"refresh_slot"` | `slot` | User clicked **Reset Icon** in Appearance. Re-emit default `set_media` (for all states), `set_state`, and live frame. |
| `"get_action_config_rows"` | `slot` | Inspector opened for this slot. Emit `action_config_rows`. |
| `"set_action_config_row"` | `slot`, `index`, plus `selected?` / `active?` / `text?` / `color?` / `value?` | User modified a control in Action Settings. Update settings, emit `set_settings` to persist in profile, re-render slot, and re-emit `action_config_rows` if options/visibility changed. |
| `"trigger_action_config_button"` | `slot`, `index`, `trigger_button: true` | User clicked a `ButtonRow` or `CalloutRow` button in Action Settings. |
| `"get_plugin_settings_rows"` | `plugin_id` | User opened global **Plugin Settings (`⚙`)**. Emit `plugin_settings_rows`. |
| `"set_plugin_settings_row"` | `plugin_id`, `index`, plus `selected?` / `active?` / `text?` / `color?` / `value?` | User modified a global plugin setting. Persist to `$BALLISTA_DATA_DIR/settings.json`. |
| `"trigger_plugin_settings_button"` | `plugin_id`, `index`, `trigger_button: true` | User clicked a `ButtonRow` in global Plugin Settings. |
| `"key_event"` | `slot`, `event` | Physical or Canvas key interaction (see exact hold sequence below). |
| `"dial_event"` | `slot`, `event`, `delta?`, `norm_x?`, `norm_y?` | Per-dial interaction: `"turn"` (`delta` negative CCW / positive CW), `"press"`, `"release"`, `"tap"` (`norm_x`, `norm_y` in `0.0..=1.0`). |
| `"touch_strip_event"` | `slot`, `event`, `dial_index?`, `delta?`, `x?`, `y?`, `norm_x?`, `norm_y?`, `is_long?` | Exclusive panoramic Touch Strip interaction: `"dial_turn"`, `"dial_press"`, `"dial_release"`, `"tap"`, `"long_tap"`, `"swipe_left"`, `"swipe_right"`. |
| `"file_picked"` | `slot`, `file_path` (`Option<String>`) | Result of `request_file_picker` (`None` if user cancelled). |
| `"theme_changed"` | `color` (`"#RRGGBB"`) | User changed Ballista/desktop accent color. Update stored accent and re-render accent-tinted slots. |
| `"shutdown"` | `plugin_id?` | Ballista is exiting or hot-restarting your plugin. Flush state and exit `main()`. |

### Exact `key_event` Hold Detection Sequence

Ballista runs a built-in **500 ms** hold timer for every key slot:

1. **Key pressed:** Immediately sends `"down"`.
2. **Short press (released `< 500 ms`):** Sends `"up"`, immediately followed by `"short_up"`.
3. **Long press (held `>= 500 ms`):**
   - At 500 ms while still held: sends `"hold_start"`.
   - When released: sends `"up"`, immediately followed by `"hold_stop"` (`"short_up"` is **suppressed**).

> **Tip:** If an action supports both tap and hold (e.g., short press toggles, hold resets), trigger the tap action on `"short_up"` and the hold action on `"hold_start"` so holding never accidentally fires the tap action first! For instant actions without hold behavior (like Push-to-Talk or quick toggles), use `"down"` (and `"up"` for PTT release).

---

## 6. Outbound Events (Plugin → Ballista)

Write one JSON object per line to `stdout` with `"event"`:

| `event` | Fields | Description |
| :--- | :--- | :--- |
| `"plugin_initialized"` | `plugin_id`, `plugin_name`, `has_settings`, `selector_icon_path`, `selector_icon_name`, `actions: Vec<BridgeActionMeta>` | Registers the plugin and all actions (including `states`, surface caps, `show_labels` / `editable_labels`, and optional `show_in_sidebar`). |
| `"plugin_init_error"` | `plugin_id`, `error`, `traceback?` | Reports a fatal startup error to Ballista. |
| `"set_media"` | `slot`, `media_path`, `size?`, `valign?`, `halign?`, `state?`, `transition?` | Sets a static PNG/SVG/JPEG/WebP or animated **GIF / WebP / APNG** (up to 240 frames) for the active state or a specific `state: 0 \| 1`. Optional `transition` *(v0.1.18+)* smoothly animates static image swaps on the host. Skips states with `custom_icon_override`. |
| `"set_frame"` | `slot`, `data` *(base64)*, `format?` (`"rgba"` \| `"png"` \| `"jpeg"`), `width?`, `height?`, `x?`, `y?`, `transition?` | Streams a zero-disk live frame directly to Canvas + Stream Deck hardware. `"rgba"` requires `width` & `height` (`len == width * height * 4`). Optional `(x, y)` pushes a partial dirty-rect onto a Touch Strip. Optional `transition` *(v0.1.18+)* triggers a host-driven 60 FPS Canvas / ~30 FPS hardware transition from the slot's previous frame. Automatically skipped when `custom_icon_override` is active on keys/dials. |
| `"set_state"` | `slot`, `state` (`0` \| `1`) | Switches a multi-state key's active state, updating the Inspector dots, Canvas, and hardware. |
| `"set_label"` | `slot`, `text`, `position?` (`"top"` \| `"center"` \| `"bottom"`), `color?` (`"#RRGGBB"` or `[r,g,b]`), `font_size?`, `font_family?`, `state?` (`0` \| `1`, *v0.2.11+*), `all_states?` (`bool`, *v0.2.11+*) | Updates one of the 3 simultaneous label positions on the active state, a specific `state`, or across `all_states` (respects per-slot user text & visibility overrides). Pass `text: ""` to clear. |
| `"set_background_color"` | `slot`, `color` (`"#RRGGBB"` or `[r,g,b]`) | Sets the key/dial background fill color (skipped if `custom_icon_override` is active). |
| `"set_settings"` | `slot`, `settings` *(JSON map)* | Persists per-slot settings inside the user's Ballista profile. |
| `"action_config_rows"` | `slot`, `rows: Vec<BridgeConfigRow>` | Renders native GTK4 controls inside the Inspector's **Action Settings** tab. |
| `"plugin_settings_rows"` | `plugin_id`, `rows: Vec<BridgeConfigRow>` | Renders native controls inside the global **Plugin Settings (`⚙`)** dialog. |
| `"highlight_dials"` | `slot?`, `dials: Vec<usize>` | Highlights specific rotary dials on Ballista's Studio Canvas (pass `[]` to clear). |
| `"set_brightness"` | `slot?`, `brightness?` (`0..=100`), `delta?` (`i16`) | Adjusts hardware backlight brightness for the slot's device. |
| `"request_file_picker"` | `slot`, `current_path`, `title` | Opens a native GTK4 image picker (`*.png`, `*.apng`, `*.jpg`, `*.jpeg`, `*.webp`, `*.gif`); result returns in `cmd: "file_picked"`. |
| `"open_folder"` | `slot`, `folder_id?`, `folder_name`, `slide_to_exit?`, `pages?` / `items?`, `dials?`, `touchscreen?` | Opens (or live-refreshes in place) a transient, plugin-managed dynamic folder on the deck owning `slot` — zero `profiles.json` writes and zero restarts (see [Section 9](#9-host-side-plugin-folders-open_folder-close_folder-create_folder)). |
| `"close_folder"` | `slot`, `folder_id?` | Closes the currently open transient folder if owned by the calling plugin. |
| `"create_folder"` | `slot`, `folder_name`, `folder_color?`, `icon_path?`, `icon_scale?`, `slide_to_exit?`, `open_immediately?`, `pages?` / `items?`, `dials?`, `touchscreen?` | Permanently converts the calling plugin's key `slot` into a real, user-editable `ballista.folder` populated with the plugin's own actions and persists atomically with zero restarts. |
| `"show_error"` / `"hide_error"` | `slot`, `duration?` *(seconds)* | Reports/clears an action error state in Ballista logs. |
| `"notification"` | `icon`, `title`, `body` | Logs/emits a plugin status notification. |

### Animations, Host-Driven Transitions & Hardware Limits (v0.1.18+ / v0.1.19+)

Ballista gives plugin developers **three tiers of animation** depending on how much control you need. Set `"min_ballista_version": "0.1.18"` in `manifest.json` for the base transition set, animated WebP/APNG, `device_sleep`, and grid/key resolution metadata — or `"0.1.19"` if your plugin relies on the 12 horizontal/vertical **Carousel**, **Deep Z-Rise Peel**, and **3D Deck Shuffle** transitions (older Ballista hosts safely ignore unknown transition kinds and fall back to an instant swap).

#### 1. Zero-Effort Host-Driven Transitions (`transition` on `set_frame` & `set_media`)
For multi-page keys, dial carousels, flip cards, toggle pops, scene switches, or metric refreshes, emit **one single destination frame** with `"transition"` and let Ballista composite the in-between frames at **60 FPS on Studio Canvas** and **~30 FPS on Stream Deck hardware** with zero extra IPC traffic and `0%` plugin CPU.

##### Visual Gallery (Generic `Card 1` / `Card 2` / `Card 3` on Keys & Dials)

**Horizontal Transitions (`slide_*`, `carousel_*`, `deck_*`, `shuffle_*`):**

![Ballista Horizontal Host Transitions](./assets/transitions-horizontal.gif)

**Vertical Transitions (`slide_*`, `carousel_*`, `deck_*`, `shuffle_*`):**

![Ballista Vertical Host Transitions](./assets/transitions-vertical.gif)

**Utility & Effects (`crossfade`, `pop`, `flip_x`, `flip_y`, `wipe_up`, `wipe_right`):**

![Ballista Utility Host Transitions](./assets/transitions-utility.gif)

##### Supported Transition Kinds (22 Total)

| Family | `"kind"` Values | Default Duration | Min Host | Best Used For |
| :--- | :--- | :---: | :---: | :--- |
| **Basic Slide** | `"slide_left"`, `"slide_right"`, `"slide_up"`, `"slide_down"` | `220 ms` | `0.1.18` | Minimal edge-to-edge slide when you want a simple, lightweight transition |
| **Carousel** | `"carousel_left"`, `"carousel_right"`, `"carousel_up"`, `"carousel_down"` | `220 ms` | `0.1.19` | Multi-page Stream Deck + dials & keys with rounded cards, dark gutter, and subtle `96%` scale dip |
| **Deep Z-Rise Peel** | `"deck_left"`, `"deck_right"`, `"deck_up"`, `"deck_down"` | `300 ms` | `0.1.19` | Tactile two-beat peel: top card slides off with a soft shadow while the deep `70%` rear card surges forward |
| **3D Deck Shuffle** | `"shuffle_left"`, `"shuffle_right"`, `"shuffle_up"`, `"shuffle_down"` | `320 ms` | `0.1.19` | Physical back-to-front card swap: cards separate, flip Z-order mid-flight, and sweep the rear card in front |
| **Utility & Effects** | `"crossfade"` (`"fade"`), `"pop"` (`"zoom"`), `"flip_x"`, `"flip_y"`, `"wipe_up"`, `"wipe_right"` | `220 ms` | `0.1.18` | Metric updates, toggle feedback, 3D card flips, and feathered curtain reveals |

Pass `None` for `duration_ms` to automatically use Ballista's tuned default duration per family (`220` / `300` / `320 ms`), or pass `Some(ms)` (clamped by the host to `60..=1500` ms).

##### How to Use — Generic Multi-Page Key (`Card 1 → Card 2 → Card 3`)

```rust
use crate::protocol::BridgeTransition;

// 1. Key press advances forward: Card 1 -> Card 2 -> Card 3 -> Card 1
fn on_key_down(slot: &str, page: &mut usize, emitter: &HostEmitter) {
    *page = (*page + 1) % 3;
    let rgba = render_generic_key_card(*page); // 120×120 RGBA8888 ("Card 1", "Card 2", "Card 3")

    // Pass `None` to use the built-in 320 ms default for 3D Deck Shuffle
    // (or swap `"shuffle_left"` for `"deck_left"`, `"carousel_left"`, or `"slide_left"`).
    emitter.set_frame_rgba_with_transition(
        slot,
        120,
        120,
        &rgba,
        BridgeTransition::new("shuffle_left", None),
    );
}

// 2. Returning home (e.g. after an auto-return idle timer) reverses smoothly right:
fn return_key_home(slot: &str, page: &mut usize, emitter: &HostEmitter) {
    *page = 0;
    let rgba = render_generic_key_card(0);
    emitter.set_frame_rgba_with_transition(
        slot,
        120,
        120,
        &rgba,
        BridgeTransition::new("shuffle_right", None),
    );
}
```

##### How to Use — Generic Stream Deck + Dial (`Card 1 ↔ Card 2 ↔ Card 3`)

```rust
use crate::protocol::BridgeTransition;

// Rotating CW (`delta > 0`) slides forward; CCW (`delta < 0`) slides backward.
// For vertical rolling dials, swap `"carousel_left"` / `"carousel_right"` for
// `"carousel_up"` / `"carousel_down"` (or `"deck_up"` / `"deck_down"` / `"shuffle_up"` / `"shuffle_down"`).
fn on_dial_turn(slot: &str, page: &mut usize, delta: i32, emitter: &HostEmitter) {
    let prev = *page;
    let next = (prev as i32 + delta).clamp(0, 2) as usize;
    if next == prev {
        return; // Already at first/last card — avoid redundant transition
    }
    *page = next;
    let rgba = render_generic_dial_card(next); // 200×100 RGBA8888

    let kind = if next > prev { "carousel_left" } else { "carousel_right" };
    emitter.set_frame_rgba_with_transition(
        slot,
        200,
        100,
        &rgba,
        BridgeTransition::new(kind, None),
    );
}

// Pressing the dial while on Card 2 or Card 3 glides back to Card 1:
fn on_dial_press(slot: &str, page: &mut usize, emitter: &HostEmitter) {
    if *page > 0 {
        *page = 0;
        let rgba = render_generic_dial_card(0);
        emitter.set_frame_rgba_with_transition(
            slot,
            200,
            100,
            &rgba,
            BridgeTransition::new("carousel_right", None),
        );
    }
}
```

##### Using `set_media_with_transition` (Ping-Pong Cache File Pattern)

If your plugin renders PNG files into `$BALLISTA_CACHE_DIR` and emits `set_media_with_transition` instead of `set_frame_*` (for example, to preserve resting thumbnails on disk like **[Ballista Weather](https://github.com/oparada1988/Ballista-Weather)**), **alternate two filenames per slot** (`_a.png` ↔ `_b.png`):

```rust
// Flipping between two filenames keeps the outgoing PNG intact on disk so Ballista's host
// compositor can decode the true previous image even on the very first transition after load.
slot_state.file_toggle = !slot_state.file_toggle;
let suffix = if slot_state.file_toggle { "b" } else { "a" };
let path = cache_dir.join(format!("card_{sanitized_slot}_{suffix}.png"));
write_png_atomic(&path, &png_bytes)?;

emitter.set_media_with_transition(
    slot,
    &path.to_string_lossy(),
    Some(1.0),
    BridgeTransition::new("carousel_left", None),
);
```

> **Tip (`set_frame` vs. `set_media`):** Prefer `set_frame_rgba_with_transition` / `set_frame_png_with_transition` for zero disk I/O (Ballista automatically caches the slot's previous frame in RAM from frame 1). Use ping-pong `set_media_with_transition` when you also want resting PNG thumbnails persisted in the user's profile.
>
> **Real-World Reference:** See **[Ballista Weather](https://github.com/oparada1988/Ballista-Weather)** (`src/main.rs`) for a complete production example combining `shuffle_left` / `shuffle_right` on multi-page LCD keys, `carousel_left` / `carousel_right` on 2-day and 1-day Stream Deck + forecast dials, ping-pong cache PNGs, idle auto-return, and `device_sleep`-aware periodic auto-scroll tours.
>
> **Mid-Flight Interruption Blending:** If a user turns a dial or presses a button rapidly while a transition is still mid-flight, Ballista automatically captures the exact in-flight pixel state and blends seamlessly into the new destination without snapping.

#### 2. Full-Alpha Animated GIF, WebP & APNG (`set_media`)
Pass any multi-frame **`.gif`**, animated **`.webp`**, **`.apng`**, or animated **`.png`** (up to 240 frames) to `set_media` — Ballista decodes and loops it smoothly across hardware keys, Touch Strip wallpapers, Studio Canvas, and Inspector previews with full alpha transparency composited cleanly over hardware black.

#### 3. Custom Procedural & Spring Animations (`set_frame`)
For custom particle bursts, audio spectrum visualizers, fluid gauges, scrolling tickers, or multi-key matrix choreography (using `rows`, `cols`, `key_width`, `key_height` from `create_action`):

- **Hardware throughput limits:** Stream Deck USB HID endpoints comfortably sustain **25–30 FPS per LCD key**, **~30 FPS per `200×100` dial segment**, and **~20–25 FPS for a full `800×100` / `1200×100` Touch Strip** (use dirty-rect `(x, y)` partial updates on Touch Strips whenever only one dial region is animating).
- **Avoid idle frame loops (0 FPS when idle):** Only emit `set_frame` when state actually changes or during an active animation burst, then stop ticking once settled.
- **Respect `device_sleep`:** When `cmd: "device_sleep"` arrives with `sleeping: true`, pause animation timers for that device prefix (`"{device_key}::"`) until `sleeping: false` arrives.
- **Pre-render & blit for silky scrolling:** When animating cards with text or vector paths (like Ballista's built-in Calendar), cache rendered card RGBA pixel buffers and blit/offset them per frame rather than re-shaping fonts at 30 FPS.
- **Recommended render sizes:** Match `key_width × key_height` from `create_action` (or **`120×120`** default for keys), **`200×100`** for per-dial cards, and **`strip_width × strip_height`** (`800×100` / `1200×100`) for panoramic Touch Strips. Emit RGBA (or RGBA PNG) with transparency so Ballista composites automatically over custom key colors or sliced Touch Strip wallpapers.

---

## 7. Declarative Inspector & Plugin Settings (`BridgeConfigRow`)

You never link GTK4 in your plugin. Instead, emit a `Vec<BridgeConfigRow>` where each row has a stable `index` (`0, 1, 2, ...`):

| `type` (`row_type`) | Key Fields Read | Callback Sent Back | Action Inspector | Plugin Settings (`⚙`) |
| :--- | :--- | :--- | :---: | :---: |
| `"EntryRow"` | `title`, `text`, `editable`, `sensitive` | `set_*_row` → `text` | Yes | Yes |
| `"PasswordRow"` | `title`, `text`, `editable`, `sensitive` | `set_*_row` → `text` | Yes | Yes |
| `"SwitchRow"` | `title`, `subtitle`, `active`, `sensitive` | `set_*_row` → `active` | Yes | Yes |
| `"ComboRow"` | `title`, `options`, `selected`, `sensitive` *(auto-searchable when >8 items)* | `set_*_row` → `selected` | Yes | Yes |
| `"SpinRow"` | `title`, `value`, `min`, `max`, `step`, `digits`, `sensitive` | `set_*_row` → `value` | Yes | Yes |
| `"ScaleRow"` | `title`, `value`, `min`, `max`, `step`, `digits`, `sensitive` | `set_*_row` → `value` | Yes | Yes |
| `"ColorRow"` | `title`, `subtitle`, `color` (`#RRGGBB` / `#RRGGBBAA`), `sensitive` | `set_*_row` → `color` (`#rrggbb`) | Yes | Yes |
| `"ButtonRow"` | `title`, `subtitle`, `button_label` / `button_icon`, `suggested`, `sensitive` | `trigger_*_button` → `index` | Yes | Yes |
| `"ActionRow"` | `title`, `subtitle` *(read-only status/info row)* | *(none)* | Yes | Yes |
| `"SegmentedRow"` | `title`, `subtitle`, `options`, `selected`, `sensitive` | `set_action_config_row` → `selected` | Yes | — |
| `"FontRow"` | `title`, `subtitle`, `text` *(Pango desc, e.g. `"Sans Bold 16"`)*, `sensitive` | `set_action_config_row` → `text` | Yes | — |
| `"ExpanderRow"` | `title`, `subtitle`, `expanded`, `depth`, `sensitive` | `set_action_config_row` → `active: !expanded` | Yes | — |
| `"SectionHeader"` | `title`, `depth` | *(none)* | Yes | — |
| `"CalloutRow"` | `title`, `subtitle`, `button_icon`, `button_label?`, `suggested`, `sensitive` | `trigger_action_config_button` *(if `button_label` set)* | Yes | — |

### Tips for Smooth Inspector UX

- **Proactively emit `action_config_rows` at the end of `create_action`** so the Inspector populates immediately when an action is dropped onto a slot.
- **Label-free standalone rows (`title: ""`):** Leave `title` empty (`""`) on a standalone row (such as a `ButtonRow`) to align the control neatly under the right-hand input column without rendering a stray `":"`.
- **Inline companion controls (`inline: true`, Ballista v0.1.17+):** Set `inline: true` on a row (commonly a `ButtonRow` with `title: ""`) to place it directly to the right of the preceding row — for example, pairing a dropdown with an **Enable** / **Disable** / **Refresh** button:
  ```rust
  let mut r0 = BridgeConfigRow::new(0, "ComboRow", "Available Devices");
  r0.options = devices.clone();
  r0.selected = selected_idx;

  let mut r1 = BridgeConfigRow::new(1, "ButtonRow", "");
  r1.button_label = "Enable".into();
  r1.suggested = true;
  r1.inline = true; // renders right beside "Available Devices" (capped at 1 inline item per row)
  ```
  - Ballista enforces a **1 inline companion per row** cap so plugins never create horizontal scrollbars; each inline control still keeps its own `index`, `sensitive`, `suggested`, and callback (`trigger_action_config_button` / `set_action_config_row`).
  - In global **Plugin Settings (`⚙`)** and Multi-Action step dialogs, an inline `ButtonRow` attaches cleanly as a suffix button onto the preceding Libadwaita row.
- **Collapsible sections (`ExpanderRow`):** Place child rows directly below the `ExpanderRow` with `depth: 1` (or higher) and `visible: is_expanded`. When `set_action_config_row` arrives for the expander's `index` with `active: Some(next_expanded)`, store the flag and re-emit `action_config_rows`.
- **Keep `index` stable across visibility toggles:** Always assign fixed logical indices (or match by row index) even when rows have `visible: false`, so Ballista can diff widgets in-place without losing text cursor focus while typing!

---

## 8. Exclusive Panoramic Touch Strip Actions (`touch_strip`)

To claim the entire Stream Deck + (`800×100`, 4 dials) or Stream Deck + XL (`1200×100`, 6 dials) Touch Strip:

1. Set `"min_ballista_version": "0.1.16"` and `"surfaces": ["touch_strip"]` in `manifest.json`.
2. In `plugin_initialized`, set `supports_touch_strip: true` (`supports_key: false, supports_dial: false, supports_touchscreen: false`).
3. In `create_action`, store `strip_width` (`800` or `1200`), `strip_height` (`100`), and `dial_count` (`4` or `6`).
4. Render full-strip RGBA/PNG frames via `set_frame` (`x: None, y: None` — Ballista handles Stream Deck + XL 90° CCW hardware rotation automatically!) or push fast partial dirty-rect updates with `x: Some(rx), y: Some(ry)`.
5. Handle `cmd: "touch_strip_event"` for `"dial_turn"`, `"dial_press"`, `"dial_release"`, `"tap"`, `"long_tap"`, `"swipe_left"`, and `"swipe_right"`.

---

## 9. Host-Side Plugin Folders (`open_folder`, `close_folder`, `create_folder`)

Native plugins never need to restart Ballista or edit `profiles.json` to present multi-key subpages. Ballista exposes **two host-mediated folder modes** over JSONL IPC (available in Ballista `v0.6.1+`), sharing the same validated page schema:

| Mode | Events | Parent Key Behavior | Stored in `profiles.json`? | Best Used For |
| :--- | :--- | :--- | :---: | :--- |
| **Dynamic Live Folder** | `open_folder`, `close_folder` | Parent key **stays** your plugin action (showing live summary stats & Inspector config) | **No** (transient, in-memory) | **Home Assistant Rooms**, Govee/Hue rooms, Music Assistant playlists, live device lists that change over time |
| **Persistent Starter Folder** | `create_folder` | Parent key is **replaced** by a real `ballista.folder` that users can customize, rename, or rearrange | **Yes** (atomic save, zero restart) | Setup wizards, customizable starter pages (e.g., an OBS Streaming Deck or Monitor Inputs starter folder) |

### Example 1: Dynamic Live Room Folder (`open_folder` with Auto-Pagination)

Suppose you build a **Home Assistant** plugin where a single **Room** key (`Living Room`) displays live room telemetry (`"3/5 on · 72°F"`) on the main page. When pressed, it opens a transient live folder containing every light, switch, and scene in that room — plus rotary dials on Stream Deck + / + XL!

1. **Register internal sub-actions with `show_in_sidebar: false`:**
   ```rust
   actions: vec![
       // Visible in Ballista's Actions sidebar:
       BridgeActionMeta {
           action_id: format!("{PLUGIN_ID}::Room"),
           action_name: "Room".into(),
           icon_name: "go-home-symbolic".into(),
           icon_path: String::new(),
           supports_key: true,
           supports_dial: false,
           supports_touchscreen: false,
           supports_touch_strip: false,
           states: Vec::new(),
           show_labels: false,
           editable_labels: None,
           show_in_sidebar: true,
       },
       // Internal folder-only sub-actions (hidden from sidebar, full metadata preserved):
       BridgeActionMeta {
           action_id: format!("{PLUGIN_ID}::EntityToggle"),
           action_name: "Entity".into(),
           icon_name: "display-brightness-symbolic".into(),
           icon_path: String::new(),
           supports_key: true,
           supports_dial: false,
           supports_touchscreen: false,
           supports_touch_strip: false,
           states: vec![
               BridgeActionStateMeta { label: "Off".into(), default_icon: String::new() },
               BridgeActionStateMeta { label: "On".into(), default_icon: String::new() },
           ],
           show_labels: true,
           editable_labels: Some(false),
           show_in_sidebar: false,
       },
       BridgeActionMeta {
           action_id: format!("{PLUGIN_ID}::RoomDimmer"),
           action_name: "Room Dimmer".into(),
           icon_name: "display-brightness-symbolic".into(),
           icon_path: String::new(),
           supports_key: false,
           supports_dial: true,
           supports_touchscreen: true,
           supports_touch_strip: false,
           states: Vec::new(),
           show_labels: false,
           editable_labels: None,
           show_in_sidebar: false,
       },
   ]
   ```

2. **Emit `open_folder` on `key_event` (`"short_up"` or `"down"`):**
   Use the flat **`items`** array whenever you want Ballista to **automatically flow keys across any Stream Deck grid** (Mini, +, MK.2, XL, + XL, Studio) and **auto-paginate up to 10 pages** while automatically placing Ballista's `Back` button on Key `0` of every page:

   ```json
   {
     "event": "open_folder",
     "slot": "CL26L3A07425::key_3",
     "folder_id": "ha_area:living_room",
     "folder_name": "Living Room",
     "slide_to_exit": false,
     "items": [
       {
         "action_id": "com_dev_HomeAssistant::EntityToggle",
         "action_name": "Ceiling",
         "title": "Ceiling",
         "settings": { "entity_id": "light.living_room_ceiling" }
       },
       {
         "action_id": "com_dev_HomeAssistant::EntityToggle",
         "action_name": "Floor Lamp",
         "title": "Floor Lamp",
         "settings": { "entity_id": "light.floor_lamp" }
       }
     ],
     "dials": {
       "0": {
         "action_id": "com_dev_HomeAssistant::RoomDimmer",
         "action_name": "Brightness",
         "settings": { "area_id": "living_room" }
       }
     }
   }
   ```

   - **Live in-place refresh:** If Home Assistant reports a new entity while `"ha_area:living_room"` is currently open, re-emit `open_folder` with the **same `folder_id`** — Ballista updates the folder's pages in place without pushing a duplicate stack frame or kicking the user out.
   - **Programmatic exit (`close_folder`):** After a one-shot pick (such as tapping a Scene or Playlist), emit `{"event":"close_folder","slot":"<slot>","folder_id":"ha_area:living_room"}` to return cleanly to the parent page.
   - **Zero `profiles.json` churn:** While inside a transient folder, `set_media`, `set_label`, `set_state`, and `set_settings` update live visuals & hardware with zero disk writes to `profiles.json`. The Canvas breadcrumb displays `·  Live`, and drag-drop/delete/add-page edits are safely locked while viewing a transient folder.

### Example 2: Persistent Editable Folder (`create_folder` with Explicit `pages`)

When you want exact per-slot placement across specific rows/columns and want the user to own and customize the resulting folder afterward, pass explicit **`pages`** to `create_folder`:

```json
{
  "event": "create_folder",
  "slot": "CL26L3A07425::key_5",
  "folder_name": "Streaming Starter",
  "folder_color": "#4da3ff",
  "icon_path": "/home/user/.local/share/ballista/plugins/com_dev_MyPlugin/assets/icon.png",
  "icon_scale": 80,
  "slide_to_exit": false,
  "open_immediately": true,
  "pages": [
    {
      "name": "Scenes",
      "keys": {
        "1": { "action_id": "com_dev_MyPlugin::Scene", "action_name": "Main", "settings": { "scene": "Main" } },
        "2": { "action_id": "com_dev_MyPlugin::Scene", "action_name": "BRB", "settings": { "scene": "BRB" } }
      },
      "dials": {
        "0": { "action_id": "com_dev_MyPlugin::Mixer", "action_name": "Mic", "settings": { "source": "Mic" } }
      }
    }
  ]
}
```

### Schema Reference (`BridgeFolderSlotSpec` & `BridgeFolderPageSpec`)

- **`BridgeFolderSlotSpec` fields:**
  - `action_id` *(required)* — Must belong to your own plugin (e.g., `"com_dev_MyPlugin::SubAction"`).
  - `action_name` *(optional)* — Display label fallback (defaults to the registered action name or stem).
  - `title` / `show_title` *(optional)* — Initial title text and visibility (inherits registered `show_labels` policy when omitted).
  - `icon_path` / `icon_scale` *(optional)* — Initial resting icon path and scale (`20..=100`).
  - `bg_color` *(optional)* — Optional `#RRGGBB` / `#RRGGBBAA` key background fill.
  - `settings` *(optional JSON map)* — Initial `raw_settings` delivered back to your plugin via `create_action` as soon as the folder opens.
- **`BridgeFolderPageSpec` fields:**
  - `name` *(optional)* — Custom page title (e.g., `"Lights"`, `"Climate"`).
  - `keys` *(map of `"1"` or `"key_1"` → `BridgeFolderSlotSpec`)* — Explicit key placements.
  - `dials` *(map of `"0"` or `"dial_0"` → `BridgeFolderSlotSpec`)* — Explicit dial placements.
  - `touchscreen` *(optional `BridgeFolderSlotSpec`)* — Panoramic Touch Strip action on touchscreen decks.
- **`pages` vs. `items`:** If `pages` is non-empty, Ballista uses your explicit page maps (up to 10 pages). If `pages` is omitted/empty, Ballista auto-flows `items` across available key slots (skipping Key `0` unless `slide_to_exit: true` on a touchscreen deck) across up to 10 pages and attaches top-level `dials` / `touchscreen` to Page 1.

### Host Security & Safety Guardrails

Ballista enforces strict containment on every folder event:
1. **Verified Sender Identity:** Ballista authenticates the calling plugin from its OS process handle — any self-reported `sender_plugin_id` in JSON is ignored.
2. **Slot Ownership:** `create_folder` requires `slot` to be owned by the calling plugin on the active persistent page. `open_folder` requires `slot` to be owned by the calling plugin (or `folder_id` to match an already-open transient folder owned by that same plugin).
3. **Same-Plugin Containment:** Every action inside `pages`, `items`, `dials`, and `touchscreen` MUST belong to the calling plugin. Requests attempting to inject `ballista.*`, `system`, or another plugin's actions are rejected outright.
4. **Always Escapable & Bounded:** Ballista automatically places `ballista.folder_back` at Key `0` on every page (unless `slide_to_exit: true` on a touchscreen deck), caps folders at **10 pages**, clamps indices to the target deck's grid, and limits nested transient folders to **5 levels**.

---

## 10. Local Testing, Debugging & Packaging

1. **Build & package locally** using the template's [`build-package.sh`](../templates/native-rust-plugin/build-package.sh):
   ```bash
   chmod +x build-package.sh
   ./build-package.sh
   ```
   This builds `cargo build --release` and produces `dist/<plugin_id>-v<version>-linux-<arch>.zip`.
2. **Install in Ballista:** Open **Ballista → Plugin Store → Install Local → Install from ZIP (.zip)...** and select your `.zip`. Ballista extracts it, marks the binary executable, and spawns (or hot-restarts) it live.
3. **Inspect logs in real time:**
   ```bash
   tail -f ~/.local/share/ballista/logs/ballista.log
   ```
   Every `eprintln!(...)` from your plugin appears tagged as `[plugin:<your_plugin_id>]`.
4. **Publish to Ballista Market:** Tag a GitHub release (`git tag v1.0.0 && git push origin v1.0.0`) using [`.github/workflows/release.yml`](../templates/native-rust-plugin/.github/workflows/release.yml) and follow **[Publishing a Plugin to Ballista Market](./PUBLISHING.md)**.

---

## 11. Plugin-Exclusive Icon Themes & Per-Slot Theme Colors

Native Rust plugins can opt into **Plugin-Exclusive Icon Themes** (installed from **Ballista Store → Icons & Wallpapers**) and per-slot **Theme Color** overrides in Ballista's Appearance tab:

### 1. Host → Plugin Command: `set_icon_theme`
Ballista sends `set_icon_theme` right after `plugin_initialized`, whenever a pack targeting your `plugin_id` is installed/uninstalled, and whenever the user clicks **Apply as Theme** / **Reset to Default** in the Icon Picker:
```json
{
  "cmd": "set_icon_theme",
  "pack_id": "com_oparada_ObsCyberpunkIcons",
  "pack_dir": "/home/user/.local/share/ballista/icon_packs/com_oparada_ObsCyberpunkIcons",
  "available_packs": [
    { "id": "com_oparada_ObsTwitchIcons", "name": "OBS Twitch Broadcast", "version": "1.0.1", "dir": "...", "animated": true },
    { "id": "com_oparada_ObsCyberpunkIcons", "name": "OBS Cyberpunk Netrunner", "version": "1.0.1", "dir": "...", "animated": true }
  ]
}
```
*(When `"pack_id"` is `null` or empty, revert to your plugin's built-in default rendering.)*

### 2. Plugin → Host Event: `select_icon_theme` (Two-Way Sync)
Expose an **Icon Theme** `ComboRow` in your Plugin Settings populated from `available_packs` (with `"Default"` at index `0`). When the user switches themes inside Plugin Settings, emit `select_icon_theme` so Ballista persists the binding in `settings/icon_themes.json` and keeps the Icon Picker in sync:
```json
{
  "event": "select_icon_theme",
  "plugin_id": "com_oparada_BallistaOBS",
  "pack_id": "com_oparada_ObsCyberpunkIcons"
}
```
*(Emit `"pack_id": ""` to reset to Default.)*

### 3. Per-Slot Theme Color (`_ballista_theme_color`)
Whenever a Plugin-Exclusive Icon Theme is active for your plugin, Ballista automatically displays a conditional **Theme Color** picker + Reset button inside each slot's **Appearance** tab and forwards the chosen hex color inside `settings["_ballista_theme_color"]` on `create_action` and `update_action_settings`. Use it to chroma-remap key theme tiles and tint themed dial/telemetry frames per slot!

For a complete production implementation (static PNG + variable-delay lossless animated `.webp` decoding, `theme_style` framed dials/stats, and cached HSV chroma-remapping), see **[`OBS-Ballista/src/theme.rs`](https://github.com/oparada1988/OBS-Ballista/blob/main/src/theme.rs)** and **[`docs/ICONS_AND_WALLPAPERS.md`](./ICONS_AND_WALLPAPERS.md)**.
