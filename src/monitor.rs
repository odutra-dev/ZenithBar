#[derive(Debug, Clone, PartialEq)]
#[allow(dead_code)]
pub struct MonitorDevice {
    pub index: usize,
    pub id: String,
    pub model_name: String,
    pub device_name: String,
    pub name: String,
    pub is_primary: bool,
    pub scale_factor: f32,
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
    pub work_left: i32,
    pub work_top: i32,
    pub work_right: i32,
    pub work_bottom: i32,
    pub work_width: i32,
    pub work_height: i32,
}

#[cfg(any(not(target_os = "windows"), test))]
fn map_pnp_manufacturer(code: &str) -> Option<&'static str> {
    match code {
        "GSM" | "LGD" => Some("LG"),
        "DEL" => Some("Dell"),
        "SAM" => Some("Samsung"),
        "AOC" => Some("AOC"),
        "ACI" | "AUS" => Some("ASUS"),
        "BNQ" => Some("BenQ"),
        "ACR" => Some("Acer"),
        "MSI" => Some("MSI"),
        "GBT" => Some("Gigabyte"),
        "HWP" | "HPN" => Some("HP"),
        "LEN" => Some("Lenovo"),
        "PHL" => Some("Philips"),
        "VSC" => Some("ViewSonic"),
        "APP" => Some("Apple"),
        "ENC" => Some("EIZO"),
        "SNY" => Some("Sony"),
        "IVM" => Some("iiyama"),
        "NEC" => Some("NEC"),
        _ => None,
    }
}

#[cfg(any(not(target_os = "windows"), test))]
fn decode_pnp_id(b8: u8, b9: u8) -> Option<String> {
    let c1 = (b8 >> 2) & 0x1F;
    let c2 = ((b8 & 0x03) << 3) | ((b9 >> 5) & 0x07);
    let c3 = b9 & 0x1F;
    if (1..=26).contains(&c1) && (1..=26).contains(&c2) && (1..=26).contains(&c3) {
        let mut s = String::with_capacity(3);
        s.push((b'A' + c1 - 1) as char);
        s.push((b'A' + c2 - 1) as char);
        s.push((b'A' + c3 - 1) as char);
        Some(s)
    } else {
        None
    }
}

