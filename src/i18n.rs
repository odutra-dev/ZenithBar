use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

static EN_US_JSON: &str = include_str!("../locales/en-us.json");
static PT_BR_JSON: &str = include_str!("../locales/pt-br.json");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct I18nStrings {
    // AppWindow Strings
    pub cpu_title: String,
    pub ram_title: String,
    pub gpu_title: String,
    pub disks_title: String,
    pub network_title: String,
    pub clock: String,
    pub temp: String,
    pub usage_per_core: String,
    #[serde(default = "default_usage_label")]
    pub usage: String,
    pub available: String,
    pub fan: String,
    pub local_ip: String,
    pub wan_ip: String,
    pub hotkey_hint: String,

    // SettingsWindow Header & Tabs
    pub window_title: String,
    pub header_title: String,
    pub header_desc: String,
    pub tab_general: String,
    pub tab_advanced: String,
    pub tab_style: String,
    pub tab_monitors: String,
    pub tab_hotkeys: String,

    // Tab General
    pub language_label: String,
    pub language_desc: String,
    pub dock_label: String,
    pub dock_desc: String,
    pub dock_left: String,
    pub dock_right: String,
    pub monitor_label: String,
    pub monitor_desc: String,
    #[serde(default)]
    pub monitor_primary: String,
    #[serde(default)]
    pub monitor_2: String,
    #[serde(default)]
    pub monitor_3: String,
    #[serde(default = "default_monitor_primary_tag")]
    pub monitor_primary_tag: String,
    #[serde(default = "default_btn_refresh_monitors")]
    pub btn_refresh_monitors: String,
    pub appbar_label: String,
    pub appbar_desc: String,
    pub always_top_label: String,
    pub always_top_desc: String,
    pub startup_label: String,
    pub startup_desc: String,
    pub initially_hidden_label: String,
    pub initially_hidden_desc: String,

    // Tab Advanced
    pub polling_label: String,
    pub polling_desc: String,
    pub tray_icon_label: String,
    pub tray_icon_desc: String,
    pub click_through_label: String,
    pub click_through_desc: String,
    pub collapse_menu_label: String,
    pub collapse_menu_desc: String,
    pub auto_update_label: String,
    pub auto_update_desc: String,
    #[serde(default = "default_renderer_label")]
    pub renderer_label: String,
    #[serde(default = "default_renderer_desc")]
    pub renderer_desc: String,
    #[serde(default = "default_renderer_auto")]
    pub renderer_auto: String,
    #[serde(default = "default_renderer_gpu")]
    pub renderer_gpu: String,
    #[serde(default = "default_renderer_software")]
    pub renderer_software: String,

    // Tab Style
    #[serde(default = "default_theme_label")]
    pub theme_label: String,
    #[serde(default = "default_theme_desc")]
    pub theme_desc: String,
    #[serde(default = "default_theme_auto")]
    pub theme_auto: String,
    #[serde(default = "default_theme_dark")]
    pub theme_dark: String,
    #[serde(default = "default_theme_light")]
    pub theme_light: String,
    #[serde(default = "default_backdrop_label")]
    pub backdrop_label: String,
    #[serde(default = "default_backdrop_desc")]
    pub backdrop_desc: String,
    #[serde(default = "default_backdrop_mica")]
    pub backdrop_mica: String,
    #[serde(default = "default_backdrop_acrylic")]
    pub backdrop_acrylic: String,
    #[serde(default = "default_backdrop_solid")]
    pub backdrop_solid: String,
    #[serde(default = "default_system_accent_label")]
    pub system_accent_label: String,
    #[serde(default = "default_system_accent_desc")]
    pub system_accent_desc: String,
    pub sidebar_width_label: String,
    pub sidebar_width_desc: String,
    pub bg_opacity_label: String,
    pub bg_opacity_desc: String,
    pub text_align_label: String,
    pub text_align_desc: String,
    pub align_left: String,
    pub align_right: String,
    pub show_hostname_label: String,
    pub show_hostname_desc: String,
    pub show_clock_label: String,
    pub show_clock_desc: String,
    pub clock_24hr_label: String,
    pub clock_24hr_desc: String,
    pub alert_blink_label: String,
    pub alert_blink_desc: String,

    // Tab Hardware
    pub enable_cpu_label: String,
    pub enable_cpu_desc: String,
    pub show_cores_label: String,
    pub show_cores_desc: String,
    #[serde(default = "default_cpu_alert_temp_label")]
    pub cpu_alert_temp_label: String,
    #[serde(default = "default_cpu_alert_temp_desc")]
    pub cpu_alert_temp_desc: String,
    pub enable_ram_label: String,
    pub enable_ram_desc: String,
    pub enable_gpu_label: String,
    pub enable_gpu_desc: String,
    #[serde(default = "default_gpu_alert_temp_label")]
    pub gpu_alert_temp_label: String,
    #[serde(default = "default_gpu_alert_temp_desc")]
    pub gpu_alert_temp_desc: String,
    pub enable_disks_label: String,
    pub enable_disks_desc: String,
    pub show_all_disks_label: String,
    pub show_all_disks_desc: String,
    pub enable_network_label: String,
    pub enable_network_desc: String,
    pub show_sparklines_label: String,
    pub show_sparklines_desc: String,

    // Tab Hotkeys
    pub hotkey_toggle_label: String,
    pub hotkey_toggle_desc: String,
    pub hotkey_edge_label: String,
    pub hotkey_edge_desc: String,
    pub hotkey_screen_label: String,
    pub hotkey_screen_desc: String,
    #[serde(default)]
    pub appbar_pause_warning: String,
    pub hotkey_reserve_label: String,
    pub hotkey_reserve_desc: String,

    // Buttons
    pub btn_cancel: String,
    pub btn_apply: String,
    pub btn_save: String,

    // Tray Menu
    pub tray_toggle: String,
    pub tray_settings: String,
    pub tray_toggle_edge: String,
    pub tray_cycle_monitor: String,
    pub tray_reload_sensors: String,
    pub tray_github: String,
    pub tray_exit: String,

    // Updates
    pub btn_check_update: String,
    pub update_checking: String,
    pub update_available_title: String,
    pub update_available_msg: String,
    pub update_new_version: String,
    pub update_current_version: String,
    pub update_ask_prompt: String,
    pub update_up_to_date_title: String,
    pub update_up_to_date_msg: String,
    pub update_downloading: String,
    pub update_failed: String,

    // PawnIO CPU Sensor Setup
    #[serde(default = "default_pawnio_label")]
    pub pawnio_label: String,
    #[serde(default = "default_pawnio_desc")]
    pub pawnio_desc: String,
    #[serde(default = "default_btn_setup_pawnio")]
    pub btn_setup_pawnio: String,
    #[serde(default = "default_pawnio_prompt_title")]
    pub pawnio_prompt_title: String,
    #[serde(default = "default_pawnio_prompt_msg")]
    pub pawnio_prompt_msg: String,
    #[serde(default = "default_pawnio_setup_ok")]
    pub pawnio_setup_ok: String,
    #[serde(default = "default_pawnio_setup_err")]
    pub pawnio_setup_err: String,
}

