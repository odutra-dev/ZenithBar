#[cfg(any(target_os = "windows", test))]
pub const BOOT_REAPPLY_DELAYS_MS: &[u64] = &[1000, 3000];

#[cfg(any(target_os = "windows", test))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BackdropPolicy {
    pub dwm_backdrop_type: i32,
    pub use_acrylic_composition: bool,
    pub extend_frame: bool,
}

#[cfg(any(target_os = "windows", test))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackdropApplyStep {
    ClearAccent,
    ExtendFrame(bool),
    SetSystemBackdrop(i32),
    EnableAcrylic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BackdropApplyReport {
    pub extend_frame_ok: bool,
    pub system_backdrop_ok: bool,
    pub accent_policy_ok: bool,
}

impl BackdropApplyReport {
    #[cfg(any(not(target_os = "windows"), test))]
    pub const fn all_succeeded() -> Self {
        Self {
            extend_frame_ok: true,
            system_backdrop_ok: true,
            accent_policy_ok: true,
        }
    }

    pub fn failure_summary(&self) -> Option<String> {
        let mut failed = Vec::new();
        if !self.extend_frame_ok {
            failed.push("DwmExtendFrameIntoClientArea");
        }
        if !self.system_backdrop_ok {
            failed.push("DWMWA_SYSTEMBACKDROP_TYPE");
        }
        if !self.accent_policy_ok {
            failed.push("SetWindowCompositionAttribute");
        }
        if failed.is_empty() {
            None
        } else {
            Some(failed.join(", "))
        }
    }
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

/// Returns the ordered DWM/WCA calls for the requested backdrop mode.
/// For Mica and Solid, WCA accent is cleared *before* setting `DWMWA_SYSTEMBACKDROP_TYPE`
/// so `ACCENT_DISABLED` never clobbers Windows 11 Mica composition.
#[cfg(any(target_os = "windows", test))]
pub fn resolve_backdrop_steps(backdrop: &str) -> [BackdropApplyStep; 3] {
    let policy = resolve_backdrop_policy(backdrop);
    if policy.use_acrylic_composition {
        [
            BackdropApplyStep::ExtendFrame(policy.extend_frame),
            BackdropApplyStep::SetSystemBackdrop(policy.dwm_backdrop_type),
            BackdropApplyStep::EnableAcrylic,
        ]
    } else {
        [
            BackdropApplyStep::ClearAccent,
            BackdropApplyStep::ExtendFrame(policy.extend_frame),
            BackdropApplyStep::SetSystemBackdrop(policy.dwm_backdrop_type),
        ]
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
    use super::{
        acrylic_gradient_color, resolve_backdrop_steps, BackdropApplyReport, BackdropApplyStep,
    };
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

    unsafe fn set_accent_policy(hwnd: HWND, state: u32, flags: u32, gradient_color: u32) -> bool {
        let Ok(user32) = (unsafe { GetModuleHandleW(w!("user32.dll")) }) else {
            return false;
        };
        let Some(proc_addr) =
            (unsafe { GetProcAddress(user32, s!("SetWindowCompositionAttribute")) })
        else {
            return false;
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
        unsafe { set_wca(hwnd, &mut data) != 0 }
    }

    pub fn apply_fluent_effects(
        hwnd_raw: isize,
        backdrop: &str,
        dark_mode: bool,
        round_corners: bool,
    ) -> BackdropApplyReport {
        if hwnd_raw == 0 {
            return BackdropApplyReport {
                extend_frame_ok: false,
                system_backdrop_ok: false,
                accent_policy_ok: false,
            };
        }
        let hwnd = HWND(hwnd_raw as *mut _);
        let steps = resolve_backdrop_steps(backdrop);
        let mut report = BackdropApplyReport {
            extend_frame_ok: true,
            system_backdrop_ok: true,
            accent_policy_ok: true,
        };

        unsafe {
            let dark_val: i32 = if dark_mode { 1 } else { 0 };
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE,
                &dark_val as *const _ as *const c_void,
                std::mem::size_of::<i32>() as u32,
            );

            for step in steps {
                match step {
                    BackdropApplyStep::ClearAccent => {
                        report.accent_policy_ok = set_accent_policy(hwnd, ACCENT_DISABLED, 0, 0);
                    }
                    BackdropApplyStep::ExtendFrame(extend) => {
                        let margins = if extend {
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
                        report.extend_frame_ok =
                            DwmExtendFrameIntoClientArea(hwnd, &margins).is_ok();
                    }
                    BackdropApplyStep::SetSystemBackdrop(dwm_backdrop_type) => {
                        report.system_backdrop_ok = DwmSetWindowAttribute(
                            hwnd,
                            DWMWA_SYSTEMBACKDROP_TYPE,
                            &dwm_backdrop_type as *const _ as *const c_void,
                            std::mem::size_of::<i32>() as u32,
                        )
                        .is_ok();
                    }
                    BackdropApplyStep::EnableAcrylic => {
                        report.accent_policy_ok = set_accent_policy(
                            hwnd,
                            ACCENT_ENABLE_ACRYLICBLURBEHIND,
                            ACCENT_FLAG_ACRYLIC,
                            acrylic_gradient_color(dark_mode),
                        );
                    }
                }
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

        report
    }
}

#[cfg(not(target_os = "windows"))]
pub mod win32 {
    use super::BackdropApplyReport;

    #[allow(dead_code)]
    pub fn apply_fluent_effects(
        _hwnd_raw: isize,
        _backdrop: &str,
        _dark_mode: bool,
        _round_corners: bool,
    ) -> BackdropApplyReport {
        BackdropApplyReport::all_succeeded()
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

    #[test]
    fn resolve_backdrop_steps_orders_mica_and_acrylic_without_clobbering() {
        // Mica must clear WCA accent BEFORE enabling DWM system backdrop
        assert_eq!(
            resolve_backdrop_steps("Mica"),
            [
                BackdropApplyStep::ClearAccent,
                BackdropApplyStep::ExtendFrame(true),
                BackdropApplyStep::SetSystemBackdrop(2),
            ]
        );

        // Acrylic must extend frame and set DWMSBT_NONE BEFORE enabling WCA acrylic blur
        assert_eq!(
            resolve_backdrop_steps("Acrylic"),
            [
                BackdropApplyStep::ExtendFrame(true),
                BackdropApplyStep::SetSystemBackdrop(1),
                BackdropApplyStep::EnableAcrylic,
            ]
        );

        assert_eq!(
            resolve_backdrop_steps("Solid"),
            [
                BackdropApplyStep::ClearAccent,
                BackdropApplyStep::ExtendFrame(false),
                BackdropApplyStep::SetSystemBackdrop(1),
            ]
        );
    }

    #[test]
    fn backdrop_apply_report_and_boot_reapply_schedule() {
        assert_eq!(BackdropApplyReport::all_succeeded().failure_summary(), None);

        let partial = BackdropApplyReport {
            extend_frame_ok: true,
            system_backdrop_ok: false,
            accent_policy_ok: false,
        };
        assert_eq!(
            partial.failure_summary().as_deref(),
            Some("DWMWA_SYSTEMBACKDROP_TYPE, SetWindowCompositionAttribute")
        );

        assert!(BOOT_REAPPLY_DELAYS_MS.len() >= 2);
        assert!(BOOT_REAPPLY_DELAYS_MS.windows(2).all(|w| w[0] < w[1]));
    }
}
