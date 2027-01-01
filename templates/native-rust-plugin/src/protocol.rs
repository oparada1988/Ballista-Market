use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::io::{self, Write};
use std::sync::{Arc, Mutex};

fn default_true() -> bool {
    true
}

fn is_false(v: &bool) -> bool {
    !*v
}

/// Declarative configuration row rendered natively in Ballista's Property Inspector
/// and Plugin Settings dialog.
///
/// Supported `row_type` values:
/// - `"EntryRow"` / `"PasswordRow"` — single-line text or secret input (`text`)
/// - `"SwitchRow"` — boolean toggle (`active`)
/// - `"ComboRow"` / `"SegmentedRow"` — dropdown or segmented picker (`options`, `selected`)
/// - `"SpinRow"` / `"ScaleRow"` — numeric spinner or slider (`value`, `min`, `max`, `step`, `digits`)
/// - `"ColorRow"` — RGBA color picker supporting `#RRGGBB` and `#RRGGBBAA` (`color`)
/// - `"FontRow"` — native GTK4 font & size chooser (`text`, e.g. `"Sans Bold 16"`)
/// - `"ButtonRow"` — action button (`button_label`, `button_icon`, `suggested`)
/// - `"ExpanderRow"` — collapsible group header (`expanded`; place child rows below with `depth >= 1`)
/// - `"SectionHeader"` / `"CalloutRow"` / `"ActionRow"` — section heading, info callout, or static row
#[derive(Debug, Deserialize, Serialize, Clone, PartialEq)]
pub struct BridgeConfigRow {
    pub index: usize,
    #[serde(rename = "type")]
    pub row_type: String,
    pub title: String,
    #[serde(default)]
    pub subtitle: String,
    #[serde(default = "default_true")]
    pub visible: bool,
    #[serde(default = "default_true")]
    pub sensitive: bool,
    #[serde(default = "default_true")]
    pub editable: bool,
    #[serde(default)]
    pub options: Vec<String>,
    #[serde(default)]
    pub selected: usize,
    #[serde(default)]
    pub active: bool,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub value: f64,
    #[serde(default)]
    pub min: f64,
    #[serde(default)]
    pub max: f64,
    #[serde(default)]
    pub step: f64,
    #[serde(default)]
    pub digits: u32,
    #[serde(default)]
    pub color: String,
    #[serde(default)]
    pub button_icon: String,
    #[serde(default)]
    pub button_label: String,
    #[serde(default)]
    pub suggested: bool,
    /// Used by `ExpanderRow` to indicate expanded/collapsed state.
    #[serde(default)]
    pub expanded: bool,
    /// Visual nesting depth (`0` = top-level, `1+` = indented inside an `ExpanderRow`).
    #[serde(default)]
    pub depth: u32,
    /// Place this control inline to the right of the previous row (capped at 1 inline companion per row).
    /// Requires Ballista v0.1.17+. Leave `title` empty (`""`) for a clean trailing button/control without a label prefix.
    #[serde(default)]
    pub inline: bool,
}

impl BridgeConfigRow {
    pub fn new(index: usize, row_type: &str, title: &str) -> Self {
        Self {
            index,
            row_type: row_type.to_string(),
            title: title.to_string(),
            subtitle: String::new(),
            visible: true,
            sensitive: true,
            editable: true,
            options: Vec::new(),
            selected: 0,
            active: false,
            text: String::new(),
            value: 0.0,
            min: 0.0,
            max: 100.0,
            step: 1.0,
            digits: 0,
            color: "#9146ff".to_string(),
            button_icon: String::new(),
            button_label: String::new(),
            suggested: false,
            expanded: false,
            depth: 0,
            inline: false,
        }
    }
}