fn default_usage_label() -> String {
    "uso".to_string()
}
fn default_monitor_primary_tag() -> String {
    "Primary".to_string()
}
fn default_btn_refresh_monitors() -> String {
    "Refresh".to_string()
}
fn default_cpu_alert_temp_label() -> String {
    "  └ CPU Alert Temperature".to_string()
}
fn default_cpu_alert_temp_desc() -> String {
    "Highlights CPU card in red at or above this temperature".to_string()
}
fn default_gpu_alert_temp_label() -> String {
    "  └ GPU Alert Temperature".to_string()
}
fn default_gpu_alert_temp_desc() -> String {
    "Highlights GPU card in red at or above this temperature".to_string()
}
fn default_renderer_label() -> String {
    "Graphics Renderer".to_string()
}
fn default_renderer_desc() -> String {
    "GPU for smoothness or Software (CPU) for zero GPU use in games (auto-restarts)".to_string()
}
fn default_renderer_auto() -> String {
    "Auto".to_string()
}
fn default_renderer_gpu() -> String {
    "GPU".to_string()
}
fn default_renderer_software() -> String {
    "CPU".to_string()
}
fn default_theme_label() -> String {
    "Appearance Theme".to_string()
}
fn default_theme_desc() -> String {
    "Choose dark, light, or follow your system theme".to_string()
}
fn default_theme_auto() -> String {
    "Auto".to_string()
}
fn default_theme_dark() -> String {
    "Dark".to_string()
}
fn default_theme_light() -> String {
    "Light".to_string()
}
fn default_backdrop_label() -> String {
    "Window Backdrop (Windows 11)".to_string()
}
fn default_backdrop_desc() -> String {
    "Acrylic keeps fixed frosted blur even unfocused; Mica follows active focus; Solid is opaque"
        .to_string()
}
fn default_backdrop_mica() -> String {
    "Mica".to_string()
}
fn default_backdrop_acrylic() -> String {
    "Acrylic".to_string()
}
fn default_backdrop_solid() -> String {
    "Solid".to_string()
}
fn default_system_accent_label() -> String {
    "Use System Accent Color".to_string()
}
fn default_system_accent_desc() -> String {
    "Matches your OS accent color for highlights and controls".to_string()
}
fn default_pawnio_label() -> String {
    "  └ CPU Temperature Driver (PawnIO)".to_string()
}
fn default_pawnio_desc() -> String {
    "Downloads signed PawnIO driver + sensor service for CPU temp".to_string()
}
fn default_btn_setup_pawnio() -> String {
    "Install / Repair".to_string()
}
fn default_pawnio_prompt_title() -> String {
    "ZenithBar - Enable CPU Temperature".to_string()
}
fn default_pawnio_prompt_msg() -> String {
    "Windows does not expose your CPU die temperature without a hardware driver.\n\nWould you like ZenithBar to automatically download and install the signed PawnIO driver and background sensor service? (Requires one Administrator confirmation).".to_string()
}
fn default_pawnio_setup_ok() -> String {
    "PawnIO driver and sensor service installed successfully!".to_string()
}
fn default_pawnio_setup_err() -> String {
    "Failed to configure PawnIO sensor service:".to_string()
}

