use slint::Color;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    Auto,
    Dark,
    Light,
}

impl ThemeMode {
    pub fn from_str_lossy(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "auto" | "system" => Self::Auto,
            "light" | "claro" => Self::Light,
            _ => Self::Dark,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackdropMode {
    Mica,
    Acrylic,
    Solid,
}

impl BackdropMode {
    pub fn from_str_lossy(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "mica" => Self::Mica,
            "solid" | "solido" | "sólido" => Self::Solid,
            _ => Self::Acrylic,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RendererMode {
    Auto,
    Gpu,
    Software,
}

impl RendererMode {
    pub fn from_str_lossy(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "gpu" | "femtovg" | "hardware" => Self::Gpu,
            "software" | "cpu" | "sw" => Self::Software,
            _ => Self::Auto,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ThemePalette {
    pub is_dark: bool,
    pub window_bg: Color,
    pub settings_bg: Color,
    pub header_bg: Color,
    pub card_bg: Color,
    pub card_border: Color,
    pub subtle_bg: Color,
    pub track_bg: Color,
    pub input_bg: Color,
    pub text_primary: Color,
    pub text_secondary: Color,
    pub text_muted: Color,
    pub accent: Color,
    pub accent_soft: Color,
    pub accent_border: Color,
    pub alert_bg: Color,
    pub alert_border: Color,
    pub alert_text: Color,
}

pub fn resolve_slint_renderer_name(
    mode: RendererMode,
    env_override: Option<&str>,
) -> Option<&'static str> {
    if env_override.is_some_and(|v| !v.trim().is_empty()) {
        return None;
    }
    match mode {
        RendererMode::Auto => None,
        RendererMode::Gpu => Some("femtovg"),
        RendererMode::Software => Some("software"),
    }
}

#[cfg(any(target_os = "windows", test))]
pub fn decode_win32_abgr(abgr: u32) -> (u8, u8, u8) {
    (
        (abgr & 0xFF) as u8,
        ((abgr >> 8) & 0xFF) as u8,
        ((abgr >> 16) & 0xFF) as u8,
    )
}

#[cfg(any(not(target_os = "windows"), test))]
pub fn parse_linux_gnome_accent(name: &str) -> Option<(u8, u8, u8)> {
    let clean = name
        .trim()
        .trim_matches('\'')
        .trim_matches('"')
        .to_ascii_lowercase();
    match clean.as_str() {
        "blue" => Some((53, 132, 228)),
        "teal" => Some((33, 144, 164)),
        "green" => Some((58, 148, 74)),
        "yellow" => Some((200, 136, 0)),
        "orange" => Some((237, 91, 0)),
        "red" => Some((230, 45, 66)),
        "pink" => Some((213, 97, 153)),
        "purple" => Some((145, 65, 172)),
        "slate" => Some((111, 131, 150)),
        _ => None,
    }
}

#[cfg(any(not(target_os = "windows"), test))]
pub fn parse_kde_accent_rgb(content: &str) -> Option<(u8, u8, u8)> {
    for line in content.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("AccentColor=") {
            let parts: Vec<&str> = rest.split(',').map(str::trim).collect();
            if parts.len() >= 3
                && let (Ok(r), Ok(g), Ok(b)) = (
                    parts[0].parse::<u8>(),
                    parts[1].parse::<u8>(),
                    parts[2].parse::<u8>(),
                )
            {
                return Some((r, g, b));
            }
        }
    }
    None
}

#[cfg(any(not(target_os = "windows"), test))]
pub fn parse_kde_is_dark(content: &str) -> Option<bool> {
    for line in content.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("ColorScheme=") {
            let lower = rest.to_ascii_lowercase();
            if lower.contains("dark") {
                return Some(true);
            }
            if lower.contains("light") || lower.contains("breeze") {
                return Some(false);
            }
        }
    }
    None
}

#[cfg(target_os = "windows")]
fn read_hkcu_dword(subkey: &str, value_name: &str) -> Option<u32> {
    use windows::Win32::Foundation::ERROR_SUCCESS;
    use windows::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, KEY_READ, REG_DWORD, REG_VALUE_TYPE, RegCloseKey, RegOpenKeyExW,
        RegQueryValueExW,
    };
    use windows::core::HSTRING;

    unsafe {
        let mut hkey = HKEY::default();
        let subkey_h = HSTRING::from(subkey);
        if RegOpenKeyExW(HKEY_CURRENT_USER, &subkey_h, Some(0), KEY_READ, &mut hkey).is_err() {
            return None;
        }
        let val_h = HSTRING::from(value_name);
        let mut data: u32 = 0;
        let mut size: u32 = std::mem::size_of::<u32>() as u32;
        let mut ty = REG_VALUE_TYPE::default();
        let res = RegQueryValueExW(
            hkey,
            &val_h,
            None,
            Some(&mut ty),
            Some((&mut data as *mut u32).cast::<u8>()),
            Some(&mut size),
        );
        let _ = RegCloseKey(hkey);
        if res == ERROR_SUCCESS && ty == REG_DWORD && size == 4 {
            Some(data)
        } else {
            None
        }
    }
}

#[cfg(target_os = "windows")]
pub fn detect_system_is_dark() -> bool {
    // AppsUseLightTheme == 0 => Dark mode, 1 => Light mode
    match read_hkcu_dword(
        r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
        "AppsUseLightTheme",
    ) {
        Some(0) => true,
        Some(_) => false,
        None => true,
    }
}

#[cfg(target_os = "windows")]
pub fn detect_system_accent_rgb() -> Option<(u8, u8, u8)> {
    let abgr = read_hkcu_dword(r"Software\Microsoft\Windows\DWM", "AccentColor")?;
    Some(decode_win32_abgr(abgr))
}

#[cfg(not(target_os = "windows"))]
fn read_kdeglobals() -> Option<String> {
    let home = std::env::var_os("HOME")?;
    let path = std::path::PathBuf::from(home).join(".config/kdeglobals");
    std::fs::read_to_string(path).ok()
}

#[cfg(not(target_os = "windows"))]
fn run_gsettings_get(key: &str) -> Option<String> {
    let out = std::process::Command::new("gsettings")
        .args(["get", "org.gnome.desktop.interface", key])
        .output()
        .ok()?;
    if out.status.success() {
        Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        None
    }
}

#[cfg(not(target_os = "windows"))]
pub fn detect_system_is_dark() -> bool {
    if let Ok(gtk) = std::env::var("GTK_THEME") {
        let lower = gtk.to_ascii_lowercase();
        if lower.contains("dark") {
            return true;
        }
        if lower.contains("light") {
            return false;
        }
    }
    if let Some(scheme) = run_gsettings_get("color-scheme") {
        let lower = scheme.to_ascii_lowercase();
        if lower.contains("prefer-dark") {
            return true;
        }
        if lower.contains("prefer-light") || lower.contains("default") {
            return false;
        }
    }
    if let Some(kde) = read_kdeglobals()
        && let Some(is_dark) = parse_kde_is_dark(&kde)
    {
        return is_dark;
    }
    true
}

#[cfg(not(target_os = "windows"))]
pub fn detect_system_accent_rgb() -> Option<(u8, u8, u8)> {
    if let Some(accent) = run_gsettings_get("accent-color")
        && let Some(rgb) = parse_linux_gnome_accent(&accent)
    {
        return Some(rgb);
    }
    if let Some(kde) = read_kdeglobals()
        && let Some(rgb) = parse_kde_accent_rgb(&kde)
    {
        return Some(rgb);
    }
    None
}

fn adjust_accent_for_contrast(rgb: (u8, u8, u8), is_dark: bool) -> (u8, u8, u8) {
    let (r, g, b) = rgb;
    let luma = (0.2126 * r as f32 + 0.7152 * g as f32 + 0.0722 * b as f32) / 255.0;
    if is_dark && luma < 0.35 {
        // Lighten very dark accents so text/icons stay legible on dark cards
        let mix = |c: u8| ((c as f32 * 0.55) + 255.0 * 0.45).round().clamp(0.0, 255.0) as u8;
        (mix(r), mix(g), mix(b))
    } else if !is_dark && luma > 0.72 {
        // Darken very bright accents so text/icons stay legible on light cards
        let mix = |c: u8| (c as f32 * 0.62).round().clamp(0.0, 255.0) as u8;
        (mix(r), mix(g), mix(b))
    } else {
        rgb
    }
}

pub fn build_palette_with(
    is_dark: bool,
    backdrop: BackdropMode,
    bg_opacity: f32,
    accent_rgb: Option<(u8, u8, u8)>,
) -> ThemePalette {
    let clamped_opacity = if bg_opacity.is_finite() {
        bg_opacity.clamp(0.0, 1.0)
    } else {
        0.95
    };
    let effective_opacity = match backdrop {
        BackdropMode::Solid => 1.0,
        BackdropMode::Mica | BackdropMode::Acrylic => clamped_opacity,
    };
    let win_alpha = (effective_opacity * 255.0).round().clamp(0.0, 255.0) as u8;
    let dark_header_alpha = (effective_opacity * 224.0).round().clamp(0.0, 224.0) as u8;
    let dark_card_alpha = (effective_opacity * 232.0).round().clamp(0.0, 232.0) as u8;
    let light_header_alpha = (effective_opacity * 230.0).round().clamp(0.0, 230.0) as u8;
    let light_card_alpha = (effective_opacity * 225.0).round().clamp(0.0, 225.0) as u8;

    let base_accent = accent_rgb.unwrap_or(if is_dark {
        (56, 189, 248) // #38bdf8
    } else {
        (2, 132, 199) // #0284c7
    });
    let (ar, ag, ab) = adjust_accent_for_contrast(base_accent, is_dark);

    let accent = Color::from_rgb_u8(ar, ag, ab);
    let accent_soft = Color::from_argb_u8(if is_dark { 40 } else { 34 }, ar, ag, ab);
    let accent_border = Color::from_argb_u8(if is_dark { 115 } else { 140 }, ar, ag, ab);

    if is_dark {
        ThemePalette {
            is_dark: true,
            window_bg: Color::from_argb_u8(win_alpha, 15, 16, 21),
            settings_bg: Color::from_argb_u8(245, 17, 18, 24),
            header_bg: Color::from_argb_u8(dark_header_alpha, 24, 25, 34),
            card_bg: Color::from_argb_u8(dark_card_alpha, 26, 28, 36),
            card_border: Color::from_argb_u8(22, 255, 255, 255),
            subtle_bg: Color::from_argb_u8(16, 255, 255, 255),
            track_bg: Color::from_argb_u8(24, 255, 255, 255),
            input_bg: Color::from_rgb_u8(15, 23, 42),
            text_primary: Color::from_rgb_u8(241, 245, 249),
            text_secondary: Color::from_rgb_u8(203, 213, 225),
            text_muted: Color::from_rgb_u8(148, 163, 184),
            accent,
            accent_soft,
            accent_border,
            alert_bg: Color::from_argb_u8(238, 42, 16, 21),
            alert_border: Color::from_argb_u8(140, 239, 68, 68),
            alert_text: Color::from_rgb_u8(252, 165, 165),
        }
    } else {
        ThemePalette {
            is_dark: false,
            window_bg: Color::from_argb_u8(win_alpha, 243, 244, 248),
            settings_bg: Color::from_argb_u8(248, 245, 246, 250),
            header_bg: Color::from_argb_u8(light_header_alpha, 255, 255, 255),
            card_bg: Color::from_argb_u8(light_card_alpha, 255, 255, 255),
            card_border: Color::from_argb_u8(26, 15, 23, 42),
            subtle_bg: Color::from_argb_u8(14, 15, 23, 42),
            track_bg: Color::from_argb_u8(24, 15, 23, 42),
            input_bg: Color::from_rgb_u8(255, 255, 255),
            text_primary: Color::from_rgb_u8(15, 23, 42),
            text_secondary: Color::from_rgb_u8(51, 65, 85),
            text_muted: Color::from_rgb_u8(100, 116, 139),
            accent,
            accent_soft,
            accent_border,
            alert_bg: Color::from_argb_u8(240, 254, 226, 226),
            alert_border: Color::from_argb_u8(160, 220, 38, 38),
            alert_text: Color::from_rgb_u8(185, 28, 28),
        }
    }
}

pub fn build_palette(
    mode: ThemeMode,
    backdrop: BackdropMode,
    bg_opacity: f32,
    use_system_accent: bool,
) -> ThemePalette {
    let is_dark = match mode {
        ThemeMode::Auto => detect_system_is_dark(),
        ThemeMode::Dark => true,
        ThemeMode::Light => false,
    };
    let accent = if use_system_accent {
        detect_system_accent_rgb()
    } else {
        None
    };
    build_palette_with(is_dark, backdrop, bg_opacity, accent)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mode_parsers_handle_variants_and_fallbacks() {
        assert_eq!(ThemeMode::from_str_lossy("auto"), ThemeMode::Auto);
        assert_eq!(ThemeMode::from_str_lossy("Light"), ThemeMode::Light);
        assert_eq!(ThemeMode::from_str_lossy("claro"), ThemeMode::Light);
        assert_eq!(ThemeMode::from_str_lossy("unknown"), ThemeMode::Dark);

        assert_eq!(BackdropMode::from_str_lossy("Mica"), BackdropMode::Mica);
        assert_eq!(BackdropMode::from_str_lossy("sólido"), BackdropMode::Solid);
        assert_eq!(
            BackdropMode::from_str_lossy("anything"),
            BackdropMode::Acrylic
        );

        assert_eq!(RendererMode::from_str_lossy("GPU"), RendererMode::Gpu);
        assert_eq!(RendererMode::from_str_lossy("cpu"), RendererMode::Software);
        assert_eq!(RendererMode::from_str_lossy("auto"), RendererMode::Auto);
    }

    #[test]
    fn resolve_slint_renderer_name_respects_env_override_and_mode() {
        assert_eq!(resolve_slint_renderer_name(RendererMode::Auto, None), None);
        assert_eq!(
            resolve_slint_renderer_name(RendererMode::Gpu, None),
            Some("femtovg")
        );
        assert_eq!(
            resolve_slint_renderer_name(RendererMode::Software, None),
            Some("software")
        );
        assert_eq!(
            resolve_slint_renderer_name(RendererMode::Software, Some("winit-femtovg")),
            None
        );
        assert_eq!(
            resolve_slint_renderer_name(RendererMode::Gpu, Some("   ")),
            Some("femtovg")
        );
    }

    #[test]
    fn decoders_extract_win32_abgr_and_linux_theme_accent() {
        assert_eq!(decode_win32_abgr(0xFF_E0_7A_1F), (0x1F, 0x7A, 0xE0));
        assert_eq!(parse_linux_gnome_accent("'orange'"), Some((237, 91, 0)));
        assert_eq!(parse_linux_gnome_accent("unknown"), None);

        let kde = "[General]\nColorScheme=BreezeDark\nAccentColor=25,130,220\n";
        assert_eq!(parse_kde_is_dark(kde), Some(true));
        assert_eq!(parse_kde_accent_rgb(kde), Some((25, 130, 220)));

        let kde_light = "[General]\nColorScheme=BreezeLight\n";
        assert_eq!(parse_kde_is_dark(kde_light), Some(false));
    }

    #[test]
    fn build_palette_with_handles_solid_opacity_themes_and_contrast() {
        let solid_dark = build_palette_with(true, BackdropMode::Solid, 0.0, None);
        assert!(solid_dark.is_dark);
        assert_eq!((solid_dark.window_bg.as_argb_encoded() >> 24) as u8, 255);
        assert_eq!((solid_dark.card_bg.as_argb_encoded() >> 24) as u8, 232);

        let clear_acrylic = build_palette_with(true, BackdropMode::Acrylic, 0.0, None);
        assert_eq!((clear_acrylic.window_bg.as_argb_encoded() >> 24) as u8, 0);
        assert_eq!((clear_acrylic.header_bg.as_argb_encoded() >> 24) as u8, 0);
        assert_eq!((clear_acrylic.card_bg.as_argb_encoded() >> 24) as u8, 0);

        let half_acrylic = build_palette_with(true, BackdropMode::Acrylic, 0.5, None);
        let half_win = (half_acrylic.window_bg.as_argb_encoded() >> 24) as u8;
        let half_card = (half_acrylic.card_bg.as_argb_encoded() >> 24) as u8;
        assert!((126..=129).contains(&half_win));
        assert!((114..=118).contains(&half_card));

        let mica_light = build_palette_with(false, BackdropMode::Mica, 0.80, Some((255, 255, 255)));
        assert!(!mica_light.is_dark);
        assert!(((mica_light.window_bg.as_argb_encoded() >> 24) as u8) < 255);
        // White accent gets darkened for readability on light background
        let rgb = mica_light.accent.as_argb_encoded();
        assert!(((rgb >> 16) & 0xFF) < 200);
    }
}
