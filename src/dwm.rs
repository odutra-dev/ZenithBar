#[cfg(target_os = "windows")]
pub mod win32 {
    use std::ffi::c_void;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_USE_IMMERSIVE_DARK_MODE,
        DWMWA_WINDOW_CORNER_PREFERENCE,
    };

    pub fn apply_fluent_effects(
        hwnd_raw: isize,
        backdrop: &str,
        dark_mode: bool,
        round_corners: bool,
    ) {
        if hwnd_raw == 0 {
            return;
        }
        let hwnd = HWND(hwnd_raw as *mut _);

        unsafe {
            let dark_val: i32 = if dark_mode { 1 } else { 0 };
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE,
                &dark_val as *const _ as *const c_void,
                std::mem::size_of::<i32>() as u32,
            );

            // DWMSBT_NONE = 1, DWMSBT_MAINWINDOW (Mica) = 2, DWMSBT_TRANSIENTWINDOW (Acrylic) = 3
            let backdrop_val: i32 = match backdrop.trim().to_ascii_lowercase().as_str() {
                "acrylic" => 3,
                "solid" | "solido" | "sólido" => 1,
                _ => 2,
            };
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_SYSTEMBACKDROP_TYPE,
                &backdrop_val as *const _ as *const c_void,
                std::mem::size_of::<i32>() as u32,
            );

            // DWMWCP_DONOTROUND = 1, DWMWCP_ROUND = 2
            let corner_val: i32 = if round_corners { 2 } else { 1 };
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                &corner_val as *const _ as *const c_void,
                std::mem::size_of::<i32>() as u32,
            );
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub mod win32 {
    #[allow(dead_code)]
    pub fn apply_fluent_effects(
        _hwnd_raw: isize,
        _backdrop: &str,
        _dark_mode: bool,
        _round_corners: bool,
    ) {
    }
}
