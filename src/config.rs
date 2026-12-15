use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub const KNOWN_MODULES: [&str; 5] = ["cpu", "ram", "gpu", "disks", "network"];
pub const MIN_ALERT_TEMP_C: u32 = 40;
pub const MAX_ALERT_TEMP_C: u32 = 110;
pub const DEFAULT_ALERT_TEMP_C: u32 = 80;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct AppConfig {
    // Aba Geral (General)
    #[serde(default = "default_dock_edge")]
    pub dock_edge: String, // "Left" ou "Right"

    #[serde(default = "default_screen_index")]
    pub screen_index: usize,

    #[serde(default = "default_empty_string")]
    pub screen_id: String,

    #[serde(default = "default_culture")]
    pub culture: String, // "pt-BR", "en-US", etc.

    #[serde(default = "default_true")]
    pub use_app_bar: bool,

    #[serde(default = "default_true")]
    pub always_top: bool,

    #[serde(default = "default_true")]
    pub auto_update: bool,

    #[serde(default = "default_false")]
    pub run_at_startup: bool,

    // Aba Avançado (Advanced)
    #[serde(default = "default_ui_scale")]
    pub ui_scale: f32,

    #[serde(default = "default_zero_i32")]
    pub x_offset: i32,

    #[serde(default = "default_zero_i32")]
    pub y_offset: i32,

    #[serde(default = "default_polling_interval")]
    pub polling_interval: u64,

    #[serde(default = "default_true")]
    pub toolbar_mode: bool,

    #[serde(default = "default_false")]
    pub click_through: bool,

    #[serde(default = "default_true")]
    pub show_tray_icon: bool,

    #[serde(default = "default_false")]
    pub collapse_menu_bar: bool,

    #[serde(default = "default_false")]
    pub initially_hidden: bool,

    #[serde(default = "default_renderer_mode")]
    pub renderer_mode: String, // "Auto", "GPU", "Software"

    // Aba Personalização (Customize)
    #[serde(default = "default_sidebar_width")]
    pub sidebar_width: u32,

    #[serde(default = "default_theme_mode")]
    pub theme_mode: String, // "Auto", "Dark", "Light"

    #[serde(default = "default_backdrop_mode")]
    pub backdrop_mode: String, // "Mica", "Acrylic", "Solid"

    #[serde(default = "default_false")]
    pub use_system_accent: bool,

    #[serde(default = "default_false")]
    pub auto_bg_color: bool,

    #[serde(default = "default_bg_color")]
    pub bg_color: String,

    #[serde(default = "default_bg_opacity")]
    pub bg_opacity: f32,

    #[serde(default = "default_text_align")]
    pub text_align: String, // "Left", "Right"

    #[serde(default = "default_font_size")]
    pub font_size: u32,

    #[serde(default = "default_font_color")]
    pub font_color: String,

    #[serde(default = "default_alert_color")]
    pub alert_font_color: String,

    #[serde(default = "default_true")]
    pub alert_blink: bool,

    #[serde(default = "default_true")]
    pub show_machine_name: bool,

    #[serde(default = "default_true")]
    pub show_clock: bool,

    #[serde(default = "default_true")]
    pub clock_24hr: bool,

    #[serde(default = "default_date_format")]
    pub date_setting: String, // "Disabled", "Short", "Normal", "Long"

    // Aba Monitores & Hardware
    #[serde(default = "default_true")]
    pub enable_cpu: bool,

    #[serde(default = "default_true")]
    pub enable_ram: bool,

    #[serde(default = "default_true")]
    pub enable_gpu: bool,

    #[serde(default = "default_true")]
    pub enable_disks: bool,

    #[serde(default = "default_true")]
    pub enable_network: bool,

    #[serde(default = "default_true")]
    pub show_cpu_cores: bool,

    #[serde(default = "default_false")]
    pub show_all_disks: bool,

    #[serde(default = "default_true")]
    pub show_sparklines: bool,

    #[serde(default = "default_module_order")]
    pub module_order: Vec<String>,

    #[serde(default = "default_alert_temp")]
    pub cpu_alert_temp: u32,

    #[serde(default = "default_alert_temp")]
    pub gpu_alert_temp: u32,

    // Aba Atalhos de Teclado
    #[serde(default = "default_toggle_hotkey")]
    pub hotkey_toggle: String,

    #[serde(default = "default_empty_string")]
    pub hotkey_cycle_edge: String,

    #[serde(default = "default_empty_string")]
    pub hotkey_cycle_screen: String,

    #[serde(default = "default_empty_string")]
    pub hotkey_reserve_space: String,

    // Nomes personalizados editáveis na interface (vazio = detectado automaticamente)
    #[serde(default = "default_empty_string")]
    pub custom_hostname: String,

    #[serde(default = "default_empty_string")]
    pub custom_cpu_name: String,

    #[serde(default = "default_empty_string")]
    pub custom_gpu_name: String,

    #[serde(default = "default_empty_string")]
    pub custom_net_name: String,

    #[serde(default = "default_false")]
    pub pawnio_prompt_dismissed: bool,
}

