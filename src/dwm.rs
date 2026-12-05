#[cfg(any(target_os = "windows", test))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BackdropPolicy {
    pub dwm_backdrop_type: i32,
    pub use_acrylic_composition: bool,
    pub extend_frame: bool,
}

#[cfg(any(target_os = "windows", test))]
pub fn resolve_backdrop_policy(backdrop: &str) -> BackdropPolicy {
    match backdrop.trim().to_ascii_lowercase().as_str() {
        "mica" => BackdropPolicy {
            // DWMSBT_MAINWINDOW = 2
            dwm_backdrop_type: 2,
            use_acrylic_composition: false,
            extend_frame: true,
        },
        "solid" | "solido" | "sólido" => BackdropPolicy {
            // DWMSBT_NONE = 1
            dwm_backdrop_type: 1,
            use_acrylic_composition: false,
            extend_frame: false,
        },
        _ => BackdropPolicy {
            // Acrylic uses SetWindowCompositionAttribute (ACCENT_ENABLE_ACRYLICBLURBEHIND)
            // instead of DWMSBT_TRANSIENTWINDOW so frosted translucency stays fixed even
            // when the sidebar is unfocused.
            dwm_backdrop_type: 1,
            use_acrylic_composition: true,
            extend_frame: true,
        },
    }
}

/// Returns the ABGR tint passed to `ACCENT_ENABLE_ACRYLICBLURBEHIND`.
/// Uses minimal non-zero alpha (`0x01`) so DWM keeps the frosted blur active regardless
/// of window focus while Slint's `window_bg` alpha controls the exact 0–100% tint opacity
/// without double-blending.
#[cfg(any(target_os = "windows", test))]
pub fn acrylic_gradient_color(dark_mode: bool) -> u32 {
    let (r, g, b): (u32, u32, u32) = if dark_mode {
        (15, 16, 21)
    } else {
        (243, 244, 248)
    };
    (0x01u32 << 24) | (b << 16) | (g << 8) | r
}

#[cfg(target_os = "windows")]
pub mod win32 {
    use super::{acrylic_gradient_color, resolve_backdrop_policy};
    use std::ffi::c_void;
    use windows::core::{s, w};
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Dwm::{
        DwmExtendFrameIntoClientArea, DwmSetWindowAttribute, DWMWA_SYSTEMBACKDROP_TYPE,
        DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE,
    };
    use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
    use windows::Win32::UI::Controls::MARGINS;

    const WCA_ACCENT_POLICY: u32 = 19;
    const ACCENT_DISABLED: u32 = 0;
    const ACCENT_ENABLE_ACRYLICBLURBEHIND: u32 = 4;
    const ACCENT_FLAG_ACRYLIC: u32 = 2;

    #[repr(C)]
    struct AccentPolicy {
        accent_state: u32,
        accent_flags: u32,
        gradient_color: u32,
        animation_id: u32,
    }

    #[repr(C)]
    struct WindowCompositionAttribData {
        attrib: u32,
        pv_data: *mut c_void,
        cb_data: usize,
    }

    type SetWindowCompositionAttributeFn =
        unsafe extern "system" fn(HWND, *mut WindowCompositionAttribData) -> i32;

    unsafe fn set_accent_policy(hwnd: HWND, state: u32, flags: u32, gradient_color: u32) {
        let Ok(user32) = (unsafe { GetModuleHandleW(w!("user32.dll")) }) else {
            return;
        };
        let Some(proc_addr) = (unsafe { GetProcAddress(user32, s!("SetWindowCompositionAttribute")) })
        else {
            return;
        };
        let set_wca: SetWindowCompositionAttributeFn = unsafe { std::mem::transmute(proc_addr) };
        let mut policy = AccentPolicy {
            accent_state: state,
            accent_flags: flags,
            gradient_color,
            animation_id: 0,
        };
        let mut data = WindowCompositionAttribData {
            attrib: WCA_ACCENT_POLICY,
            pv_data: (&mut policy as *mut AccentPolicy).cast::<c_void>(),
            cb_data: std::mem::size_of::<AccentPolicy>(),
        };
        let _ = unsafe { set_wca(hwnd, &mut data) };
    }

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
        let policy = resolve_backdrop_policy(backdrop);

        unsafe {
            let dark_val: i32 = if dark_mode { 1 } else { 0 };
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE,
                &dark_val as *const _ as *const c_void,
                std::mem::size_of::<i32>() as u32,
            );

            let margins = if policy.extend_frame {
                MARGINS {
                    cxLeftWidth: -1,
                    cxRightWidth: -1,
                    cyTopHeight: -1,
                    cyBottomHeight: -1,
                }
            } else {
                MARGINS {
                    cxLeftWidth: 0,
                    cxRightWidth: 0,
                    cyTopHeight: 0,
                    cyBottomHeight: 0,
                }
            };
            let _ = DwmExtendFrameIntoClientArea(hwnd, &margins);

            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_SYSTEMBACKDROP_TYPE,
                &policy.dwm_backdrop_type as *const _ as *const c_void,
                std::mem::size_of::<i32>() as u32,
            );

            if policy.use_acrylic_composition {
                set_accent_policy(
                    hwnd,
                    ACCENT_ENABLE_ACRYLICBLURBEHIND,
                    ACCENT_FLAG_ACRYLIC,
                    acrylic_gradient_color(dark_mode),
                );
            } else {
                set_accent_policy(hwnd, ACCENT_DISABLED, 0, 0);
            }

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_backdrop_policy_uses_focus_invariant_acrylic_by_default() {
        let acrylic = resolve_backdrop_policy("Acrylic");
        assert_eq!(acrylic.dwm_backdrop_type, 1);
        assert!(acrylic.use_acrylic_composition);
        assert!(acrylic.extend_frame);

        let fallback = resolve_backdrop_policy("unknown");
        assert_eq!(fallback, acrylic);

        let mica = resolve_backdrop_policy("Mica");
        assert_eq!(mica.dwm_backdrop_type, 2);
        assert!(!mica.use_acrylic_composition);
        assert!(mica.extend_frame);

        let solid = resolve_backdrop_policy("sólido");
        assert_eq!(solid.dwm_backdrop_type, 1);
        assert!(!solid.use_acrylic_composition);
        assert!(!solid.extend_frame);
    }

    #[test]
    fn acrylic_gradient_color_encodes_abgr_with_non_zero_alpha() {
        let dark = acrylic_gradient_color(true);
        assert_eq!((dark >> 24) & 0xFF, 0x01);
        assert_eq!(dark & 0xFF, 15);
        assert_eq!((dark >> 8) & 0xFF, 16);
        assert_eq!((dark >> 16) & 0xFF, 21);

        let light = acrylic_gradient_color(false);
        assert_eq!((light >> 24) & 0xFF, 0x01);
        assert_eq!(light & 0xFF, 243);
        assert_eq!((light >> 8) & 0xFF, 244);
        assert_eq!((light >> 16) & 0xFF, 248);
    }
}