#[cfg(any(not(target_os = "windows"), test))]
fn extract_edid_descriptor_text(block: &[u8]) -> Option<String> {
    let mut out = String::new();
    for &b in &block[5..18] {
        if b == 0x0A || b == 0x00 {
            break;
        }
        if (0x20..=0x7E).contains(&b) {
            out.push(b as char);
        }
    }
    let trimmed = out.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

#[cfg(any(not(target_os = "windows"), test))]
pub fn parse_edid_model_name(edid: &[u8]) -> Option<String> {
    const EDID_HEADER: [u8; 8] = [0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x00];
    if edid.len() < 128 || edid[0..8] != EDID_HEADER {
        return None;
    }

    let brand = decode_pnp_id(edid[8], edid[9]).and_then(|code| map_pnp_manufacturer(&code));

    let mut monitor_name: Option<String> = None;
    let mut fallback_text: Option<String> = None;

    for offset in [54usize, 72, 90, 108] {
        let block = &edid[offset..offset + 18];
        if block[0] == 0 && block[1] == 0 && block[2] == 0 {
            if block[3] == 0xFC {
                monitor_name = extract_edid_descriptor_text(block);
                if monitor_name.is_some() {
                    break;
                }
            } else if block[3] == 0xFE && fallback_text.is_none() {
                fallback_text = extract_edid_descriptor_text(block)
                    .filter(|s| s.chars().any(|c| c.is_ascii_alphanumeric()));
            }
        }
    }

    let raw_name = monitor_name.or(fallback_text);
    match (brand, raw_name) {
        (Some(b), Some(n)) => {
            let n_lower = n.to_ascii_lowercase();
            let b_lower = b.to_ascii_lowercase();
            if n_lower.starts_with(&b_lower) {
                Some(n)
            } else {
                Some(format!("{} {}", b, n))
            }
        }
        (None, Some(n)) => Some(n),
        (Some(b), None) => Some(b.to_string()),
        (None, None) => None,
    }
}

pub fn finalize_monitors(monitors: &mut [MonitorDevice]) {
    monitors.sort_by(|a, b| {
        (!a.is_primary, a.left, a.top, &a.device_name).cmp(&(
            !b.is_primary,
            b.left,
            b.top,
            &b.device_name,
        ))
    });
    for (i, m) in monitors.iter_mut().enumerate() {
        m.index = i;
    }
}

pub fn build_monitor_labels(monitors: &[MonitorDevice], primary_tag: &str) -> Vec<String> {
    use std::collections::HashMap;

    let mut counts: HashMap<String, usize> = HashMap::new();
    for m in monitors {
        *counts.entry(m.model_name.to_ascii_lowercase()).or_insert(0) += 1;
    }

    let mut seen: HashMap<String, usize> = HashMap::new();
    monitors
        .iter()
        .enumerate()
        .map(|(idx, m)| {
            let key = m.model_name.to_ascii_lowercase();
            let total = counts.get(&key).copied().unwrap_or(1);
            let occ = seen.entry(key).or_insert(0);
            *occ += 1;

            let dup = if total > 1 {
                let clean_dev = m.device_name.trim_start_matches(r"\\.\").trim();
                if !clean_dev.is_empty() && !clean_dev.eq_ignore_ascii_case(&m.model_name) {
                    format!(" ({})", clean_dev)
                } else {
                    format!(" #{}", *occ)
                }
            } else {
                String::new()
            };

            if m.is_primary {
                format!(
                    "{}. {}{} — {}×{} ({})",
                    idx + 1,
                    m.model_name,
                    dup,
                    m.width,
                    m.height,
                    primary_tag
                )
            } else {
                format!(
                    "{}. {}{} — {}×{}",
                    idx + 1,
                    m.model_name,
                    dup,
                    m.width,
                    m.height
                )
            }
        })
        .collect()
}

pub fn resolve_monitor_index(
    monitors: &[MonitorDevice],
    saved_id: &str,
    saved_index: usize,
) -> usize {
    if monitors.is_empty() {
        return 0;
    }
    let primary_idx = monitors.iter().position(|m| m.is_primary).unwrap_or(0);
    let trimmed_id = saved_id.trim();
    if !trimmed_id.is_empty() {
        return monitors
            .iter()
            .position(|m| m.id == trimmed_id)
            .unwrap_or(primary_idx);
    }
    if saved_index < monitors.len() {
        saved_index
    } else {
        primary_idx
    }
}

#[cfg(target_os = "windows")]
fn utf16_z_to_string(slice: &[u16]) -> String {
    let len = slice.iter().position(|&c| c == 0).unwrap_or(slice.len());
    String::from_utf16_lossy(&slice[..len]).trim().to_string()
}

#[cfg(target_os = "windows")]
pub mod win32 {
    use super::{MonitorDevice, build_monitor_labels, finalize_monitors, utf16_z_to_string};
    use std::collections::HashMap;
    use std::mem::size_of;
    use windows::Win32::Devices::Display::{
        DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME, DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME,
        DISPLAYCONFIG_DEVICE_INFO_HEADER, DISPLAYCONFIG_MODE_INFO, DISPLAYCONFIG_PATH_INFO,
        DISPLAYCONFIG_SOURCE_DEVICE_NAME, DISPLAYCONFIG_TARGET_DEVICE_NAME,
        DisplayConfigGetDeviceInfo, GetDisplayConfigBufferSizes, QDC_ONLY_ACTIVE_PATHS,
        QueryDisplayConfig,
    };
    use windows::Win32::Foundation::{ERROR_SUCCESS, LPARAM, POINT, RECT};
    use windows::Win32::Graphics::Gdi::{
        DISPLAY_DEVICEW, EnumDisplayDevicesW, EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR,
        MONITOR_DEFAULTTONEAREST, MONITORINFO, MONITORINFOEXW, MonitorFromPoint,
    };
    use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
    use windows::core::{BOOL, PCWSTR};

    const MONITORINFOF_PRIMARY: u32 = 1;

    fn query_display_config_map() -> HashMap<String, (String, String)> {
        let mut map = HashMap::new();
        let mut num_paths = 0u32;
        let mut num_modes = 0u32;

        let err = unsafe {
            GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut num_paths, &mut num_modes)
        };
        if err != ERROR_SUCCESS || num_paths == 0 {
            return map;
        }

        let mut paths = vec![DISPLAYCONFIG_PATH_INFO::default(); num_paths as usize];
        let mut modes = vec![DISPLAYCONFIG_MODE_INFO::default(); num_modes as usize];

        let err = unsafe {
            QueryDisplayConfig(
                QDC_ONLY_ACTIVE_PATHS,
                &mut num_paths,
                paths.as_mut_ptr(),
                &mut num_modes,
                modes.as_mut_ptr(),
                None,
            )
        };
        if err != ERROR_SUCCESS {
            return map;
        }

        for path in paths.into_iter().take(num_paths as usize) {
            let mut src_name = DISPLAYCONFIG_SOURCE_DEVICE_NAME {
                header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
                    r#type: DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME,
                    size: size_of::<DISPLAYCONFIG_SOURCE_DEVICE_NAME>() as u32,
                    adapterId: path.sourceInfo.adapterId,
                    id: path.sourceInfo.id,
                },
                viewGdiDeviceName: [0; 32],
            };
            let src_res = unsafe { DisplayConfigGetDeviceInfo(&mut src_name.header as *mut _) };
            if src_res != ERROR_SUCCESS.0 as i32 {
                continue;
            }
            let view_name = utf16_z_to_string(&src_name.viewGdiDeviceName);
            if view_name.is_empty() {
                continue;
            }

            let mut tgt_name = DISPLAYCONFIG_TARGET_DEVICE_NAME {
                header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
                    r#type: DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME,
                    size: size_of::<DISPLAYCONFIG_TARGET_DEVICE_NAME>() as u32,
                    adapterId: path.targetInfo.adapterId,
                    id: path.targetInfo.id,
                },
                ..Default::default()
            };
            let tgt_res = unsafe { DisplayConfigGetDeviceInfo(&mut tgt_name.header as *mut _) };
            if tgt_res != ERROR_SUCCESS.0 as i32 {
                continue;
            }

            let friendly = utf16_z_to_string(&tgt_name.monitorFriendlyDeviceName);
            let dev_path = utf16_z_to_string(&tgt_name.monitorDevicePath);
            map.insert(view_name.to_uppercase(), (friendly, dev_path));
        }

        map
    }

    fn query_gdi_monitor_name(device_name: &str) -> Option<String> {
        let wide_dev: Vec<u16> = device_name
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let mut dd = DISPLAY_DEVICEW {
            cb: size_of::<DISPLAY_DEVICEW>() as u32,
            ..Default::default()
        };
        let ok = unsafe { EnumDisplayDevicesW(PCWSTR(wide_dev.as_ptr()), 0, &mut dd, 0).as_bool() };
        if ok {
            let s = utf16_z_to_string(&dd.DeviceString);
            if !s.is_empty() {
                return Some(s);
            }
        }
        None
    }

    fn query_monitor_scale(hmonitor: HMONITOR) -> f32 {
        let mut dpi_x = 96u32;
        let mut dpi_y = 96u32;
        let res = unsafe { GetDpiForMonitor(hmonitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y) };
        if res.is_ok() && dpi_x > 0 {
            dpi_x as f32 / 96.0
        } else {
            1.0
        }
    }

    struct EnumState {
        list: Vec<MonitorDevice>,
        display_map: HashMap<String, (String, String)>,
    }

    pub fn list_monitors() -> Vec<MonitorDevice> {
        let mut state = EnumState {
            list: Vec::new(),
            display_map: query_display_config_map(),
        };
        let state_ptr = &mut state as *mut EnumState as isize;

        unsafe extern "system" fn monitor_enum_proc(
            hmonitor: HMONITOR,
            _hdc: HDC,
            _rect: *mut RECT,
            lparam: LPARAM,
        ) -> BOOL {
            unsafe {
                let state = &mut *(lparam.0 as *mut EnumState);
                let mut mi_ex = MONITORINFOEXW::default();
                mi_ex.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;

                if GetMonitorInfoW(hmonitor, &mut mi_ex.monitorInfo as *mut MONITORINFO).as_bool() {
                    let mi = mi_ex.monitorInfo;
                    let is_primary = (mi.dwFlags & MONITORINFOF_PRIMARY) != 0;
                    let index = state.list.len();
                    let width = mi.rcMonitor.right - mi.rcMonitor.left;
                    let height = mi.rcMonitor.bottom - mi.rcMonitor.top;
                    let work_width = mi.rcWork.right - mi.rcWork.left;
                    let work_height = mi.rcWork.bottom - mi.rcWork.top;

                    let device_name = utf16_z_to_string(&mi_ex.szDevice);
                    let dev_upper = device_name.to_uppercase();
                    let (dc_friendly, dc_path) = state
                        .display_map
                        .get(&dev_upper)
                        .cloned()
                        .unwrap_or_default();

                    let model_name = if !dc_friendly.is_empty() {
                        dc_friendly
                    } else if let Some(gdi_name) = query_gdi_monitor_name(&device_name)
                        .filter(|s| !s.eq_ignore_ascii_case("Generic PnP Monitor"))
                    {
                        gdi_name
                    } else if let Some(gdi_any) = query_gdi_monitor_name(&device_name) {
                        gdi_any
                    } else {
                        let stripped = device_name.trim_start_matches(r"\\.\").trim();
                        if stripped.is_empty() {
                            format!("Monitor {}", index + 1)
                        } else {
                            stripped.to_string()
                        }
                    };

                    let id = if !dc_path.is_empty() {
                        dc_path
                    } else if !device_name.is_empty() {
                        device_name.clone()
                    } else {
                        format!("monitor-{}", index)
                    };

                    let scale_factor = query_monitor_scale(hmonitor);

                    state.list.push(MonitorDevice {
                        index,
                        id,
                        model_name,
                        device_name,
                        name: String::new(),
                        is_primary,
                        scale_factor,
                        left: mi.rcMonitor.left,
                        top: mi.rcMonitor.top,
                        width,
                        height,
                        work_left: mi.rcWork.left,
                        work_top: mi.rcWork.top,
                        work_right: mi.rcWork.right,
                        work_bottom: mi.rcWork.bottom,
                        work_width,
                        work_height,
                    });
                }

                BOOL(1)
            }
        }

        unsafe {
            let _ = EnumDisplayMonitors(None, None, Some(monitor_enum_proc), LPARAM(state_ptr));
        }

        if state.list.is_empty() {
            state.list.push(MonitorDevice {
                index: 0,
                id: "primary-fallback".to_string(),
                model_name: "Monitor Principal".to_string(),
                device_name: "DISPLAY1".to_string(),
                name: "1. Monitor Principal — 1920×1080 (Primary)".to_string(),
                is_primary: true,
                scale_factor: 1.0,
                left: 0,
                top: 0,
                width: 1920,
                height: 1080,
                work_left: 0,
                work_top: 0,
                work_right: 1920,
                work_bottom: 1040,
                work_width: 1920,
                work_height: 1040,
            });
        }

        finalize_monitors(&mut state.list);
        let labels = build_monitor_labels(&state.list, "Primary");
        for (m, label) in state.list.iter_mut().zip(labels) {
            m.name = label;
        }

        state.list
    }

    pub fn list_monitors_for_window(_window: Option<&slint::Window>) -> Vec<MonitorDevice> {
        list_monitors()
    }

    pub fn refresh_monitor_work_area(monitor: &mut MonitorDevice) {
        let pt = POINT {
            x: monitor.left + monitor.width / 2,
            y: monitor.top + monitor.height / 2,
        };
        unsafe {
            let hmonitor = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
            let mut mi = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as u32,
                rcMonitor: RECT::default(),
                rcWork: RECT::default(),
                dwFlags: 0,
            };
            if GetMonitorInfoW(hmonitor, &mut mi).as_bool() {
                monitor.left = mi.rcMonitor.left;
                monitor.top = mi.rcMonitor.top;
                monitor.width = (mi.rcMonitor.right - mi.rcMonitor.left).max(1);
                monitor.height = (mi.rcMonitor.bottom - mi.rcMonitor.top).max(1);
                monitor.work_left = mi.rcWork.left;
                monitor.work_top = mi.rcWork.top;
                monitor.work_right = mi.rcWork.right;
                monitor.work_bottom = mi.rcWork.bottom;
                monitor.work_width = (mi.rcWork.right - mi.rcWork.left).max(1);
                monitor.work_height = (mi.rcWork.bottom - mi.rcWork.top).max(1);
                monitor.scale_factor = query_monitor_scale(hmonitor);
            }
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub mod win32 {
    use super::{MonitorDevice, build_monitor_labels, finalize_monitors, parse_edid_model_name};
    use slint::winit_030::WinitWindowAccessor;

    struct X11DesktopGeometry {
        workarea: Option<(i32, i32, i32, i32)>,
        screen_size: Option<(i32, i32)>,
    }

    #[allow(clippy::too_many_arguments)]
    pub fn build_monitor_device(
        index: usize,
        id: String,
        model_name: String,
        device_name: String,
        is_primary: bool,
        scale_factor: f32,
        pos: (i32, i32),
        size: (i32, i32),
        workarea: Option<(i32, i32, i32, i32)>,
    ) -> MonitorDevice {
        let (left, top) = pos;
        let (width, height) = size;
        let right = left + width;
        let bottom = top + height;

        let (work_left, work_top, work_right, work_bottom) = match workarea {
            Some((wx, wy, ww, wh)) if ww > 0 && wh > 0 => {
                let wr = wx + ww;
                let wb = wy + wh;
                let il = left.max(wx);
                let it = top.max(wy);
                let ir = right.min(wr);
                let ib = bottom.min(wb);
                if ir > il && ib > it {
                    (il, it, ir, ib)
                } else {
                    (left, top, right, bottom)
                }
            }
            _ => (left, top, right, bottom),
        };

        MonitorDevice {
            index,
            id,
            model_name,
            device_name,
            name: String::new(),
            is_primary,
            scale_factor: if scale_factor > 0.0 && scale_factor.is_finite() {
                scale_factor
            } else {
                1.0
            },
            left,
            top,
            width,
            height,
            work_left,
            work_top,
            work_right,
            work_bottom,
            work_width: (work_right - work_left).max(1),
            work_height: (work_bottom - work_top).max(1),
        }
    }

    fn read_sysfs_edid_model(connector: &str) -> Option<String> {
        let drm_dir = std::path::Path::new("/sys/class/drm");
        let entries = std::fs::read_dir(drm_dir).ok()?;
        let clean_conn = connector.trim();
        if clean_conn.is_empty() {
            return None;
        }
        // X11 RandR names e.g. "HDMI-1" often map to sysfs "card0-HDMI-A-1"
        let alt_conn = if let Some(rest) = clean_conn.strip_prefix("HDMI-")
            && !rest.starts_with("A-")
            && !rest.starts_with("B-")
        {
            Some(format!("HDMI-A-{}", rest))
        } else {
            None
        };

        for entry in entries.flatten() {
            let name = entry.file_name();
            let name_str = name.to_string_lossy();
            let suffix_match = name_str.ends_with(&format!("-{}", clean_conn))
                || alt_conn
                    .as_ref()
                    .is_some_and(|alt| name_str.ends_with(&format!("-{}", alt)));
            if suffix_match {
                let edid_path = entry.path().join("edid");
                if let Ok(bytes) = std::fs::read(&edid_path)
                    && let Some(model) = parse_edid_model_name(&bytes)
                {
                    return Some(model);
                }
            }
        }
        None
    }

    fn query_x11_workarea_and_screen() -> X11DesktopGeometry {
        use x11rb::connection::Connection;
        use x11rb::protocol::xproto::{AtomEnum, ConnectionExt};

        let Ok((conn, screen_num)) = x11rb::connect(None) else {
            return X11DesktopGeometry {
                workarea: None,
                screen_size: None,
            };
        };
        let Some(screen) = conn.setup().roots.get(screen_num) else {
            return X11DesktopGeometry {
                workarea: None,
                screen_size: None,
            };
        };
        let screen_dims = Some((
            screen.width_in_pixels as i32,
            screen.height_in_pixels as i32,
        ));
        let root = screen.root;

        let Ok(atom_cookie) = conn.intern_atom(false, b"_NET_WORKAREA") else {
            return X11DesktopGeometry {
                workarea: None,
                screen_size: screen_dims,
            };
        };
        let Ok(atom_reply) = atom_cookie.reply() else {
            return X11DesktopGeometry {
                workarea: None,
                screen_size: screen_dims,
            };
        };
        if atom_reply.atom == 0 {
            return X11DesktopGeometry {
                workarea: None,
                screen_size: screen_dims,
            };
        }

        let Ok(prop_cookie) =
            conn.get_property(false, root, atom_reply.atom, AtomEnum::CARDINAL, 0, 4)
        else {
            return X11DesktopGeometry {
                workarea: None,
                screen_size: screen_dims,
            };
        };
        let Ok(prop) = prop_cookie.reply() else {
            return X11DesktopGeometry {
                workarea: None,
                screen_size: screen_dims,
            };
        };
        if let Some(mut vals) = prop.value32()
            && let (Some(x), Some(y), Some(w), Some(h)) =
                (vals.next(), vals.next(), vals.next(), vals.next())
            && w > 0
            && h > 0
        {
            return X11DesktopGeometry {
                workarea: Some((x as i32, y as i32, w as i32, h as i32)),
                screen_size: screen_dims,
            };
        }
        X11DesktopGeometry {
            workarea: None,
            screen_size: screen_dims,
        }
    }

    fn query_x11_randr_monitors(workarea: Option<(i32, i32, i32, i32)>) -> Vec<MonitorDevice> {
        use x11rb::connection::Connection;
        use x11rb::protocol::randr::{self, ConnectionExt as _};
        use x11rb::protocol::xproto::{AtomEnum, ConnectionExt as _};

        let Ok((conn, screen_num)) = x11rb::connect(None) else {
            return Vec::new();
        };
        let Some(screen) = conn.setup().roots.get(screen_num) else {
            return Vec::new();
        };
        let root = screen.root;

        let Ok(res_cookie) = conn.randr_get_screen_resources_current(root) else {
            return Vec::new();
        };
        let Ok(resources) = res_cookie.reply() else {
            return Vec::new();
        };
        let config_ts = resources.config_timestamp;

        let primary_output = conn
            .randr_get_output_primary(root)
            .ok()
            .and_then(|c| c.reply().ok())
            .map(|r| r.output)
            .unwrap_or(0);

        let edid_atom = conn
            .intern_atom(false, b"EDID")
            .ok()
            .and_then(|c| c.reply().ok())
            .map(|r| r.atom)
            .unwrap_or(0);

        let mut list = Vec::new();
        for output in resources.outputs {
            let Ok(out_cookie) = conn.randr_get_output_info(output, config_ts) else {
                continue;
            };
            let Ok(out_info) = out_cookie.reply() else {
                continue;
            };
            if out_info.crtc == 0 || out_info.connection != randr::Connection::CONNECTED {
                continue;
            }
            let Ok(crtc_cookie) = conn.randr_get_crtc_info(out_info.crtc, config_ts) else {
                continue;
            };
            let Ok(crtc_info) = crtc_cookie.reply() else {
                continue;
            };
            if crtc_info.width == 0 || crtc_info.height == 0 {
                continue;
            }

            let connector = String::from_utf8_lossy(&out_info.name).trim().to_string();
            let edid_model = if edid_atom != 0 {
                conn.randr_get_output_property(
                    output,
                    edid_atom,
                    AtomEnum::ANY,
                    0,
                    128,
                    false,
                    false,
                )
                .ok()
                .and_then(|c| c.reply().ok())
                .and_then(|prop| parse_edid_model_name(&prop.data))
            } else {
                None
            };

            let model_name = edid_model
                .or_else(|| read_sysfs_edid_model(&connector))
                .unwrap_or_else(|| {
                    if connector.is_empty() {
                        format!("Monitor {}", list.len() + 1)
                    } else {
                        connector.clone()
                    }
                });
            let id = format!("{}|{}", connector, model_name);
            let is_primary = output == primary_output;

            list.push(build_monitor_device(
                list.len(),
                id,
                model_name,
                connector,
                is_primary,
                1.0,
                (crtc_info.x as i32, crtc_info.y as i32),
                (crtc_info.width as i32, crtc_info.height as i32),
                workarea,
            ));
        }

        if !list.is_empty() && !list.iter().any(|m| m.is_primary) {
            list.sort_by_key(|m| (m.left, m.top));
            list[0].is_primary = true;
        }

        list
    }

    pub fn list_monitors_for_window(window: Option<&slint::Window>) -> Vec<MonitorDevice> {
        let x11_geom = query_x11_workarea_and_screen();
        let mut list = query_x11_randr_monitors(x11_geom.workarea);

        // Enrich scale factors from winit if a window is available
        if !list.is_empty()
            && let Some(win) = window
        {
            win.with_winit_window(|winit_win| {
                for winit_mon in winit_win.available_monitors() {
                    let pos = winit_mon.position();
                    let size = winit_mon.size();
                    let sf = winit_mon.scale_factor() as f32;
                    for m in &mut list {
                        if m.left == pos.x
                            && m.top == pos.y
                            && m.width == size.width as i32
                            && m.height == size.height as i32
                        {
                            m.scale_factor = if sf > 0.0 && sf.is_finite() { sf } else { 1.0 };
                        }
                    }
                }
            });
        }

        if list.is_empty()
            && let Some(win) = window
        {
            win.with_winit_window(|winit_win| {
                let primary = winit_win.primary_monitor();
                let current = winit_win.current_monitor();
                let mut raw_monitors: Vec<_> = winit_win.available_monitors().collect();
                if raw_monitors.is_empty()
                    && let Some(cur) = current.clone()
                {
                    raw_monitors.push(cur);
                }

                raw_monitors.sort_by_key(|m| {
                    let is_prim = primary.as_ref().is_some_and(|p| p == m);
                    let pos = m.position();
                    (!is_prim, pos.x, pos.y)
                });

                for (idx, m) in raw_monitors.into_iter().enumerate() {
                    let pos = m.position();
                    let size = m.size();
                    let is_primary = primary.as_ref().is_some_and(|p| p == &m) || idx == 0;
                    let raw_name = m.name().unwrap_or_else(|| format!("Monitor {}", idx + 1));
                    let model_name =
                        read_sysfs_edid_model(&raw_name).unwrap_or_else(|| raw_name.clone());
                    let id = format!("{}|{}", raw_name, model_name);
                    list.push(build_monitor_device(
                        idx,
                        id,
                        model_name,
                        raw_name,
                        is_primary,
                        m.scale_factor() as f32,
                        (pos.x, pos.y),
                        (size.width as i32, size.height as i32),
                        x11_geom.workarea,
                    ));
                }
            });
        }

        if list.is_empty() {
            let (sw, sh) = x11_geom.screen_size.unwrap_or((1920, 1080));
            list.push(build_monitor_device(
                0,
                "default-monitor".to_string(),
                "Monitor Padrão".to_string(),
                "DISPLAY1".to_string(),
                true,
                1.0,
                (0, 0),
                (sw, sh),
                x11_geom.workarea,
            ));
        }

        finalize_monitors(&mut list);
        let labels = build_monitor_labels(&list, "Primary");
        for (m, label) in list.iter_mut().zip(labels) {
            m.name = label;
        }

        list
    }

    pub fn list_monitors() -> Vec<MonitorDevice> {
        list_monitors_for_window(None)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn build_monitor_device_intersects_workarea_and_handles_secondary_monitors() {
            let primary = build_monitor_device(
                0,
                "DP-1|LG".to_string(),
                "LG ULTRAGEAR".to_string(),
                "DP-1".to_string(),
                true,
                1.0,
                (0, 0),
                (2560, 1440),
                Some((0, 32, 2560, 1360)),
            );
            assert_eq!(primary.work_left, 0);
            assert_eq!(primary.work_top, 32);
            assert_eq!(primary.work_right, 2560);
            assert_eq!(primary.work_bottom, 1392);
            assert_eq!(primary.work_width, 2560);
            assert_eq!(primary.work_height, 1360);

            let secondary = build_monitor_device(
                1,
                "HDMI-1|Dell".to_string(),
                "Dell U2723QE".to_string(),
                "HDMI-1".to_string(),
                false,
                1.25,
                (2560, 0),
                (1920, 1080),
                Some((0, 32, 2560, 1360)),
            );
            assert_eq!(secondary.work_left, 2560);
            assert_eq!(secondary.work_top, 0);
            assert_eq!(secondary.work_right, 4480);
            assert_eq!(secondary.work_width, 1920);
            assert_eq!(secondary.work_height, 1080);
            assert!((secondary.scale_factor - 1.25).abs() < 0.001);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_mon(
        id: &str,
        model: &str,
        dev: &str,
        is_primary: bool,
        pos: (i32, i32),
        size: (i32, i32),
    ) -> MonitorDevice {
        let (left, top) = pos;
        let (w, h) = size;
        MonitorDevice {
            index: 0,
            id: id.to_string(),
            model_name: model.to_string(),
            device_name: dev.to_string(),
            name: String::new(),
            is_primary,
            scale_factor: 1.0,
            left,
            top,
            width: w,
            height: h,
            work_left: left,
            work_top: top,
            work_right: left + w,
            work_bottom: top + h,
            work_width: w,
            work_height: h,
        }
    }

    fn build_sample_edid(pnp: [u8; 2], desc_tag: u8, name: &[u8]) -> Vec<u8> {
        let mut edid = vec![0u8; 128];
        edid[0..8].copy_from_slice(&[0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x00]);
        edid[8] = pnp[0];
        edid[9] = pnp[1];
        // Descriptor block at offset 54
        edid[54] = 0x00;
        edid[55] = 0x00;
        edid[56] = 0x00;
        edid[57] = desc_tag;
        let len = name.len().min(13);
        edid[59..59 + len].copy_from_slice(&name[..len]);
        if len < 13 {
            edid[59 + len] = 0x0A;
        }
        edid
    }

    #[test]
    fn parse_edid_model_name_extracts_brand_and_avoids_duplicate_prefix() {
        // GSM ('G'=7, 'S'=19, 'M'=13 -> 0x1E, 0x6D) -> "LG"
        let lg_edid = build_sample_edid([0x1E, 0x6D], 0xFC, b"LG ULTRAGEAR");
        assert_eq!(
            parse_edid_model_name(&lg_edid).as_deref(),
            Some("LG ULTRAGEAR")
        );

        // DEL ('D'=4, 'E'=5, 'L'=12 -> 0x10, 0xAC) -> "Dell" prefixed onto "U2723QE"
        let dell_edid = build_sample_edid([0x10, 0xAC], 0xFC, b"U2723QE");
        assert_eq!(
            parse_edid_model_name(&dell_edid).as_deref(),
            Some("Dell U2723QE")
        );

        // Rejects truncated or invalid header
        assert_eq!(parse_edid_model_name(&[0u8; 64]), None);
        let mut bad_hdr = lg_edid.clone();
        bad_hdr[0] = 0x01;
        assert_eq!(parse_edid_model_name(&bad_hdr), None);
    }

    #[test]
    fn finalize_monitors_places_primary_first_and_sorts_secondaries_geometrically() {
        let mut mons = vec![
            make_mon("right", "Dell", "HDMI-1", false, (2560, 0), (1920, 1080)),
            make_mon("left", "AOC", "DP-2", false, (-1920, 0), (1920, 1080)),
            make_mon("prim", "LG ULTRAGEAR", "DP-1", true, (0, 0), (2560, 1440)),
        ];
        finalize_monitors(&mut mons);
        assert_eq!(mons[0].id, "prim");
        assert_eq!(mons[0].index, 0);
        assert_eq!(mons[1].id, "left");
        assert_eq!(mons[1].index, 1);
        assert_eq!(mons[2].id, "right");
        assert_eq!(mons[2].index, 2);
    }

    #[test]
    fn build_monitor_labels_supports_more_than_three_and_disambiguates_duplicates() {
        let mons = vec![
            make_mon(
                "id1",
                "LG ULTRAGEAR",
                "DISPLAY1",
                true,
                (0, 0),
                (2560, 1440),
            ),
            make_mon(
                "id2",
                "Dell U2419H",
                "DISPLAY2",
                false,
                (2560, 0),
                (1920, 1080),
            ),
            make_mon(
                "id3",
                "Dell U2419H",
                "DISPLAY3",
                false,
                (4480, 0),
                (1920, 1080),
            ),
            make_mon(
                "id4",
                "ASUS VG248",
                "DISPLAY4",
                false,
                (6400, 0),
                (1920, 1080),
            ),
        ];
        let labels = build_monitor_labels(&mons, "Principal");
        assert_eq!(labels.len(), 4);
        assert_eq!(labels[0], "1. LG ULTRAGEAR — 2560×1440 (Principal)");
        assert_eq!(labels[1], "2. Dell U2419H (DISPLAY2) — 1920×1080");
        assert_eq!(labels[2], "3. Dell U2419H (DISPLAY3) — 1920×1080");
        assert_eq!(labels[3], "4. ASUS VG248 — 1920×1080");
    }

    #[test]
    fn resolve_monitor_index_matches_stable_id_and_falls_back_to_primary() {
        let mons = vec![
            make_mon("prim-id", "LG", "DP-1", true, (0, 0), (2560, 1440)),
            make_mon("sec-id", "Dell", "HDMI-1", false, (2560, 0), (1920, 1080)),
            make_mon("third-id", "AOC", "DP-2", false, (-1920, 0), (1920, 1080)),
        ];

        // Matches saved_id even if saved_index points elsewhere
        assert_eq!(resolve_monitor_index(&mons, "third-id", 1), 2);
        // Falls back to Primary when saved monitor is disconnected
        assert_eq!(resolve_monitor_index(&mons, "disconnected-id", 2), 0);
        // Legacy config without saved_id uses saved_index if in range, else Primary
        assert_eq!(resolve_monitor_index(&mons, "", 1), 1);
        assert_eq!(resolve_monitor_index(&mons, "", 9), 0);
    }
}