fn default_dock_edge() -> String {
    "Right".to_string()
}
fn default_screen_index() -> usize {
    0
}
fn default_culture() -> String {
    "en-US".to_string()
}
fn default_true() -> bool {
    true
}
fn default_false() -> bool {
    false
}
fn default_zero_i32() -> i32 {
    0
}
fn default_ui_scale() -> f32 {
    1.0
}
fn default_polling_interval() -> u64 {
    1000
}
fn default_sidebar_width() -> u32 {
    300
}
fn default_bg_color() -> String {
    "#0f1015".to_string()
}
fn default_bg_opacity() -> f32 {
    0.95
}
fn default_text_align() -> String {
    "Left".to_string()
}
fn default_font_size() -> u32 {
    14
}
fn default_font_color() -> String {
    "#ffffff".to_string()
}
fn default_alert_color() -> String {
    "#ef4444".to_string()
}
fn default_date_format() -> String {
    "Normal".to_string()
}
fn default_module_order() -> Vec<String> {
    vec![
        "cpu".to_string(),
        "ram".to_string(),
        "gpu".to_string(),
        "disks".to_string(),
        "network".to_string(),
    ]
}
fn default_alert_temp() -> u32 {
    DEFAULT_ALERT_TEMP_C
}
fn default_renderer_mode() -> String {
    "Auto".to_string()
}
fn default_theme_mode() -> String {
    "Dark".to_string()
}
fn default_backdrop_mode() -> String {
    "Acrylic".to_string()
}
fn default_toggle_hotkey() -> String {
    "Ctrl+Shift+S".to_string()
}
fn default_empty_string() -> String {
    String::new()
}

pub fn normalize_renderer_mode(s: &str) -> String {
    match s.trim().to_ascii_lowercase().as_str() {
        "gpu" | "femtovg" | "hardware" => "GPU".to_string(),
        "software" | "cpu" | "sw" => "Software".to_string(),
        _ => "Auto".to_string(),
    }
}

pub fn normalize_theme_mode(s: &str) -> String {
    match s.trim().to_ascii_lowercase().as_str() {
        "auto" | "system" => "Auto".to_string(),
        "light" | "claro" => "Light".to_string(),
        _ => "Dark".to_string(),
    }
}

pub fn normalize_backdrop_mode(s: &str) -> String {
    match s.trim().to_ascii_lowercase().as_str() {
        "mica" => "Mica".to_string(),
        "solid" | "solido" | "sólido" => "Solid".to_string(),
        _ => "Acrylic".to_string(),
    }
}

pub fn normalize_bg_opacity(v: f32) -> f32 {
    if v.is_finite() {
        v.clamp(0.0, 1.0)
    } else {
        default_bg_opacity()
    }
}

pub fn normalize_module_order(order: &[String]) -> Vec<String> {
    let mut normalized = Vec::with_capacity(KNOWN_MODULES.len());
    for entry in order {
        let lower = entry.trim().to_ascii_lowercase();
        if KNOWN_MODULES.contains(&lower.as_str()) && !normalized.contains(&lower) {
            normalized.push(lower);
        }
    }
    for &known in &KNOWN_MODULES {
        if !normalized.iter().any(|item| item == known) {
            normalized.push(known.to_string());
        }
    }
    normalized
}

pub fn move_module_up(order: &mut Vec<String>, module_id: &str) -> bool {
    *order = normalize_module_order(order);
    let target = module_id.trim().to_ascii_lowercase();
    if let Some(idx) = order.iter().position(|id| id == &target)
        && idx > 0
    {
        order.swap(idx - 1, idx);
        return true;
    }
    false
}