impl Default for I18nStrings {
    fn default() -> Self {
        serde_json::from_str(EN_US_JSON).expect("Built-in en-us.json must be valid JSON")
    }
}

pub fn load_locale(culture: &str) -> I18nStrings {
    let lower = culture.to_lowercase();
    let norm = lower.replace('_', "-");

    let possible_paths = [
        PathBuf::from(format!("locales/{}.json", norm)),
        PathBuf::from(format!("locales/{}.json", lower)),
        PathBuf::from(format!("../locales/{}.json", norm)),
    ];

    load_locale_from_paths(culture, &possible_paths)
}

pub(crate) fn load_locale_from_paths(culture: &str, candidates: &[PathBuf]) -> I18nStrings {
    let norm = culture.to_lowercase().replace('_', "-");

    let bundled = || {
        if norm.starts_with("pt") {
            serde_json::from_str::<I18nStrings>(PT_BR_JSON).unwrap_or_default()
        } else {
            I18nStrings::default()
        }
    };

    for path in candidates {
        let p: &Path = path.as_path();
        if p.is_file()
            && let Ok(content) = fs::read_to_string(p)
            && let Ok(mut parsed) = serde_json::from_str::<I18nStrings>(&content)
        {
            if parsed.appbar_pause_warning.trim().is_empty() {
                parsed.appbar_pause_warning = bundled().appbar_pause_warning;
            }
            return parsed;
        }
    }

    bundled()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "zenithbar_i18n_{}_{}_{}",
            label,
            std::process::id(),
            nanos
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn embedded_locales_deserialize_with_non_empty_core_labels() {
        let en = serde_json::from_str::<I18nStrings>(EN_US_JSON).unwrap();
        let pt = serde_json::from_str::<I18nStrings>(PT_BR_JSON).unwrap();

        for s in [&en, &pt] {
            assert!(!s.cpu_title.trim().is_empty());
            assert!(!s.ram_title.trim().is_empty());
            assert!(!s.gpu_title.trim().is_empty());
            assert!(!s.disks_title.trim().is_empty());
            assert!(!s.network_title.trim().is_empty());
            assert!(!s.available.trim().is_empty());
            assert!(!s.usage.trim().is_empty());
            assert!(!s.tray_reload_sensors.trim().is_empty());
        }
        assert_ne!(en.cpu_title, pt.cpu_title);
    }

    #[test]
    fn load_locale_from_paths_normalizes_culture_and_falls_back_to_english() {
        let pt_under = load_locale_from_paths("pt_BR", &[]);
        let pt_upper = load_locale_from_paths("PT-pt", &[]);
        let en = load_locale_from_paths("en-US", &[]);
        let unknown = load_locale_from_paths("fr-FR", &[]);

        let expected_pt: I18nStrings = serde_json::from_str(PT_BR_JSON).unwrap();
        assert_eq!(pt_under.cpu_title, expected_pt.cpu_title);
        assert_eq!(pt_upper.cpu_title, expected_pt.cpu_title);
        assert_eq!(unknown.cpu_title, en.cpu_title);
    }

    #[test]
    fn load_locale_from_paths_prefers_valid_external_file_and_ignores_corrupt_file() {
        let dir = unique_temp_dir("override");
        let valid_path = dir.join("custom.json");
        let corrupt_path = dir.join("broken.json");

        let custom = I18nStrings {
            cpu_title: "CUSTOM CPU".to_string(),
            ..Default::default()
        };
        fs::write(&valid_path, serde_json::to_string(&custom).unwrap()).unwrap();
        fs::write(&corrupt_path, "{ broken json").unwrap();

        let loaded = load_locale_from_paths("en-US", &[corrupt_path.clone(), valid_path]);
        assert_eq!(loaded.cpu_title, "CUSTOM CPU");

        let fallback = load_locale_from_paths("pt-BR", &[corrupt_path]);
        assert_eq!(
            fallback.cpu_title,
            serde_json::from_str::<I18nStrings>(PT_BR_JSON)
                .unwrap()
                .cpu_title
        );

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn bundled_locales_have_matching_nonempty_strings() {
        let en: serde_json::Map<String, serde_json::Value> =
            serde_json::from_str(EN_US_JSON).unwrap();
        let pt: serde_json::Map<String, serde_json::Value> =
            serde_json::from_str(PT_BR_JSON).unwrap();
        assert_eq!(en.len(), pt.len());
        for key in en.keys() {
            for dict in [&en, &pt] {
                assert!(
                    dict.get(key)
                        .and_then(|v| v.as_str())
                        .is_some_and(|s| !s.trim().is_empty()),
                    "invalid translation: {key}"
                );
            }
        }
    }

    #[test]
    fn older_translations_keep_overrides_and_use_localized_appbar_warning() {
        let dir = unique_temp_dir("appbar");
        for (culture, source, prompt) in [
            ("pt-BR", PT_BR_JSON, "Pausar a reserva"),
            ("en-US", EN_US_JSON, "Pause desktop"),
        ] {
            let path = dir.join(format!("{culture}.json"));
            let mut external: serde_json::Value = serde_json::from_str(source).unwrap();
            external["cpu_title"] = "Custom CPU".into();
            external
                .as_object_mut()
                .unwrap()
                .remove("appbar_pause_warning");
            fs::write(&path, external.to_string()).unwrap();
            let loaded = load_locale_from_paths(culture, &[path]);
            assert_eq!(loaded.cpu_title, "Custom CPU");
            assert!(loaded.appbar_pause_warning.starts_with(prompt));
            assert!(loaded.appbar_pause_warning.contains("Ctrl+Shift+R"));
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn bundled_locales_include_non_empty_pawnio_strings() {
        for loc in ["en-US", "pt-BR"] {
            let s = load_locale_from_paths(loc, &[]);
            assert!(!s.pawnio_label.is_empty(), "{loc} missing pawnio_label");
            assert!(!s.pawnio_desc.is_empty(), "{loc} missing pawnio_desc");
            assert!(
                !s.btn_setup_pawnio.is_empty(),
                "{loc} missing btn_setup_pawnio"
            );
            assert!(
                !s.pawnio_prompt_title.is_empty(),
                "{loc} missing pawnio_prompt_title"
            );
            assert!(
                !s.pawnio_prompt_msg.is_empty(),
                "{loc} missing pawnio_prompt_msg"
            );
            assert!(
                !s.pawnio_setup_ok.is_empty(),
                "{loc} missing pawnio_setup_ok"
            );
            assert!(
                !s.pawnio_setup_err.is_empty(),
                "{loc} missing pawnio_setup_err"
            );
            assert!(
                !s.monitor_primary_tag.is_empty(),
                "{loc} missing monitor_primary_tag"
            );
            assert!(
                !s.btn_refresh_monitors.is_empty(),
                "{loc} missing btn_refresh_monitors"
            );
            assert!(
                !s.cpu_alert_temp_label.is_empty(),
                "{loc} missing cpu_alert_temp_label"
            );
            assert!(
                !s.cpu_alert_temp_desc.is_empty(),
                "{loc} missing cpu_alert_temp_desc"
            );
            assert!(
                !s.gpu_alert_temp_label.is_empty(),
                "{loc} missing gpu_alert_temp_label"
            );
            assert!(
                !s.gpu_alert_temp_desc.is_empty(),
                "{loc} missing gpu_alert_temp_desc"
            );
            assert!(
                !s.alert_blink_desc.contains("80°C"),
                "{loc} alert_blink_desc must not hardcode 80°C"
            );
            assert!(!s.renderer_label.is_empty(), "{loc} missing renderer_label");
            assert!(!s.renderer_desc.is_empty(), "{loc} missing renderer_desc");
            assert!(!s.renderer_auto.is_empty(), "{loc} missing renderer_auto");
            assert!(!s.renderer_gpu.is_empty(), "{loc} missing renderer_gpu");
            assert!(
                !s.renderer_software.is_empty(),
                "{loc} missing renderer_software"
            );
            assert!(!s.theme_label.is_empty(), "{loc} missing theme_label");
            assert!(!s.theme_desc.is_empty(), "{loc} missing theme_desc");
            assert!(!s.theme_auto.is_empty(), "{loc} missing theme_auto");
            assert!(!s.theme_dark.is_empty(), "{loc} missing theme_dark");
            assert!(!s.theme_light.is_empty(), "{loc} missing theme_light");
            assert!(!s.backdrop_label.is_empty(), "{loc} missing backdrop_label");
            assert!(!s.backdrop_desc.is_empty(), "{loc} missing backdrop_desc");
            assert!(!s.backdrop_mica.is_empty(), "{loc} missing backdrop_mica");
            assert!(
                !s.backdrop_acrylic.is_empty(),
                "{loc} missing backdrop_acrylic"
            );
            assert!(!s.backdrop_solid.is_empty(), "{loc} missing backdrop_solid");
            assert!(
                !s.system_accent_label.is_empty(),
                "{loc} missing system_accent_label"
            );
            assert!(
                !s.system_accent_desc.is_empty(),
                "{loc} missing system_accent_desc"
            );
        }
    }
}