/// Optional per-state metadata for multi-state actions (e.g. Toggle Off / On).
/// Enables independent custom icons & labels per state in Ballista's Inspector.
#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq)]
pub struct BridgeActionStateMeta {
    pub label: String,
    #[serde(default)]
    pub default_icon: String,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct BridgeActionMeta {
    pub action_id: String,
    pub action_name: String,
    /// Optional path to a custom monochrome `*-symbolic.svg` sidebar icon (leave empty if using `icon_name`).
    #[serde(default)]
    pub icon_path: String,
    /// Standard Freedesktop symbolic icon name (e.g. `"media-playback-start-symbolic"`).
    #[serde(default)]
    pub icon_name: String,
    #[serde(default = "default_true")]
    pub supports_key: bool,
    #[serde(default = "default_true")]
    pub supports_dial: bool,
    /// Legacy per-dial `200×100` touchscreen card support on Stream Deck + / + XL.
    #[serde(default = "default_true")]
    pub supports_touchscreen: bool,
    /// Exclusive full-width panoramic Touch Strip support (`800×100` on Stream Deck +, `1200×100` on + XL).
    /// Requires Ballista v0.1.16+. Keep `false` for standard keys and per-dial cards.
    #[serde(default)]
    pub supports_touch_strip: bool,
    /// Optional multi-state declarations (leave empty for single-state actions).
    #[serde(default)]
    pub states: Vec<BridgeActionStateMeta>,
    /// Whether Ballista shows labels by default for this action (default `true`; Ballista v0.2.10+).
    /// Set `false` for self-rendered cards/gauges to suppress default titles on drop and
    /// (when `editable_labels` is `None`) hide Inspector Label & Font controls.
    #[serde(default = "default_true")]
    pub show_labels: bool,
    /// Optional override for whether Inspector Appearance Label & Font controls are visible (Ballista v0.2.10+).
    /// Leave `None` to inherit `show_labels`, or combine `show_labels: false` with
    /// `editable_labels: Some(true)` for a clean icon-only default that users can still label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub editable_labels: Option<bool>,
    /// Whether this action appears in Ballista's right-hand Actions sidebar (default `true`; Ballista v0.6.1+).
    /// Set `false` for internal folder-only sub-actions created via `open_folder` / `create_folder`.
    #[serde(default = "default_true")]
    pub show_in_sidebar: bool,
}

/// Inbound JSONL commands sent by Ballista over `stdin`.
#[allow(dead_code)]
#[derive(Debug, Deserialize, Default)]
pub struct BridgeCommand {
    pub cmd: String,
    #[serde(default)]
    pub plugin_id: Option<String>,
    #[serde(default)]
    pub plugin_path: Option<String>,
    #[serde(default)]
    pub slot: Option<String>,
    #[serde(default)]
    pub action_id: Option<String>,
    #[serde(default)]
    pub settings: Option<HashMap<String, Value>>,
    /// Sub-event name:
    /// - `key_event`: `"down"`, `"up"`, `"short_up"`, `"hold_start"`, `"hold_stop"`
    /// - `dial_event`: `"turn"`, `"press"`, `"release"`, `"tap"`
    /// - `touch_strip_event`: `"dial_turn"`, `"dial_press"`, `"dial_release"`, `"tap"`, `"long_tap"`, `"swipe_left"`, `"swipe_right"`
    #[serde(default)]
    pub event: Option<String>,
    #[serde(default)]
    pub delta: Option<i32>,
    #[serde(default)]
    pub index: Option<usize>,
    #[serde(default)]
    pub selected: Option<usize>,
    #[serde(default)]
    pub active: Option<bool>,
    #[serde(default)]
    pub text: Option<String>,
    /// Also used by `theme_changed` (`"#RRGGBB"` system accent color).
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub value: Option<f64>,
    #[serde(default)]
    pub trigger_button: Option<bool>,
    #[serde(default)]
    pub norm_x: Option<f64>,
    #[serde(default)]
    pub norm_y: Option<f64>,
    /// Physical dial index (`0..dial_count`) for `touch_strip_event` dial interactions.
    #[serde(default)]
    pub dial_index: Option<usize>,
    /// Hardware pixel X coordinate on the Touch Strip (`0..strip_width`).
    #[serde(default)]
    pub x: Option<u16>,
    /// Hardware pixel Y coordinate on the Touch Strip (`0..strip_height`).
    #[serde(default)]
    pub y: Option<u16>,
    /// `true` when a Touch Strip press was held (long tap).
    #[serde(default)]
    pub is_long: Option<bool>,
    /// Key matrix row count sent in `create_action` (e.g. `2` on SD+, `4` on SD XL / + XL).
    /// Requires Ballista v0.1.18+.
    #[serde(default)]
    pub rows: Option<usize>,
    /// Key matrix column count sent in `create_action` (e.g. `4` on SD+, `8` on SD XL, `9` on + XL).
    /// Requires Ballista v0.1.18+.
    #[serde(default)]
    pub cols: Option<usize>,
    /// Native hardware LCD key width in pixels sent in `create_action` (e.g. `120` on SD+, `96` on XL, `72` on MK.2).
    /// Requires Ballista v0.1.18+.
    #[serde(default)]
    pub key_width: Option<u32>,
    /// Native hardware LCD key height in pixels sent in `create_action`.
    /// Requires Ballista v0.1.18+.
    #[serde(default)]
    pub key_height: Option<u32>,
    /// Hardware Touch Strip width sent in `create_action` (`800` on SD+, `1200` on SD+ XL).
    #[serde(default)]
    pub strip_width: Option<u32>,
    /// Hardware Touch Strip height sent in `create_action` (`100`).
    #[serde(default)]
    pub strip_height: Option<u32>,
    /// Physical dial count sent in `create_action` (`4` on SD+, `6` on SD+ XL).
    #[serde(default)]
    pub dial_count: Option<usize>,
    /// Sent with `cmd: "device_sleep"` (`true` when deck sleeps / screen locks / suspends, `false` on wake).
    /// Requires Ballista v0.1.18+.
    #[serde(default)]
    pub sleeping: Option<bool>,
    /// Selected file path returned by Ballista in `file_picked` (after `RequestFilePicker`).
    #[serde(default)]
    pub file_path: Option<String>,
}

/// Optional host-driven transition applied when a new `set_frame` or `set_media` visual arrives
/// (Ballista v0.1.18+ for basic/utility kinds; v0.1.19+ for `carousel_*`, `deck_*`, `shuffle_*`).
/// The host interpolates at 60 FPS on Studio Canvas and ~30 FPS on hardware with zero extra IPC.
#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq)]
pub struct BridgeTransition {
    /// Supported transition kinds:
    /// - Basic (v0.1.18+): `"crossfade"`, `"slide_left"`, `"slide_right"`, `"slide_up"`,
    ///   `"slide_down"`, `"pop"`, `"flip_x"`, `"flip_y"`, `"wipe_up"`, `"wipe_right"`
    /// - Carousel (v0.1.19+): `"carousel_left"`, `"carousel_right"`, `"carousel_up"`, `"carousel_down"`
    /// - Deep Z-Rise Peel (v0.1.19+): `"deck_left"`, `"deck_right"`, `"deck_up"`, `"deck_down"`
    /// - 3D Deck Shuffle (v0.1.19+): `"shuffle_left"`, `"shuffle_right"`, `"shuffle_up"`, `"shuffle_down"`
    pub kind: String,
    /// Duration in milliseconds (clamped by Ballista to `60..=1500` ms; pass `None` to use the
    /// host's tuned defaults: `300` ms for `deck_*`, `320` ms for `shuffle_*`, `220` ms for others).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u32>,
}

#[allow(dead_code)]
impl BridgeTransition {
    pub fn new(kind: &str, duration_ms: Option<u32>) -> Self {
        Self {
            kind: kind.to_string(),
            duration_ms,
        }
    }
}

/// Action specification for one key, dial, or Touch Strip slot inside a host-side plugin folder
/// (`open_folder` / `create_folder`, Ballista v0.6.1+).
#[allow(dead_code)]
#[derive(Debug, Deserialize, Serialize, Clone, PartialEq)]
pub struct BridgeFolderSlotSpec {
    pub action_id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub action_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_title: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_scale: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bg_color: Option<String>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub settings: HashMap<String, Value>,
}

#[allow(dead_code)]
impl BridgeFolderSlotSpec {
    pub fn new(action_id: &str, action_name: &str) -> Self {
        Self {
            action_id: action_id.to_string(),
            action_name: action_name.to_string(),
            title: None,
            show_title: None,
            icon_path: None,
            icon_scale: None,
            bg_color: None,
            settings: HashMap::new(),
        }
    }
}

/// Explicit page layout inside a host-side plugin folder (`open_folder` / `create_folder`).
#[allow(dead_code)]
#[derive(Debug, Deserialize, Serialize, Clone, Default, PartialEq)]
pub struct BridgeFolderPageSpec {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub keys: HashMap<String, BridgeFolderSlotSpec>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub dials: HashMap<String, BridgeFolderSlotSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub touchscreen: Option<BridgeFolderSlotSpec>,
}

/// Outbound JSONL events emitted by your plugin over `stdout`.
#[allow(dead_code)]
#[derive(Debug, Serialize, Clone)]
#[serde(tag = "event")]
pub enum BridgeEvent {
    #[serde(rename = "plugin_initialized")]
    PluginInitialized {
        plugin_id: String,
        plugin_name: String,
        has_settings: bool,
        selector_icon_path: String,
        selector_icon_name: String,
        actions: Vec<BridgeActionMeta>,
    },
    #[serde(rename = "plugin_init_error")]
    PluginInitError {
        plugin_id: String,
        error: String,
        #[serde(skip_serializing_if = "String::is_empty")]
        traceback: String,
    },
    /// Static image or animated GIF / WebP / APNG file path rendered onto a key or dial slot.
    #[serde(rename = "set_media")]
    SetMedia {
        slot: String,
        media_path: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        size: Option<f64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        valign: Option<f64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        halign: Option<f64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        state: Option<usize>,
        /// Optional host-driven transition into this static image (Ballista v0.1.18+).
        #[serde(skip_serializing_if = "Option::is_none")]
        transition: Option<BridgeTransition>,
    },
    /// High-frequency zero-disk live frame (20–30 FPS VU meters, waveforms, animated icons,
    /// `200×100` dial cards, or full/partial panoramic Touch Strip frames).
    /// `format`: `"rgba"` (requires `width` & `height`) or `"png"`.
    /// Optional `(x, y)` updates a partial dirty rectangle on a Touch Strip slot.
    #[serde(rename = "set_frame")]
    SetFrame {
        slot: String,
        data: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        format: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        width: Option<u32>,
        #[serde(skip_serializing_if = "Option::is_none")]
        height: Option<u32>,
        #[serde(skip_serializing_if = "Option::is_none")]
        x: Option<u16>,
        #[serde(skip_serializing_if = "Option::is_none")]
        y: Option<u16>,
        /// Optional host-driven transition from the slot's previous frame into this frame (Ballista v0.1.18+).
        #[serde(skip_serializing_if = "Option::is_none")]
        transition: Option<BridgeTransition>,
    },
    #[serde(rename = "set_label")]
    SetLabel {
        slot: String,
        text: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        position: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        color: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        font_size: Option<u32>,
        #[serde(skip_serializing_if = "Option::is_none")]
        font_family: Option<String>,
        /// Optional state index (`0` | `1`) for multi-state keys (Ballista v0.2.11+); `None` targets the active state.
        #[serde(skip_serializing_if = "Option::is_none")]
        state: Option<usize>,
        /// When `true`, applies this label update across every state of a multi-state key (Ballista v0.2.11+)
        /// while skipping any individual state where the user set a custom override on that slot.
        #[serde(default, skip_serializing_if = "is_false")]
        all_states: bool,
    },
    #[serde(rename = "set_state")]
    SetState { slot: String, state: usize },
    #[serde(rename = "set_settings")]
    SetSettings {
        slot: String,
        settings: HashMap<String, Value>,
    },
    #[serde(rename = "set_background_color")]
    SetBackgroundColor { slot: String, color: String },
    #[serde(rename = "action_config_rows")]
    ActionConfigRows {
        slot: String,
        rows: Vec<BridgeConfigRow>,
    },
    #[serde(rename = "plugin_settings_rows")]
    PluginSettingsRows {
        plugin_id: String,
        rows: Vec<BridgeConfigRow>,
    },
    #[serde(rename = "show_error")]
    ShowError { slot: String, duration: i32 },
    #[serde(rename = "hide_error")]
    HideError { slot: String },
    #[serde(rename = "notification")]
    Notification {
        icon: String,
        title: String,
        body: String,
    },
    /// Adjust Stream Deck hardware backlight brightness (`brightness: 0..=100` or `delta`).
    #[serde(rename = "set_brightness")]
    SetBrightness {
        #[serde(skip_serializing_if = "Option::is_none")]
        slot: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        brightness: Option<u8>,
        #[serde(skip_serializing_if = "Option::is_none")]
        delta: Option<i16>,
    },
    /// Draw accent highlight rings on specific rotary dials in Ballista's Studio Canvas
    /// (pass an empty list to clear highlights).
    #[serde(rename = "highlight_dials")]
    HighlightDials {
        #[serde(skip_serializing_if = "Option::is_none")]
        slot: Option<String>,
        dials: Vec<usize>,
    },
    /// Ask Ballista to open a native GTK4 file picker; result arrives via `cmd: "file_picked"`.
    #[serde(rename = "request_file_picker")]
    RequestFilePicker {
        slot: String,
        current_path: String,
        title: String,
    },
    /// Open (or live-refresh in place) a transient, plugin-managed dynamic folder on the deck
    /// owning `slot` with zero `profiles.json` writes and zero restarts (Ballista v0.6.1+).
    #[serde(rename = "open_folder")]
    OpenFolder {
        slot: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        folder_id: Option<String>,
        folder_name: String,
        #[serde(default, skip_serializing_if = "is_false")]
        slide_to_exit: bool,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        pages: Vec<BridgeFolderPageSpec>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        items: Vec<BridgeFolderSlotSpec>,
        #[serde(default, skip_serializing_if = "HashMap::is_empty")]
        dials: HashMap<String, BridgeFolderSlotSpec>,
        #[serde(skip_serializing_if = "Option::is_none")]
        touchscreen: Option<BridgeFolderSlotSpec>,
    },
    /// Close the active transient folder if owned by this plugin (Ballista v0.6.1+).
    #[serde(rename = "close_folder")]
    CloseFolder {
        slot: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        folder_id: Option<String>,
    },
    /// Permanently convert this plugin's key `slot` into a real, user-editable `ballista.folder`
    /// populated strictly with this plugin's actions, saved atomically with zero restarts (Ballista v0.6.1+).
    #[serde(rename = "create_folder")]
    CreateFolder {
        slot: String,
        folder_name: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        folder_color: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        icon_path: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        icon_scale: Option<u32>,
        #[serde(default, skip_serializing_if = "is_false")]
        slide_to_exit: bool,
        open_immediately: bool,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        pages: Vec<BridgeFolderPageSpec>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        items: Vec<BridgeFolderSlotSpec>,
        #[serde(default, skip_serializing_if = "HashMap::is_empty")]
        dials: HashMap<String, BridgeFolderSlotSpec>,
        #[serde(skip_serializing_if = "Option::is_none")]
        touchscreen: Option<BridgeFolderSlotSpec>,
    },
}

/// Zero-dependency RFC 4648 base64 encoder for `BridgeEvent::SetFrame` payloads.
pub fn encode_base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3F) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((triple >> 6) & 0x3F) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(triple & 0x3F) as usize] as char
        } else {
            '='
        });
    }
    out
}