pub fn move_module_down(order: &mut Vec<String>, module_id: &str) -> bool {
    *order = normalize_module_order(order);
    let target = module_id.trim().to_ascii_lowercase();
    if let Some(idx) = order.iter().position(|id| id == &target)
        && idx + 1 < order.len()
    {
        order.swap(idx, idx + 1);
        return true;
    }
    false
}

#[allow(dead_code)]
pub fn is_temp_alert_active(alert_enabled: bool, temp_c: Option<f32>, threshold_c: u32) -> bool {
    alert_enabled && temp_c.is_some_and(|t| t > 0.0 && t >= threshold_c as f32)
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            dock_edge: default_dock_edge(),
            screen_index: default_screen_index(),
            screen_id: default_empty_string(),
            culture: default_culture(),
            use_app_bar: default_true(),
            always_top: default_true(),
            auto_update: default_true(),
            run_at_startup: default_false(),
            ui_scale: default_ui_scale(),
            x_offset: default_zero_i32(),
            y_offset: default_zero_i32(),
            polling_interval: default_polling_interval(),
            toolbar_mode: default_true(),
            click_through: default_false(),
            show_tray_icon: default_true(),
            collapse_menu_bar: default_false(),
            initially_hidden: default_false(),
            renderer_mode: default_renderer_mode(),
            sidebar_width: default_sidebar_width(),
            theme_mode: default_theme_mode(),
            backdrop_mode: default_backdrop_mode(),
            use_system_accent: default_false(),
            auto_bg_color: default_false(),
            bg_color: default_bg_color(),
            bg_opacity: default_bg_opacity(),
            text_align: default_text_align(),
            font_size: default_font_size(),
            font_color: default_font_color(),
            alert_font_color: default_alert_color(),
            alert_blink: default_true(),
            show_machine_name: default_true(),
            show_clock: default_true(),
            clock_24hr: default_true(),
            date_setting: default_date_format(),
            enable_cpu: default_true(),
            enable_ram: default_true(),
            enable_gpu: default_true(),
            enable_disks: default_true(),
            enable_network: default_true(),
            show_cpu_cores: default_true(),
            show_all_disks: default_false(),
            show_sparklines: default_true(),
            module_order: default_module_order(),
            cpu_alert_temp: default_alert_temp(),
            gpu_alert_temp: default_alert_temp(),
            hotkey_toggle: default_toggle_hotkey(),
            hotkey_cycle_edge: default_empty_string(),
            hotkey_cycle_screen: default_empty_string(),
            hotkey_reserve_space: default_empty_string(),
            custom_hostname: default_empty_string(),
            custom_cpu_name: default_empty_string(),
            custom_gpu_name: default_empty_string(),
            custom_net_name: default_empty_string(),
            pawnio_prompt_dismissed: default_false(),
        }
    }
}

pub fn resolve_portable_file_path(
    exe_dir: Option<&Path>,
    cwd_dir: Option<&Path>,
    file_name: &str,
) -> Option<PathBuf> {
    if let Some(dir) = exe_dir {
        let candidate = dir.join(file_name);
        if candidate.exists() {
            return Some(candidate);
        }
    }
    if let Some(dir) = cwd_dir {
        let candidate = dir.join(file_name);
        if candidate.exists() {
            return Some(candidate);
        }
    }
    None
}

impl AppConfig {
    pub fn is_dock_right(&self) -> bool {
        self.dock_edge.eq_ignore_ascii_case("Right")
    }

    pub fn set_dock_right(&mut self, is_right: bool) {
        self.dock_edge = if is_right {
            "Right".to_string()
        } else {
            "Left".to_string()
        };
    }

    pub fn config_path() -> PathBuf {
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(Path::to_path_buf));
        let cwd_dir = std::env::current_dir().ok();
        if let Some(portable) =
            resolve_portable_file_path(exe_dir.as_deref(), cwd_dir.as_deref(), "Settings.json")
        {
            return portable;
        }
        let local = PathBuf::from("Settings.json");

        // Tenta APPDATA / LOCALAPPDATA no Windows
        #[cfg(target_os = "windows")]
        if let Ok(appdata) = std::env::var("LOCALAPPDATA").or_else(|_| std::env::var("APPDATA")) {
            let mut p = PathBuf::from(appdata);
            p.push("ZenithBar");
            let _ = fs::create_dir_all(&p);
            p.push("Settings.json");
            return p;
        }

