mod protocol;

use protocol::{
    BridgeActionMeta, BridgeActionStateMeta, BridgeCommand, BridgeConfigRow, BridgeEvent,
    HostEmitter,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{self, BufRead};
use std::path::{Path, PathBuf};

// Update these constants to match your manifest.json!
const PLUGIN_ID: &str = "com_yourhandle_MyPlugin";
const PLUGIN_NAME: &str = "My Plugin";

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PluginSettings {
    greeting: String,
    verbose: bool,
}

impl Default for PluginSettings {
    fn default() -> Self {
        Self {
            greeting: "Hello Ballista!".into(),
            verbose: false,
        }
    }
}

struct SlotState {
    action_id: String,
    settings: HashMap<String, Value>,
    count: i64,
    active_state: usize,
    strip_width: u32,
    strip_height: u32,
    dial_count: usize,
    advanced_expanded: bool,
}

fn load_settings(data_dir: &Path) -> PluginSettings {
    let p = data_dir.join("settings.json");
    std::fs::read_to_string(&p)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_settings(data_dir: &Path, cfg: &PluginSettings) {
    let _ = std::fs::create_dir_all(data_dir);
    if let Ok(raw) = serde_json::to_string_pretty(cfg) {
        let _ = std::fs::write(data_dir.join("settings.json"), raw);
    }
}

fn resolve_asset(plugin_dir: &Path, filename: &str) -> Option<String> {
    let p = plugin_dir.join("assets").join(filename);
    p.is_file().then(|| p.to_string_lossy().to_string())
}

fn action_stem(action_id: &str) -> &str {
    action_id.rsplit("::").next().unwrap_or(action_id)
}

fn parse_hex_rgb(hex: &str) -> [u8; 3] {
    let h = hex.trim().trim_start_matches('#');
    if h.len() >= 6 {
        let r = u8::from_str_radix(&h[0..2], 16).unwrap_or(145);
        let g = u8::from_str_radix(&h[2..4], 16).unwrap_or(70);
        let b = u8::from_str_radix(&h[4..6], 16).unwrap_or(255);
        return [r, g, b];
    }
    [145, 70, 255]
}

/// Renders a crisp zero-disk RGBA frame (useful for live animated gauges, VU meters,
/// 200×100 dial cards, or full-width 800×100 / 1200×100 panoramic Touch Strip bars).
fn render_progress_rgba(width: u32, height: u32, fill_ratio: f32, accent: [u8; 3]) -> Vec<u8> {
    let mut rgba = vec![0u8; (width as usize) * (height as usize) * 4];
    let fill_w = ((width as f32) * fill_ratio.clamp(0.0, 1.0)) as u32;
    for y in 0..height {
        for x in 0..width {
            let off = ((y * width + x) * 4) as usize;
            let in_bar = y >= height.saturating_sub(14) && y < height.saturating_sub(4);
            let px = if in_bar && x < fill_w {
                [accent[0], accent[1], accent[2], 255]
            } else if in_bar {
                [38, 42, 54, 255]
            } else {
                [18, 20, 28, 230]
            };
            rgba[off..off + 4].copy_from_slice(&px);
        }
    }
    rgba
}

fn build_plugin_settings_rows(cfg: &PluginSettings, status: &str) -> Vec<BridgeConfigRow> {
    let mut r0 = BridgeConfigRow::new(0, "EntryRow", "Default Greeting");
    r0.text = cfg.greeting.clone();

    let mut r1 = BridgeConfigRow::new(1, "SwitchRow", "Verbose Logging");
    r1.subtitle = "Log extra diagnostics to stderr".into();
    r1.active = cfg.verbose;

    let mut r2 = BridgeConfigRow::new(2, "ButtonRow", "Plugin Status");
    r2.subtitle = status.to_string();
    r2.button_label = "Ping".into();
    r2.suggested = true;

    vec![r0, r1, r2]
}

fn build_action_config_rows(inst: &SlotState) -> Vec<BridgeConfigRow> {
    match action_stem(&inst.action_id) {
        "CounterAction" => {
            let step = inst
                .settings
                .get("step")
                .and_then(|v| v.as_f64())
                .unwrap_or(1.0);
            let mut r0 = BridgeConfigRow::new(0, "SpinRow", "Step Size");
            r0.subtitle = "Amount added per key press or dial tick (hold key to reset)".into();
            r0.min = 1.0;
            r0.max = 25.0;
            r0.step = 1.0;
            r0.value = step;

            let mut r1 = BridgeConfigRow::new(1, "ButtonRow", "Counter Value");
            r1.subtitle = format!("Current count: {}", inst.count);
            r1.button_label = "Reset".into();

            vec![r0, r1]
        }
        "TouchStripBannerAction" => {
            let color = inst
                .settings
                .get("accent_color")
                .and_then(|v| v.as_str())
                .unwrap_or("#9146ffff");
            let font = inst
                .settings
                .get("font")
                .and_then(|v| v.as_str())
                .unwrap_or("Sans Bold 16");

            let mut r0 = BridgeConfigRow::new(0, "ExpanderRow", "Strip Appearance");
            r0.subtitle = format!(
                "{}×{} panoramic strip ({} exclusive dials)",
                inst.strip_width, inst.strip_height, inst.dial_count
            );
            r0.expanded = inst.advanced_expanded;

            let mut r1 = BridgeConfigRow::new(1, "ColorRow", "Bar Color");
            r1.color = color.to_string();
            r1.depth = 1;
            r1.visible = inst.advanced_expanded;

            let mut r2 = BridgeConfigRow::new(2, "FontRow", "Display Font");
            r2.text = font.to_string();
            r2.depth = 1;
            r2.visible = inst.advanced_expanded;

            vec![r0, r1, r2]
        }
        _ => {
            let label = inst
                .settings
                .get("label")
                .and_then(|v| v.as_str())
                .unwrap_or("Toggle");
            let mut r0 = BridgeConfigRow::new(0, "EntryRow", "Key Label");
            r0.text = label.to_string();
            vec![r0]
        }
    }
}

fn render_slot(
    emitter: &HostEmitter,
    plugin_dir: &Path,
    slot: &str,
    inst: &SlotState,
    accent_hex: &str,
    populate_state_media: bool,
) {
    let accent = parse_hex_rgb(accent_hex);
    match action_stem(&inst.action_id) {
        "CounterAction" => {
            let is_dial = slot.contains("::dial_")
                || slot.contains("::touch_")
                || slot.starts_with("dial_");
            let (w, h) = if is_dial { (200, 100) } else { (120, 120) };
            let ratio = ((inst.count.rem_euclid(100)) as f32) / 100.0;
            let frame = render_progress_rgba(w, h, ratio, accent);
            emitter.set_frame_rgba(slot, w, h, &frame);
            emitter.set_label(slot, "center", &inst.count.to_string(), Some(22));
        }
        "TouchStripBannerAction" => {
            let strip_accent = inst
                .settings
                .get("accent_color")
                .and_then(|v| v.as_str())
                .map(parse_hex_rgb)
                .unwrap_or(accent);
            let ratio = ((inst.count.clamp(0, 100)) as f32) / 100.0;
            let frame = render_progress_rgba(inst.strip_width, inst.strip_height, ratio, strip_accent);
            emitter.set_frame_rgba(slot, inst.strip_width, inst.strip_height, &frame);
        }
        _ => {
            // Optional: populate per-state default PNG/SVG/GIF previews so both state dots
            // in Ballista's Inspector show dedicated Off/On artwork (skipping user custom icons).
            if populate_state_media {
                if let Some(off_icon) = resolve_asset(plugin_dir, "toggle_off.png") {
                    emitter.set_media_for_state(slot, 0, &off_icon, Some(1.0));
                }
                if let Some(on_icon) = resolve_asset(plugin_dir, "toggle_on.png") {
                    emitter.set_media_for_state(slot, 1, &on_icon, Some(1.0));
                }
            }
            let state_accent = if inst.active_state == 1 {
                accent
            } else {
                [80, 86, 102]
            };
            let frame = render_progress_rgba(120, 120, inst.active_state as f32, state_accent);
            emitter.set_state(slot, inst.active_state);
            emitter.set_frame_rgba(slot, 120, 120, &frame);
            let lbl = inst
                .settings
                .get("label")
                .and_then(|v| v.as_str())
                .unwrap_or("Toggle");
            emitter.set_label(slot, "bottom", lbl, Some(12));
        }
    }
}

fn main() {
    let plugin_dir = std::env::var("BALLISTA_PLUGIN_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let data_dir = std::env::var("BALLISTA_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| plugin_dir.join(".data"));
    let _cache_dir = std::env::var("BALLISTA_CACHE_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| plugin_dir.join(".cache"));

    let mut cfg = load_settings(&data_dir);
    let mut status = "Ready".to_string();
    let mut accent_hex = std::env::var("BALLISTA_ACCENT_COLOR")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "#9146ff".to_string());
    let mut slots: HashMap<String, SlotState> = HashMap::new();
    let emitter = HostEmitter::new();

    let stdin = io::stdin();
    for line in stdin.lock().lines().map_while(Result::ok) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(cmd) = serde_json::from_str::<BridgeCommand>(trimmed) else {
            continue;
        };

        match cmd.cmd.as_str() {
            "init_plugin" => {
                // Ballista Plugin Standard: ALWAYS use monochrome symbolic icons in the Actions sidebar
                // (Freedesktop `-symbolic` names via `icon_name`, or custom `*-symbolic.svg` via `icon_path`).
                emitter.emit(&BridgeEvent::PluginInitialized {
                    plugin_id: PLUGIN_ID.to_string(),
                    plugin_name: PLUGIN_NAME.to_string(),
                    has_settings: true,
                    selector_icon_path: resolve_asset(&plugin_dir, "icon.png").unwrap_or_default(),
                    selector_icon_name: "application-x-executable-symbolic".to_string(),
                    actions: vec![
                        BridgeActionMeta {
                            action_id: format!("{PLUGIN_ID}::CounterAction"),
                            action_name: "Counter".into(),
                            icon_path: String::new(),
                            icon_name: "list-add-symbolic".into(),
                            supports_key: true,
                            supports_dial: true,
                            supports_touchscreen: true,
                            supports_touch_strip: false,
                            states: Vec::new(),
                            show_labels: true,
                            editable_labels: None,
                            show_in_sidebar: true,
                        },
                        BridgeActionMeta {
                            action_id: format!("{PLUGIN_ID}::QuickAction"),
                            action_name: "Quick Toggle".into(),
                            icon_path: String::new(),
                            icon_name: "system-run-symbolic".into(),
                            supports_key: true,
                            supports_dial: false,
                            supports_touchscreen: false,
                            supports_touch_strip: false,
                            states: vec![
                                BridgeActionStateMeta {
                                    label: "Off".into(),
                                    default_icon: resolve_asset(&plugin_dir, "toggle_off.png")
                                        .unwrap_or_default(),
                                },
                                BridgeActionStateMeta {
                                    label: "On".into(),
                                    default_icon: resolve_asset(&plugin_dir, "toggle_on.png")
                                        .unwrap_or_default(),
                                },
                            ],
                            show_labels: true,
                            editable_labels: None,
                            show_in_sidebar: true,
                        },
                        BridgeActionMeta {
                            action_id: format!("{PLUGIN_ID}::TouchStripBannerAction"),
                            action_name: "Touch Strip Bar".into(),
                            icon_path: String::new(),
                            icon_name: "view-dual-symbolic".into(),
                            supports_key: false,
                            supports_dial: false,
                            supports_touchscreen: false,
                            supports_touch_strip: true,
                            states: Vec::new(),
                            show_labels: false,
                            editable_labels: None,
                            show_in_sidebar: true,
                        },
                    ],
                });
            }
            "theme_changed" => {
                if let Some(c) = cmd.color {
                    accent_hex = c;
                    for (slot, inst) in &slots {
                        render_slot(&emitter, &plugin_dir, slot, inst, &accent_hex, false);
                    }
                }
            }
            "create_action" => {
                if let (Some(slot), Some(action_id)) = (cmd.slot, cmd.action_id) {
                    let settings = cmd.settings.unwrap_or_default();
                    let count = settings.get("count").and_then(|v| v.as_i64()).unwrap_or(50);
                    let inst = SlotState {
                        action_id,
                        settings,
                        count,
                        active_state: 0,
                        strip_width: cmd.strip_width.unwrap_or(800),
                        strip_height: cmd.strip_height.unwrap_or(100),
                        dial_count: cmd.dial_count.unwrap_or(4),
                        advanced_expanded: false,
                    };
                    let rows = build_action_config_rows(&inst);
                    render_slot(&emitter, &plugin_dir, &slot, &inst, &accent_hex, true);
                    emitter.emit(&BridgeEvent::ActionConfigRows {
                        slot: slot.clone(),
                        rows,
                    });
                    slots.insert(slot, inst);
                }
            }
            "update_action_settings" => {
                if let (Some(slot), Some(settings)) = (cmd.slot, cmd.settings)
                    && let Some(inst) = slots.get_mut(&slot)
                {
                    inst.count = settings
                        .get("count")
                        .and_then(|v| v.as_i64())
                        .unwrap_or(inst.count);
                    inst.settings = settings;
                    render_slot(&emitter, &plugin_dir, &slot, inst, &accent_hex, true);
                }
            }
            "refresh_slot" => {
                if let Some(slot) = cmd.slot
                    && let Some(inst) = slots.get(&slot)
                {
                    render_slot(&emitter, &plugin_dir, &slot, inst, &accent_hex, true);
                }
            }
            "destroy_action" => {
                if let Some(slot) = cmd.slot {
                    slots.remove(&slot);
                }
            }
            "clear_all_actions" => slots.clear(),
            "clear_device_actions" => {
                if let Some(dev_key) = cmd.slot {
                    let prefix = format!("{dev_key}::");
                    slots.retain(|s, _| !s.starts_with(&prefix));
                }
            }
            "get_plugin_settings_rows" => {
                emitter.emit(&BridgeEvent::PluginSettingsRows {
                    plugin_id: PLUGIN_ID.to_string(),
                    rows: build_plugin_settings_rows(&cfg, &status),
                });
            }
            "set_plugin_settings_row" => {
                match cmd.index.unwrap_or(usize::MAX) {
                    0 => {
                        if let Some(t) = cmd.text {
                            cfg.greeting = t;
                        }
                    }
                    1 => {
                        if let Some(a) = cmd.active {
                            cfg.verbose = a;
                        }
                    }
                    _ => {}
                }
                save_settings(&data_dir, &cfg);
            }
            "trigger_plugin_settings_button" => {
                if cmd.index == Some(2) {
                    status = format!("OK — {}", cfg.greeting);
                    emitter.emit(&BridgeEvent::PluginSettingsRows {
                        plugin_id: PLUGIN_ID.to_string(),
                        rows: build_plugin_settings_rows(&cfg, &status),
                    });
                }
            }
            "get_action_config_rows" => {
                if let Some(slot) = cmd.slot
                    && let Some(inst) = slots.get(&slot)
                {
                    emitter.emit(&BridgeEvent::ActionConfigRows {
                        slot,
                        rows: build_action_config_rows(inst),
                    });
                }
            }
            "set_action_config_row" => {
                if let Some(slot) = cmd.slot
                    && let Some(inst) = slots.get_mut(&slot)
                {
                    match action_stem(&inst.action_id) {
                        "CounterAction" if cmd.index == Some(0) => {
                            if let Some(val) = cmd.value {
                                inst.settings.insert("step".into(), json!(val.clamp(1.0, 25.0)));
                            }
                        }
                        "TouchStripBannerAction" => match cmd.index.unwrap_or(usize::MAX) {
                            0 => {
                                if let Some(exp) = cmd.active {
                                    inst.advanced_expanded = exp;
                                    emitter.highlight_dials(
                                        &slot,
                                        if exp { vec![0, 1] } else { Vec::new() },
                                    );
                                }
                            }
                            1 => {
                                if let Some(c) = cmd.color {
                                    inst.settings.insert("accent_color".into(), json!(c));
                                }
                            }
                            2 => {
                                if let Some(f) = cmd.text {
                                    inst.settings.insert("font".into(), json!(f));
                                }
                            }
                            _ => {}
                        },
                        "QuickAction" if cmd.index == Some(0) => {
                            if let Some(txt) = cmd.text {
                                inst.settings.insert("label".into(), json!(txt));
                            }
                        }
                        _ => {}
                    }
                    emitter.set_settings(&slot, inst.settings.clone());
                    render_slot(&emitter, &plugin_dir, &slot, inst, &accent_hex, false);
                    emitter.emit(&BridgeEvent::ActionConfigRows {
                        slot,
                        rows: build_action_config_rows(inst),
                    });
                }
            }
            "trigger_action_config_button" => {
                if let Some(slot) = cmd.slot
                    && let Some(inst) = slots.get_mut(&slot)
                    && action_stem(&inst.action_id) == "CounterAction"
                    && cmd.index == Some(1)
                {
                    inst.count = 0;
                    inst.settings.insert("count".into(), json!(0));
                    emitter.set_settings(&slot, inst.settings.clone());
                    render_slot(&emitter, &plugin_dir, &slot, inst, &accent_hex, false);
                    emitter.emit(&BridgeEvent::ActionConfigRows {
                        slot,
                        rows: build_action_config_rows(inst),
                    });
                }
            }
            "key_event" => {
                if let Some(slot) = cmd.slot
                    && let Some(inst) = slots.get_mut(&slot)
                {
                    let ev = cmd.event.as_deref().unwrap_or("");
                    match action_stem(&inst.action_id) {
                        "CounterAction" => match ev {
                            "short_up" => {
                                let step = inst
                                    .settings
                                    .get("step")
                                    .and_then(|v| v.as_f64())
                                    .unwrap_or(1.0)
                                    as i64;
                                inst.count += step;
                                inst.settings.insert("count".into(), json!(inst.count));
                                emitter.set_settings(&slot, inst.settings.clone());
                                render_slot(&emitter, &plugin_dir, &slot, inst, &accent_hex, false);
                                emitter.emit(&BridgeEvent::ActionConfigRows {
                                    slot,
                                    rows: build_action_config_rows(inst),
                                });
                            }
                            "hold_start" => {
                                inst.count = 0;
                                inst.settings.insert("count".into(), json!(0));
                                emitter.set_settings(&slot, inst.settings.clone());
                                render_slot(&emitter, &plugin_dir, &slot, inst, &accent_hex, false);
                                emitter.emit(&BridgeEvent::ActionConfigRows {
                                    slot,
                                    rows: build_action_config_rows(inst),
                                });
                            }
                            _ => {}
                        },
                        "QuickAction" if ev == "down" => {
                            inst.active_state = 1 - inst.active_state;
                            render_slot(&emitter, &plugin_dir, &slot, inst, &accent_hex, false);
                        }
                        _ => {}
                    }
                }
            }
            "dial_event" => {
                if let Some(slot) = cmd.slot
                    && let Some(inst) = slots.get_mut(&slot)
                    && action_stem(&inst.action_id) == "CounterAction"
                {
                    let step = inst
                        .settings
                        .get("step")
                        .and_then(|v| v.as_f64())
                        .unwrap_or(1.0) as i64;
                    match cmd.event.as_deref().unwrap_or("") {
                        "turn" => inst.count += (cmd.delta.unwrap_or(0) as i64) * step,
                        "press" => inst.count += step,
                        "tap" => inst.count = 0,
                        _ => {}
                    }
                    inst.settings.insert("count".into(), json!(inst.count));
                    emitter.set_settings(&slot, inst.settings.clone());
                    render_slot(&emitter, &plugin_dir, &slot, inst, &accent_hex, false);
                    emitter.emit(&BridgeEvent::ActionConfigRows {
                        slot,
                        rows: build_action_config_rows(inst),
                    });
                }
            }
            "touch_strip_event" => {
                if let Some(slot) = cmd.slot
                    && let Some(inst) = slots.get_mut(&slot)
                    && action_stem(&inst.action_id) == "TouchStripBannerAction"
                {
                    match cmd.event.as_deref().unwrap_or("") {
                        "dial_turn" => {
                            let delta = (cmd.delta.unwrap_or(0) as i64) * 5;
                            inst.count = (inst.count + delta).clamp(0, 100);
                        }
                        "dial_press" => inst.count = 50,
                        "tap" | "long_tap" => {
                            if let Some(nx) = cmd.norm_x {
                                inst.count = (nx * 100.0).round().clamp(0.0, 100.0) as i64;
                            }
                        }
                        "swipe_left" => inst.count = (inst.count - 25).clamp(0, 100),
                        "swipe_right" => inst.count = (inst.count + 25).clamp(0, 100),
                        _ => {}
                    }
                    inst.settings.insert("count".into(), json!(inst.count));
                    emitter.set_settings(&slot, inst.settings.clone());
                    render_slot(&emitter, &plugin_dir, &slot, inst, &accent_hex, false);
                }
            }
            "shutdown" => break,
            _ => {}
        }
    }
}