#[derive(Clone)]
pub struct HostEmitter {
    lock: Arc<Mutex<()>>,
}

#[allow(dead_code)]
impl HostEmitter {
    pub fn new() -> Self {
        Self {
            lock: Arc::new(Mutex::new(())),
        }
    }

    pub fn emit(&self, ev: &BridgeEvent) {
        if let Ok(line) = serde_json::to_string(ev) {
            let _guard = self.lock.lock().unwrap();
            let mut out = io::stdout().lock();
            let _ = out.write_all(line.as_bytes());
            let _ = out.write_all(b"\n");
            let _ = out.flush();
        }
    }

    pub fn set_media(&self, slot: &str, media_path: &str, size: Option<f64>) {
        self.emit(&BridgeEvent::SetMedia {
            slot: slot.to_string(),
            media_path: media_path.to_string(),
            size,
            valign: None,
            halign: None,
            state: None,
            transition: None,
        });
    }

    /// Set a static image with a smooth host-driven transition (Ballista v0.1.18+).
    pub fn set_media_with_transition(
        &self,
        slot: &str,
        media_path: &str,
        size: Option<f64>,
        transition: BridgeTransition,
    ) {
        self.emit(&BridgeEvent::SetMedia {
            slot: slot.to_string(),
            media_path: media_path.to_string(),
            size,
            valign: None,
            halign: None,
            state: None,
            transition: Some(transition),
        });
    }