        // Tenta XDG_CONFIG_HOME ou ~/.config no Linux
        #[cfg(not(target_os = "windows"))]
        {
            let config_dir = if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
                PathBuf::from(xdg).join("zenithbar")
            } else if let Ok(home) = std::env::var("HOME") {
                PathBuf::from(home).join(".config").join("zenithbar")
            } else {
                return local;
            };
            let _ = fs::create_dir_all(&config_dir);
            config_dir.join("Settings.json")
        }

        #[cfg(target_os = "windows")]
        local
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        let legacy = Path::new("config.toml");
        let (cfg, should_save) = Self::load_from_paths(&path, Some(legacy));
        if should_save {
            let _ = cfg.save_to(&path);
            cfg.apply_startup();
        }
        cfg
    }

    pub(crate) fn load_from_paths(
        settings_path: &Path,
        legacy_toml: Option<&Path>,
    ) -> (Self, bool) {
        if let Ok(content) = fs::read_to_string(settings_path)
            && let Ok(mut cfg) = serde_json::from_str::<Self>(&content)
        {
            cfg.polling_interval = cfg.polling_interval.clamp(100, 10_000);
            cfg.sidebar_width = cfg.sidebar_width.clamp(180, 360);
            cfg.cpu_alert_temp = cfg.cpu_alert_temp.clamp(MIN_ALERT_TEMP_C, MAX_ALERT_TEMP_C);
            cfg.gpu_alert_temp = cfg.gpu_alert_temp.clamp(MIN_ALERT_TEMP_C, MAX_ALERT_TEMP_C);
            cfg.module_order = normalize_module_order(&cfg.module_order);
            cfg.renderer_mode = normalize_renderer_mode(&cfg.renderer_mode);
            cfg.theme_mode = normalize_theme_mode(&cfg.theme_mode);
            cfg.backdrop_mode = normalize_backdrop_mode(&cfg.backdrop_mode);
            cfg.bg_opacity = normalize_bg_opacity(cfg.bg_opacity);
            let restore_appbar = cfg!(windows) && !cfg.use_app_bar;
            cfg.use_app_bar |= restore_appbar;
            return (cfg, restore_appbar);
        }

        // Caso exista um config.toml legado da versão anterior, migra automaticamente
        if let Some(toml_legacy) = legacy_toml
            && toml_legacy.exists()
            && let Ok(content) = fs::read_to_string(toml_legacy)
        {
            #[derive(Deserialize)]
            struct LegacyConfig {
                refresh_interval_ms: Option<u64>,
                dock_right: Option<bool>,
                use_appbar: Option<bool>,
                bar_width: Option<u32>,
                monitor_index: Option<usize>,
                show_all_disks: Option<bool>,
                show_gpu: Option<bool>,
                show_sparklines: Option<bool>,
            }
            if let Ok(legacy) = toml::from_str::<LegacyConfig>(&content) {
                let mut cfg = Self::default();
                if let Some(r) = legacy.refresh_interval_ms {
                    cfg.polling_interval = r.clamp(100, 10_000);
                }
                if let Some(d) = legacy.dock_right {
                    cfg.set_dock_right(d);
                }
                if let Some(u) = legacy.use_appbar {
                    cfg.use_app_bar = cfg!(windows) || u;
                }
                if let Some(w) = legacy.bar_width {
                    cfg.sidebar_width = w.clamp(180, 360);
                }
                if let Some(m) = legacy.monitor_index {
                    cfg.screen_index = m;
                }
                if let Some(ad) = legacy.show_all_disks {
                    cfg.show_all_disks = ad;
                }
                if let Some(g) = legacy.show_gpu {
                    cfg.enable_gpu = g;
                }
                if let Some(s) = legacy.show_sparklines {
                    cfg.show_sparklines = s;
                }
                cfg.sidebar_width = cfg.sidebar_width.clamp(180, 360);
                return (cfg, true);
            }
        }

        (Self::default(), true)
    }

    pub(crate) fn save_to(&self, path: &Path) -> Result<(), std::io::Error> {
        let serialized = serde_json::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        fs::write(path, serialized)
    }

    pub fn save(&self) -> Result<(), std::io::Error> {
        let path = Self::config_path();
        self.save_to(&path)?;

        self.apply_startup();

        Ok(())
    }

    pub fn apply_startup(&self) {
        #[cfg(target_os = "windows")]
        self.apply_windows_startup();

        #[cfg(not(target_os = "windows"))]
        self.apply_linux_startup();
    }

    #[cfg(not(target_os = "windows"))]
    pub fn apply_linux_startup(&self) {
        let autostart_dir = if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
            PathBuf::from(xdg).join("autostart")
        } else if let Ok(home) = std::env::var("HOME") {
            PathBuf::from(home).join(".config").join("autostart")
        } else {
            return;
        };

        let desktop_file = autostart_dir.join("zenithbar.desktop");

        if self.run_at_startup {
            let _ = fs::create_dir_all(&autostart_dir);
            let exe_path = std::env::current_exe()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_else(|_| "zenithbar".to_string());

            if let Some(data_home) = std::env::var_os("XDG_DATA_HOME")
                .map(std::path::PathBuf::from)
                .or_else(|| {
                    std::env::var_os("HOME")
                        .map(|h| std::path::PathBuf::from(h).join(".local/share"))
                })
            {
                let icon_dir = data_home.join("icons/hicolor/512x512/apps");
                let icon_dest = icon_dir.join("zenithbar.png");
                if !icon_dest.exists() {
                    let _ = fs::create_dir_all(&icon_dir);
                    const ICON_BYTES: &[u8] = include_bytes!("../assets/icon.png");
                    let _ = fs::write(&icon_dest, ICON_BYTES);
                }
            }

            let content = format!(
                "[Desktop Entry]\n\
                 Type=Application\n\
                 Name=ZenithBar\n\
                 Comment=Modern, lightweight hardware telemetry sidebar\n\
                 Exec={}\n\
                 Icon=zenithbar\n\
                 Terminal=false\n\
                 Categories=System;Monitor;\n",
                exe_path
            );
            let _ = fs::write(desktop_file, content);
        } else if desktop_file.exists() {
            let _ = fs::remove_file(desktop_file);
        }
    }

    #[cfg(target_os = "windows")]
    pub fn apply_windows_startup(&self) {
        use windows::Win32::System::Registry::{
            HKEY_CURRENT_USER, KEY_SET_VALUE, REG_SZ, RegCloseKey, RegDeleteValueW, RegOpenKeyExW,
            RegSetValueExW,
        };
        use windows::core::HSTRING;

        unsafe {
            let mut hkey = windows::Win32::System::Registry::HKEY::default();
            let subkey = HSTRING::from("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
            let key_name = HSTRING::from("ZenithBar");

            let res = RegOpenKeyExW(
                HKEY_CURRENT_USER,
                &subkey,
                Some(0),
                KEY_SET_VALUE,
                &mut hkey,
            );

            if res.is_ok() {
                if self.run_at_startup {
                    if let Ok(exe_path) = std::env::current_exe() {
                        let path_str = format!("\"{}\"", exe_path.to_string_lossy());
                        let wide: Vec<u16> =
                            path_str.encode_utf16().chain(std::iter::once(0)).collect();
                        let bytes: &[u8] =
                            std::slice::from_raw_parts(wide.as_ptr() as *const u8, wide.len() * 2);
                        let _ = RegSetValueExW(hkey, &key_name, Some(0), REG_SZ, Some(bytes));
                    }
                } else {
                    let _ = RegDeleteValueW(hkey, &key_name);
                }
                let _ = RegCloseKey(hkey);
            }
        }
    }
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
            "zenithbar_cfg_{}_{}_{}",
            label,
            std::process::id(),
            nanos
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn polling_interval_is_bounded_before_conversion_to_ui_integer() {
        let dir = unique_temp_dir("polling");
        let settings = dir.join("Settings.json");
        let legacy = dir.join("config.toml");
        fs::write(&legacy, "refresh_interval_ms = 0").unwrap();
        let (cfg, _) = AppConfig::load_from_paths(&settings, Some(&legacy));
        assert_eq!(cfg.polling_interval, 100);
        fs::write(&settings, r#"{"PollingInterval":4294967295}"#).unwrap();
        let (cfg, _) = AppConfig::load_from_paths(&settings, None);
        assert_eq!(cfg.polling_interval, 10_000);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn default_config_values_are_sensible() {
        let cfg = AppConfig::default();
        assert_eq!(cfg.dock_edge, "Right");
        assert!(cfg.is_dock_right());
        assert_eq!(cfg.culture, "en-US");
        assert_eq!(cfg.polling_interval, 1000);
        assert_eq!(cfg.sidebar_width, 300);
        assert_eq!(cfg.hotkey_toggle, "Ctrl+Shift+S");
        assert_eq!(
            cfg.module_order,
            vec!["cpu", "ram", "gpu", "disks", "network"]
        );
        assert!(
            cfg.enable_cpu
                && cfg.enable_ram
                && cfg.enable_gpu
                && cfg.enable_disks
                && cfg.enable_network
        );
    }

    #[test]
    fn dock_edge_helpers_toggle_and_match_case_insensitively() {
        let mut cfg = AppConfig {
            dock_edge: "right".to_string(),
            ..Default::default()
        };
        assert!(cfg.is_dock_right());

        cfg.set_dock_right(false);
        assert_eq!(cfg.dock_edge, "Left");
        assert!(!cfg.is_dock_right());

        cfg.set_dock_right(true);
        assert_eq!(cfg.dock_edge, "Right");
        assert!(cfg.is_dock_right());
    }

    #[test]
    fn json_round_trip_uses_pascal_case_and_partial_defaults() {
        let dir = unique_temp_dir("roundtrip");
        let settings_path = dir.join("Settings.json");

        let cfg = AppConfig {
            culture: "pt-BR".to_string(),
            sidebar_width: 250,
            custom_cpu_name: "Ryzen 7".to_string(),
            ..Default::default()
        };
        cfg.save_to(&settings_path).unwrap();

        let raw = fs::read_to_string(&settings_path).unwrap();
        assert!(raw.contains("\"Culture\": \"pt-BR\""));
        assert!(raw.contains("\"SidebarWidth\": 250"));

        let (loaded, should_save) = AppConfig::load_from_paths(&settings_path, None);
        assert!(!should_save);
        assert_eq!(loaded.culture, "pt-BR");
        assert_eq!(loaded.sidebar_width, 250);
        assert_eq!(loaded.custom_cpu_name, "Ryzen 7");

        // Partial JSON fills remaining defaults and clamps sidebar width
        fs::write(
            &settings_path,
            r#"{"SidebarWidth": 999, "ShowClock": false}"#,
        )
        .unwrap();
        let (clamped, should_save) = AppConfig::load_from_paths(&settings_path, None);
        assert!(!should_save);
        assert_eq!(clamped.sidebar_width, 360);
        assert!(!clamped.show_clock);
        assert_eq!(clamped.polling_interval, 1000);
        assert!(!clamped.pawnio_prompt_dismissed);

        let mut dismissed_cfg = cfg;
        dismissed_cfg.pawnio_prompt_dismissed = true;
        dismissed_cfg.save_to(&settings_path).unwrap();
        let raw_dismissed = fs::read_to_string(&settings_path).unwrap();
        assert!(raw_dismissed.contains("\"PawnioPromptDismissed\": true"));
        let (reloaded, _) = AppConfig::load_from_paths(&settings_path, None);
        assert!(reloaded.pawnio_prompt_dismissed);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn appbar_migration_preserves_monitor_width_and_visibility() {
        let dir = unique_temp_dir("appbar");
        let path = dir.join("Settings.json");
        fs::write(&path, r#"{"UseAppBar":false,"AlwaysTop":true,"SidebarWidth":180,"ScreenIndex":1,"InitiallyHidden":true}"#).unwrap();
        let (cfg, changed) = AppConfig::load_from_paths(&path, None);
        assert_eq!(cfg.use_app_bar, cfg!(windows));
        assert_eq!(changed, cfg!(windows));
        assert!(cfg.initially_hidden && cfg.always_top);
        assert_eq!((cfg.screen_index, cfg.sidebar_width), (1, 180));
        cfg.save_to(&path).unwrap();
        let (saved, changed) = AppConfig::load_from_paths(&path, None);
        assert!(!changed);
        assert_eq!(saved.use_app_bar, cfg!(windows));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn load_from_paths_migrates_legacy_toml_and_clamps_width() {
        let dir = unique_temp_dir("legacy");
        let settings_path = dir.join("Settings.json");
        let legacy_path = dir.join("config.toml");

        fs::write(
            &legacy_path,
            r#"
refresh_interval_ms = 500
dock_right = false
use_appbar = false
bar_width = 100
monitor_index = 2
show_all_disks = true
show_gpu = false
show_sparklines = false
"#,
        )
        .unwrap();

        let (cfg, should_save) = AppConfig::load_from_paths(&settings_path, Some(&legacy_path));
        assert!(should_save);
        assert_eq!(cfg.polling_interval, 500);
        assert!(!cfg.is_dock_right());
        assert_eq!(cfg.use_app_bar, cfg!(windows));
        assert_eq!(cfg.sidebar_width, 180);
        assert_eq!(cfg.screen_index, 2);
        assert!(cfg.show_all_disks);
        assert!(!cfg.enable_gpu);
        assert!(!cfg.show_sparklines);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn load_from_paths_falls_back_to_defaults_when_files_are_corrupt() {
        let dir = unique_temp_dir("corrupt");
        let settings_path = dir.join("Settings.json");
        let legacy_path = dir.join("config.toml");

        fs::write(&settings_path, "{ not valid json").unwrap();
        fs::write(&legacy_path, "not = [valid toml").unwrap();

        let (cfg, should_save) = AppConfig::load_from_paths(&settings_path, Some(&legacy_path));
        assert!(should_save);
        assert_eq!(cfg.sidebar_width, 300);
        assert_eq!(cfg.culture, "en-US");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn normalize_module_order_deduplicates_filters_unknowns_and_appends_missing() {
        let input = vec![
            " GPU ".to_string(),
            "unknown".to_string(),
            "gpu".to_string(),
            "CPU".to_string(),
        ];
        assert_eq!(
            normalize_module_order(&input),
            vec!["gpu", "cpu", "ram", "disks", "network"]
        );
    }

    #[test]
    fn move_module_up_and_down_respect_boundaries_and_unknown_ids() {
        let mut order = default_module_order();
        assert!(!move_module_up(&mut order, "cpu"));
        assert!(!move_module_down(&mut order, "network"));
        assert!(!move_module_up(&mut order, "invalid"));
        assert!(!move_module_down(&mut order, "invalid"));

        assert!(move_module_up(&mut order, "gpu"));
        assert_eq!(order, vec!["cpu", "gpu", "ram", "disks", "network"]);

        assert!(move_module_down(&mut order, "cpu"));
        assert_eq!(order, vec!["gpu", "cpu", "ram", "disks", "network"]);
    }

    #[test]
    fn alert_temps_and_screen_id_round_trip_and_clamp_on_load() {
        let dir = unique_temp_dir("alerts");
        let settings_path = dir.join("Settings.json");

        let cfg = AppConfig {
            screen_id: r"\\?\DISPLAY#DEL1234".to_string(),
            cpu_alert_temp: 75,
            gpu_alert_temp: 92,
            ..Default::default()
        };
        assert_eq!(AppConfig::default().cpu_alert_temp, 80);
        assert_eq!(AppConfig::default().gpu_alert_temp, 80);

        cfg.save_to(&settings_path).unwrap();
        let raw = fs::read_to_string(&settings_path).unwrap();
        assert!(raw.contains("\"CpuAlertTemp\": 75"));
        assert!(raw.contains("\"GpuAlertTemp\": 92"));
        assert!(raw.contains("\"ScreenId\":"));

        let (loaded, should_save) = AppConfig::load_from_paths(&settings_path, None);
        assert!(!should_save);
        assert_eq!(loaded.cpu_alert_temp, 75);
        assert_eq!(loaded.gpu_alert_temp, 92);
        assert_eq!(loaded.screen_id, r"\\?\DISPLAY#DEL1234");

        fs::write(
            &settings_path,
            r#"{"CpuAlertTemp": 10, "GpuAlertTemp": 250, "ModuleOrder": ["network", "cpu"]}"#,
        )
        .unwrap();
        let (clamped, _) = AppConfig::load_from_paths(&settings_path, None);
        assert_eq!(clamped.cpu_alert_temp, MIN_ALERT_TEMP_C);
        assert_eq!(clamped.gpu_alert_temp, MAX_ALERT_TEMP_C);
        assert_eq!(
            clamped.module_order,
            vec!["network", "cpu", "ram", "gpu", "disks"]
        );

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn is_temp_alert_active_handles_thresholds_none_zero_and_disabled() {
        assert!(!is_temp_alert_active(false, Some(95.0), 80));
        assert!(!is_temp_alert_active(true, None, 80));
        assert!(!is_temp_alert_active(true, Some(0.0), 40));
        assert!(!is_temp_alert_active(true, Some(79.9), 80));
        assert!(is_temp_alert_active(true, Some(80.0), 80));
        assert!(is_temp_alert_active(true, Some(85.5), 80));
    }

    #[test]
    fn renderer_theme_backdrop_and_accent_round_trip_and_normalize() {
        let dir = unique_temp_dir("theme-config");
        let cfg_path = dir.join("Settings.json");

        let default_cfg = AppConfig::default();
        assert_eq!(default_cfg.renderer_mode, "Auto");
        assert_eq!(default_cfg.theme_mode, "Dark");
        assert_eq!(default_cfg.backdrop_mode, "Acrylic");
        assert!(!default_cfg.use_system_accent);

        let serialized = serde_json::to_string(&default_cfg).unwrap();
        assert!(serialized.contains("\"RendererMode\":\"Auto\""));
        assert!(serialized.contains("\"ThemeMode\":\"Dark\""));
        assert!(serialized.contains("\"BackdropMode\":\"Acrylic\""));
        assert!(serialized.contains("\"UseSystemAccent\":false"));

        fs::write(
            &cfg_path,
            r#"{
                "RendererMode": "cpu",
                "ThemeMode": "system",
                "BackdropMode": "sólido",
                "BgOpacity": 0.0,
                "UseSystemAccent": true
            }"#,
        )
        .unwrap();

        let (loaded, _should_save) = AppConfig::load_from_paths(&cfg_path, None);
        assert_eq!(loaded.renderer_mode, "Software");
        assert_eq!(loaded.theme_mode, "Auto");
        assert_eq!(loaded.backdrop_mode, "Solid");
        assert_eq!(loaded.bg_opacity, 0.0);
        assert!(loaded.use_system_accent);

        fs::write(
            &cfg_path,
            r#"{
                "RendererMode": "invalid-backend",
                "ThemeMode": "neon",
                "BackdropMode": "glass",
                "BgOpacity": 1.8,
                "UseSystemAccent": false
            }"#,
        )
        .unwrap();

        let (fallback, _should_save_fallback) = AppConfig::load_from_paths(&cfg_path, None);
        assert_eq!(fallback.renderer_mode, "Auto");
        assert_eq!(fallback.theme_mode, "Dark");
        assert_eq!(fallback.backdrop_mode, "Acrylic");
        assert_eq!(fallback.bg_opacity, 1.0);
        assert!(!fallback.use_system_accent);

        assert_eq!(normalize_bg_opacity(-0.25), 0.0);
        assert_eq!(normalize_bg_opacity(0.42), 0.42);
        assert_eq!(normalize_bg_opacity(f32::NAN), 0.95);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn portable_config_prefers_exe_dir_when_cwd_differs_on_autostart() {
        let exe_dir = unique_temp_dir("portable-exe");
        let cwd_dir = unique_temp_dir("portable-cwd");
        let exe_settings = exe_dir.join("Settings.json");
        fs::write(
            &exe_settings,
            r#"{"BackdropMode":"Acrylic","BgOpacity":0.0}"#,
        )
        .unwrap();

        // Simulates Windows Run autostart where CWD is System32 while Settings.json sits next to the exe
        let resolved = resolve_portable_file_path(Some(&exe_dir), Some(&cwd_dir), "Settings.json");
        assert_eq!(resolved, Some(exe_settings.clone()));

        // Falls back to CWD if exe_dir has no portable file
        let cwd_settings = cwd_dir.join("Settings.json");
        fs::write(&cwd_settings, r#"{"BackdropMode":"Mica"}"#).unwrap();
        let _ = fs::remove_file(&exe_settings);
        let fallback = resolve_portable_file_path(Some(&exe_dir), Some(&cwd_dir), "Settings.json");
        assert_eq!(fallback, Some(cwd_settings.clone()));

        // Returns None when neither directory contains Settings.json
        let _ = fs::remove_file(&cwd_settings);
        assert_eq!(
            resolve_portable_file_path(Some(&exe_dir), Some(&cwd_dir), "Settings.json"),
            None
        );

        let _ = fs::remove_dir_all(&exe_dir);
        let _ = fs::remove_dir_all(&cwd_dir);
    }
}