    /// Populate the default resting icon for a specific key state (`0` = State 1, `1` = State 2).
    /// Ballista automatically skips any state where the user chose a custom icon.
    pub fn set_media_for_state(
        &self,
        slot: &str,
        state: usize,
        media_path: &str,
        size: Option<f64>,
    ) {
        self.emit(&BridgeEvent::SetMedia {
            slot: slot.to_string(),
            media_path: media_path.to_string(),
            size,
            valign: None,
            halign: None,
            state: Some(state),
            transition: None,
        });
    }

    /// Push a zero-disk RGBA8888 live frame directly to Canvas + Stream Deck hardware.
    pub fn set_frame_rgba(&self, slot: &str, width: u32, height: u32, rgba: &[u8]) {
        self.emit(&BridgeEvent::SetFrame {
            slot: slot.to_string(),
            data: encode_base64(rgba),
            format: Some("rgba".to_string()),
            width: Some(width),
            height: Some(height),
            x: None,
            y: None,
            transition: None,
        });
    }

    /// Push a zero-disk RGBA8888 frame with a host-driven transition (Ballista v0.1.18+).
    pub fn set_frame_rgba_with_transition(
        &self,
        slot: &str,
        width: u32,
        height: u32,
        rgba: &[u8],
        transition: BridgeTransition,
    ) {
        self.emit(&BridgeEvent::SetFrame {
            slot: slot.to_string(),
            data: encode_base64(rgba),
            format: Some("rgba".to_string()),
            width: Some(width),
            height: Some(height),
            x: None,
            y: None,
            transition: Some(transition),
        });
    }

    /// Push a partial dirty-rect RGBA8888 update at `(x, y)` on a Touch Strip slot.
    pub fn set_frame_region_rgba(
        &self,
        slot: &str,
        x: u16,
        y: u16,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) {
        self.emit(&BridgeEvent::SetFrame {
            slot: slot.to_string(),
            data: encode_base64(rgba),
            format: Some("rgba".to_string()),
            width: Some(width),
            height: Some(height),
            x: Some(x),
            y: Some(y),
            transition: None,
        });
    }

    /// Push an encoded PNG buffer directly to Canvas + Stream Deck hardware without disk writes.
    pub fn set_frame_png(&self, slot: &str, png_bytes: &[u8]) {
        self.emit(&BridgeEvent::SetFrame {
            slot: slot.to_string(),
            data: encode_base64(png_bytes),
            format: Some("png".to_string()),
            width: None,
            height: None,
            x: None,
            y: None,
            transition: None,
        });
    }

    /// Push an encoded PNG buffer with a host-driven transition (Ballista v0.1.18+).
    pub fn set_frame_png_with_transition(
        &self,
        slot: &str,
        png_bytes: &[u8],
        transition: BridgeTransition,
    ) {
        self.emit(&BridgeEvent::SetFrame {
            slot: slot.to_string(),
            data: encode_base64(png_bytes),
            format: Some("png".to_string()),
            width: None,
            height: None,
            x: None,
            y: None,
            transition: Some(transition),
        });
    }

    pub fn set_label(&self, slot: &str, position: &str, text: &str, font_size: Option<u32>) {
        self.set_label_styled(slot, position, text, None, font_size, None);
    }

    /// Updates a single label slot (`"top"`, `"center"`, or `"bottom"`) on the active state
    /// with optional `#RRGGBB` color, font size, and font family. Multiple positions can be
    /// populated simultaneously on the same key or dial.
    pub fn set_label_styled(
        &self,
        slot: &str,
        position: &str,
        text: &str,
        color: Option<&str>,
        font_size: Option<u32>,
        font_family: Option<&str>,
    ) {
        self.emit(&BridgeEvent::SetLabel {
            slot: slot.to_string(),
            text: text.to_string(),
            position: Some(position.to_string()),
            color: color.map(str::to_string),
            font_size,
            font_family: font_family.map(str::to_string),
            state: None,
            all_states: false,
        });
    }

    /// Updates a label slot (`"top"`, `"center"`, or `"bottom"`) on a specific state (`0` | `1`)
    /// of a multi-state key without flickering when targeting an inactive state.
    pub fn set_label_for_state(
        &self,
        slot: &str,
        state: usize,
        position: &str,
        text: &str,
        color: Option<&str>,
        font_size: Option<u32>,
        font_family: Option<&str>,
    ) {
        self.emit(&BridgeEvent::SetLabel {
            slot: slot.to_string(),
            text: text.to_string(),
            position: Some(position.to_string()),
            color: color.map(str::to_string),
            font_size,
            font_family: font_family.map(str::to_string),
            state: Some(state),
            all_states: false,
        });
    }

    /// Updates a shared label slot (`"top"`, `"center"`, or `"bottom"`) across all states of a
    /// multi-state key in one call (respects per-state user overrides).
    pub fn set_label_all_states(
        &self,
        slot: &str,
        position: &str,
        text: &str,
        color: Option<&str>,
        font_size: Option<u32>,
        font_family: Option<&str>,
    ) {
        self.emit(&BridgeEvent::SetLabel {
            slot: slot.to_string(),
            text: text.to_string(),
            position: Some(position.to_string()),
            color: color.map(str::to_string),
            font_size,
            font_family: font_family.map(str::to_string),
            state: None,
            all_states: true,
        });
    }

    pub fn set_state(&self, slot: &str, state: usize) {
        self.emit(&BridgeEvent::SetState {
            slot: slot.to_string(),
            state,
        });
    }

    pub fn set_settings(&self, slot: &str, settings: HashMap<String, Value>) {
        self.emit(&BridgeEvent::SetSettings {
            slot: slot.to_string(),
            settings,
        });
    }

    pub fn highlight_dials(&self, slot: &str, dials: Vec<usize>) {
        self.emit(&BridgeEvent::HighlightDials {
            slot: Some(slot.to_string()),
            dials,
        });
    }

    pub fn request_file_picker(&self, slot: &str, current_path: &str, title: &str) {
        self.emit(&BridgeEvent::RequestFilePicker {
            slot: slot.to_string(),
            current_path: current_path.to_string(),
            title: title.to_string(),
        });
    }

    /// Open (or live-refresh in place) a transient dynamic folder using auto-paginated flat `items`
    /// and optional Page 1 `dials` (ideal for Home Assistant rooms, playlists, or live device lists).
    pub fn open_folder_items(
        &self,
        slot: &str,
        folder_id: Option<&str>,
        folder_name: &str,
        items: Vec<BridgeFolderSlotSpec>,
        dials: HashMap<String, BridgeFolderSlotSpec>,
        slide_to_exit: bool,
    ) {
        self.emit(&BridgeEvent::OpenFolder {
            slot: slot.to_string(),
            folder_id: folder_id.map(str::to_string),
            folder_name: folder_name.to_string(),
            slide_to_exit,
            pages: Vec::new(),
            items,
            dials,
            touchscreen: None,
        });
    }

    /// Open (or live-refresh in place) a transient dynamic folder using explicit per-page slot layouts.
    pub fn open_folder_pages(
        &self,
        slot: &str,
        folder_id: Option<&str>,
        folder_name: &str,
        pages: Vec<BridgeFolderPageSpec>,
        slide_to_exit: bool,
    ) {
        self.emit(&BridgeEvent::OpenFolder {
            slot: slot.to_string(),
            folder_id: folder_id.map(str::to_string),
            folder_name: folder_name.to_string(),
            slide_to_exit,
            pages,
            items: Vec::new(),
            dials: HashMap::new(),
            touchscreen: None,
        });
    }

    /// Close the active transient folder owned by this plugin.
    pub fn close_folder(&self, slot: &str, folder_id: Option<&str>) {
        self.emit(&BridgeEvent::CloseFolder {
            slot: slot.to_string(),
            folder_id: folder_id.map(str::to_string),
        });
    }

    /// Permanently convert this plugin's key `slot` into a real, editable `ballista.folder`
    /// using explicit per-page layouts, saved atomically with zero restarts.
    #[allow(clippy::too_many_arguments)]
    pub fn create_folder_pages(
        &self,
        slot: &str,
        folder_name: &str,
        folder_color: Option<&str>,
        icon_path: Option<&str>,
        icon_scale: Option<u32>,
        pages: Vec<BridgeFolderPageSpec>,
        slide_to_exit: bool,
        open_immediately: bool,
    ) {
        self.emit(&BridgeEvent::CreateFolder {
            slot: slot.to_string(),
            folder_name: folder_name.to_string(),
            folder_color: folder_color.map(str::to_string),
            icon_path: icon_path.map(str::to_string),
            icon_scale,
            slide_to_exit,
            open_immediately,
            pages,
            items: Vec::new(),
            dials: HashMap::new(),
            touchscreen: None,
        });
    }
}
