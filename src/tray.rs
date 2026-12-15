#[derive(Debug, Clone, Copy, Default)]
pub struct TrayEvents {
    #[cfg(windows)]
    pub toggle_appbar: bool,
    pub toggle_vis: bool,
    pub open_settings: bool,
    pub toggle_side: bool,
    pub cycle_screen: bool,
    pub reload_sensors: bool,
    pub update_pos: bool,
    pub show_window: bool,
    pub display_changed: bool,
    pub reapply_backdrop: bool,
    pub exit: bool,
}

#[cfg(any(target_os = "windows", test))]
pub fn should_demote_for_fullscreen(
    is_fullscreen: bool,
    fg_monitor_raw: isize,
    own_monitor_raw: isize,
) -> bool {
    is_fullscreen && fg_monitor_raw != 0 && fg_monitor_raw == own_monitor_raw
}

#[cfg(any(target_os = "windows", test))]
pub fn is_backdrop_reapply_message(msg: u32, taskbar_created_msg: u32) -> bool {
    const WM_SETTINGCHANGE_ID: u32 = 0x001A;
    const WM_THEMECHANGED_ID: u32 = 0x031A;
    const WM_DWMCOMPOSITIONCHANGED_ID: u32 = 0x031E;
    const WM_DWMCOLORIZATIONCOLORCHANGED_ID: u32 = 0x0320;

    matches!(
        msg,
        WM_SETTINGCHANGE_ID
            | WM_THEMECHANGED_ID
            | WM_DWMCOMPOSITIONCHANGED_ID
            | WM_DWMCOLORIZATIONCOLORCHANGED_ID
    ) || (taskbar_created_msg != 0 && msg == taskbar_created_msg)
}

#[cfg(any(target_os = "windows", test))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FramelessMessageAction {
    PassThrough,
    Return(isize),
    SanitizeStyle,
}

/// Suppresses Win32 non-client titlebar painting, white background erase flashes,
/// and attempts by the windowing layer to re-introduce `WS_CAPTION`/`WS_THICKFRAME`
/// on the frameless sidebar HWND.
#[cfg(any(target_os = "windows", test))]
pub fn resolve_frameless_message_action(msg: u32, _wparam: usize) -> FramelessMessageAction {
    const WM_ERASEBKGND_ID: u32 = 0x0014;
    const WM_STYLECHANGING_ID: u32 = 0x007C;
    const WM_NCCALCSIZE_ID: u32 = 0x0083;
    const WM_NCPAINT_ID: u32 = 0x0085;
    const WM_NCACTIVATE_ID: u32 = 0x0086;

    match msg {
        WM_NCCALCSIZE_ID | WM_NCPAINT_ID => FramelessMessageAction::Return(0),
        WM_NCACTIVATE_ID | WM_ERASEBKGND_ID => FramelessMessageAction::Return(1),
        WM_STYLECHANGING_ID => FramelessMessageAction::SanitizeStyle,
        _ => FramelessMessageAction::PassThrough,
    }
}

#[cfg(target_os = "windows")]
pub mod win32 {
    use super::{
        FramelessMessageAction, TrayEvents, is_backdrop_reapply_message,
        resolve_frameless_message_action,
    };
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
    use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, WPARAM};
    use windows::Win32::Graphics::Gdi::{MONITOR_DEFAULTTONEAREST, MonitorFromWindow};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::Shell::{
        DefSubclassProc, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
        RemoveWindowSubclass, SetWindowSubclass, Shell_NotifyIconW,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        AppendMenuW, CreatePopupMenu, DestroyMenu, GWL_EXSTYLE, GWL_STYLE, GetCursorPos,
        GetForegroundWindow, GetSystemMetrics, HICON, HWND_BOTTOM, HWND_NOTOPMOST, HWND_TOPMOST,
        IDI_APPLICATION, IMAGE_ICON, LR_DEFAULTCOLOR, LR_SHARED, LoadIconW, LoadImageW,
        MF_SEPARATOR, MF_STRING, RegisterWindowMessageW, SM_CXSMICON, SM_CYSMICON, STYLESTRUCT,
        SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetForegroundWindow, SetWindowPos, TPM_BOTTOMALIGN,
        TPM_RIGHTBUTTON, TrackPopupMenuEx, WM_APP, WM_LBUTTONDBLCLK, WM_LBUTTONUP, WM_RBUTTONUP,
        WM_USER,
    };
    use windows::core::{PCWSTR, w};

    pub const WM_APPBAR_CALLBACK: u32 = WM_USER + 102;
    pub const WM_SHOW_EXISTING_INSTANCE: u32 = WM_USER + 103;
    pub const ABN_POSCHANGED: usize = 1;
    pub const ABN_FULLSCREENAPP: usize = 2;

    const WM_TRAYICON: u32 = WM_APP + 42;
    const WM_HOTKEY: u32 = 0x0312;
    const WM_DISPLAYCHANGE: u32 = 0x007E;
    const HOTKEY_TOGGLE_ID: i32 = 100;
    const HOTKEY_EDGE_ID: i32 = 101;
    const HOTKEY_APPBAR_ID: i32 = 103;
    static SHOULD_TOGGLE_APPBAR: AtomicBool = AtomicBool::new(false);
    const HOTKEY_SCREEN_ID: i32 = 102;
    const ID_TOGGLE_VISIBILITY: usize = 1001;
    const ID_SETTINGS: usize = 1002;
    const ID_TOGGLE_SIDE: usize = 1003;
    const ID_CYCLE_SCREEN: usize = 1004;
    const ID_RELOAD_SENSORS: usize = 1005;
    const ID_GITHUB: usize = 1006;
    const ID_EXIT: usize = 1007;

    unsafe extern "system" {
        fn RegisterHotKey(hwnd: HWND, id: i32, fs_modifiers: u32, vk: u32) -> windows::core::BOOL;
        fn UnregisterHotKey(hwnd: HWND, id: i32) -> windows::core::BOOL;
    }

    static TRAY_SUBCLASS_ID: usize = 999;
    static SHOULD_TOGGLE_VISIBILITY: AtomicBool = AtomicBool::new(false);
    static SHOULD_OPEN_SETTINGS: AtomicBool = AtomicBool::new(false);
    static SHOULD_TOGGLE_SIDE: AtomicBool = AtomicBool::new(false);
    static SHOULD_CYCLE_SCREEN: AtomicBool = AtomicBool::new(false);
    static SHOULD_RELOAD_SENSORS: AtomicBool = AtomicBool::new(false);
    static SHOULD_UPDATE_POS: AtomicBool = AtomicBool::new(false);
    static SHOULD_SHOW_WINDOW: AtomicBool = AtomicBool::new(false);
    static SHOULD_REFRESH_DISPLAYS: AtomicBool = AtomicBool::new(false);
    static SHOULD_REAPPLY_BACKDROP: AtomicBool = AtomicBool::new(false);
    static SHOULD_EXIT: AtomicBool = AtomicBool::new(false);
    static TASKBAR_CREATED_MSG: AtomicU32 = AtomicU32::new(0);
    static IS_ALWAYS_TOP: AtomicBool = AtomicBool::new(true);
    static IS_COVERED_BY_FULLSCREEN: AtomicBool = AtomicBool::new(false);
    static TRAY_CULTURE: std::sync::RwLock<String> = std::sync::RwLock::new(String::new());

    pub fn set_always_top_state(always_top: bool) {
        IS_ALWAYS_TOP.store(always_top, Ordering::SeqCst);
    }

    fn same_monitor(hwnd: HWND, fg: HWND) -> bool {
        !fg.0.is_null()
            && fg != hwnd
            && unsafe {
                super::should_demote_for_fullscreen(
                    true,
                    MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST).0 as isize,
                    MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST).0 as isize,
                )
            }
    }

    fn set_covered(hwnd: HWND, covered: bool) {
        if covered == is_fullscreen_covered() {
            return;
        }
        let order = if covered {
            HWND_BOTTOM
        } else if IS_ALWAYS_TOP.load(Ordering::SeqCst) {
            HWND_TOPMOST
        } else {
            HWND_NOTOPMOST
        };
        unsafe {
            if SetWindowPos(
                hwnd,
                Some(order),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            )
            .is_ok()
            {
                IS_COVERED_BY_FULLSCREEN.store(covered, Ordering::SeqCst);
                if !covered {
                    SHOULD_REAPPLY_BACKDROP.store(true, Ordering::SeqCst);
                }
            }
        }
    }

    // Borderless windows and non-AppBar mode can miss ABN_FULLSCREENAPP.
    pub fn refresh_fullscreen(raw: isize) {
        use windows::Win32::Graphics::Gdi::{ClientToScreen, GetMonitorInfoW, MONITORINFO};
        use windows::Win32::UI::WindowsAndMessaging::{
            GetClientRect, GetDesktopWindow, GetShellWindow, IsIconic, IsWindowVisible,
        };
        let hwnd = HWND(raw as *mut _);
        unsafe {
            let fg = GetForegroundWindow();
            if fg.0.is_null() {
                return;
            }
            if !same_monitor(hwnd, fg)
                || fg == GetDesktopWindow()
                || fg == GetShellWindow()
                || IsIconic(fg).as_bool()
                || !IsWindowVisible(fg).as_bool()
            {
                set_covered(hwnd, false);
                return;
            }
            let mut info = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            let mut client = Default::default();
            let mut origin = POINT::default();
            let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
            if !GetMonitorInfoW(monitor, &mut info).as_bool()
                || GetClientRect(fg, &mut client).is_err()
                || !ClientToScreen(fg, &mut origin).as_bool()
            {
                return;
            }
            let m = info.rcMonitor;
            set_covered(
                hwnd,
                crate::window_layout::covers_monitor(
                    [
                        origin.x,
                        origin.y,
                        origin.x + client.right,
                        origin.y + client.bottom,
                    ],
                    [m.left, m.top, m.right, m.bottom],
                ),
            );
        }
    }

    pub fn is_fullscreen_covered() -> bool {
        IS_COVERED_BY_FULLSCREEN.load(Ordering::SeqCst)
    }

    pub fn set_tray_culture(culture: &str) {
        if let Ok(mut lock) = TRAY_CULTURE.write() {
            *lock = culture.to_string();
        }
    }

    pub fn get_tray_culture() -> String {
        TRAY_CULTURE
            .read()
            .map(|g| g.clone())
            .unwrap_or_else(|_| "en-US".to_string())
    }

    pub struct TrayIcon {
        hwnd: HWND,
        is_added: bool,
        subclassed: bool,
    }

    impl TrayIcon {
        pub fn new(hwnd_raw: isize) -> Self {
            Self {
                hwnd: HWND(hwnd_raw as *mut _),
                is_added: false,
                subclassed: false,
            }
        }

        unsafe fn load_app_icon() -> HICON {
            unsafe {
                if let Ok(hinst) = GetModuleHandleW(None) {
                    if !hinst.0.is_null() {
                        let cx = GetSystemMetrics(SM_CXSMICON);
                        let cy = GetSystemMetrics(SM_CYSMICON);
                        if let Ok(handle) = LoadImageW(
                            Some(HINSTANCE(hinst.0)),
                            PCWSTR(1 as *const u16),
                            IMAGE_ICON,
                            cx,
                            cy,
                            LR_DEFAULTCOLOR | LR_SHARED,
                        ) {
                            if !handle.0.is_null() {
                                return HICON(handle.0);
                            }
                        }
                    }
                }
                LoadIconW(None, IDI_APPLICATION).unwrap_or_default()
            }
        }

        pub fn init(&mut self, show_icon: bool) -> bool {
            if self.hwnd.0.is_null() {
                return false;
            }

            unsafe {
                if show_icon {
                    let icon = Self::load_app_icon();
                    let mut tip = [0u16; 128];
                    let title = "ZenithBar - Hardware Diagnostics\0"
                        .encode_utf16()
                        .collect::<Vec<u16>>();
                    for (i, c) in title.iter().take(127).enumerate() {
                        tip[i] = *c;
                    }

                    let mut nid = NOTIFYICONDATAW {
                        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
                        hWnd: self.hwnd,
                        uID: 1,
                        uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
                        uCallbackMessage: WM_TRAYICON,
                        hIcon: icon,
                        szTip: tip,
                        ..Default::default()
                    };

                    let res = Shell_NotifyIconW(NIM_ADD, &mut nid).as_bool();
                    self.is_added = res;
                }

                // Instala subclass mesmo se o Explorer ainda estiver subindo no boot,
                // garantindo bloqueio de barra não-cliente e re-registro em TaskbarCreated.
                let taskbar_msg = RegisterWindowMessageW(w!("TaskbarCreated"));
                TASKBAR_CREATED_MSG.store(taskbar_msg, Ordering::SeqCst);
                if SetWindowSubclass(
                    self.hwnd,
                    Some(tray_subclass_proc),
                    TRAY_SUBCLASS_ID,
                    usize::from(show_icon),
                )
                .as_bool()
                {
                    self.subclassed = true;
                }

                if show_icon {
                    // Register Global Hotkeys: Ctrl + Shift + S / E / M / R
                    let _ = RegisterHotKey(self.hwnd, HOTKEY_TOGGLE_ID, 0x0006, 0x53);
                    let _ = RegisterHotKey(self.hwnd, HOTKEY_EDGE_ID, 0x0006, 0x45);
                    // MOD_NOREPEAT keeps a held key from reopening the confirmation.
                    let _ = RegisterHotKey(self.hwnd, HOTKEY_APPBAR_ID, 0x4006, 0x52);
                    let _ = RegisterHotKey(self.hwnd, HOTKEY_SCREEN_ID, 0x0006, 0x4D);
                }

                self.is_added || self.subclassed
            }
        }

        pub fn poll_events(&self) -> TrayEvents {
            TrayEvents {
                toggle_appbar: SHOULD_TOGGLE_APPBAR.swap(false, Ordering::SeqCst),
                toggle_vis: SHOULD_TOGGLE_VISIBILITY.swap(false, Ordering::SeqCst),
                open_settings: SHOULD_OPEN_SETTINGS.swap(false, Ordering::SeqCst),
                toggle_side: SHOULD_TOGGLE_SIDE.swap(false, Ordering::SeqCst),
                cycle_screen: SHOULD_CYCLE_SCREEN.swap(false, Ordering::SeqCst),
                reload_sensors: SHOULD_RELOAD_SENSORS.swap(false, Ordering::SeqCst),
                update_pos: SHOULD_UPDATE_POS.swap(false, Ordering::SeqCst),
                show_window: SHOULD_SHOW_WINDOW.swap(false, Ordering::SeqCst),
                display_changed: SHOULD_REFRESH_DISPLAYS.swap(false, Ordering::SeqCst),
                reapply_backdrop: SHOULD_REAPPLY_BACKDROP.swap(false, Ordering::SeqCst),
                exit: SHOULD_EXIT.swap(false, Ordering::SeqCst),
            }
        }

        #[allow(dead_code)]
        pub fn remove(&mut self) {
            if !self.hwnd.0.is_null() {
                unsafe {
                    if self.is_added || self.subclassed {
                        for id in [
                            HOTKEY_TOGGLE_ID,
                            HOTKEY_EDGE_ID,
                            HOTKEY_SCREEN_ID,
                            HOTKEY_APPBAR_ID,
                        ] {
                            let _ = UnregisterHotKey(self.hwnd, id);
                        }
                    }
                    if self.is_added {
                        let mut nid = NOTIFYICONDATAW {
                            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
                            hWnd: self.hwnd,
                            uID: 1,
                            ..Default::default()
                        };
                        let _ = Shell_NotifyIconW(NIM_DELETE, &mut nid);
                    }
                    if self.subclassed {
                        let _ = RemoveWindowSubclass(
                            self.hwnd,
                            Some(tray_subclass_proc),
                            TRAY_SUBCLASS_ID,
                        );
                    }
                }
                self.is_added = false;
                self.subclassed = false;
            }
        }
    }

    // Run separately with --ignored --test-threads=1 on an interactive Windows desktop.
    #[test]
    #[ignore = "opens a window and temporarily reserves desktop space"]
    fn windows_desktop_smoke() {
        use slint::ComponentHandle;
        use slint::winit_030::winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
        use windows::Win32::UI::WindowsAndMessaging::IsWindowVisible;

        let ui = crate::AppWindow::new().unwrap();
        ui.show().unwrap();
        // Let Winit create the native window and render the first frame.
        slint::Timer::single_shot(std::time::Duration::from_millis(800), || {
            slint::quit_event_loop().unwrap();
        });
        slint::run_event_loop().unwrap();

        // Use this test's window even if another ZenithBar instance is running.
        use slint::winit_030::WinitWindowAccessor;
        let raw = ui
            .window()
            .with_winit_window(|window| {
                let RawWindowHandle::Win32(native) = window.window_handle().unwrap().as_raw()
                else {
                    panic!("expected a Win32 window");
                };
                native.hwnd.get()
            })
            .expect("expected a mapped Winit window");
        let hwnd = HWND(raw as *mut _);
        let monitor = crate::list_monitors()
            .into_iter()
            .next()
            .expect("no monitor");
        let mut bar = crate::AppBarManager::new(
            raw,
            crate::DockEdge::Left,
            220,
            monitor.clone(),
            true,
            false,
        );
        assert!(bar.register());
        assert!(bar.register(), "re-registering must be idempotent");
        let mut area = monitor.clone();
        crate::monitor::win32::refresh_monitor_work_area(&mut area);
        let reserved = area.work_left;
        assert!(reserved > monitor.work_left);
        bar.unregister();
        bar.hide_window();
        crate::monitor::win32::refresh_monitor_work_area(&mut area);
        assert_eq!(area.work_left, monitor.work_left);
        bar.show_window();
        assert!(bar.register());
        crate::monitor::win32::refresh_monitor_work_area(&mut area);
        assert_eq!(area.work_left, reserved);
        let report = crate::dwm::win32::apply_fluent_effects(raw, "mica", true, false);
        assert_eq!(report.failure_summary(), None);
        let mut tray = TrayIcon::new(raw);
        assert!(tray.init(true) && tray.is_added && tray.subclassed);

        assert!(unsafe { IsWindowVisible(hwnd) }.as_bool());
        let frame = ui.window().take_snapshot().unwrap();
        assert!(frame.as_slice().windows(2).any(|pair| pair[0] != pair[1]));
        // Simulate loss of this window's reservation without restarting Explorer.
        use windows::Win32::UI::Shell::{ABM_REMOVE, APPBARDATA, SHAppBarMessage};
        use windows::Win32::UI::WindowsAndMessaging::{
            GetWindowLongPtrW, SendMessageW, WS_EX_TOPMOST,
        };
        let mut data = APPBARDATA {
            cbSize: std::mem::size_of::<APPBARDATA>() as u32,
            hWnd: hwnd,
            ..Default::default()
        };
        unsafe {
            SHAppBarMessage(ABM_REMOVE, &mut data);
            SendMessageW(hwnd, TASKBAR_CREATED_MSG.load(Ordering::SeqCst), None, None);
        }
        let events = tray.poll_events();
        assert!(
            events.display_changed,
            "Explorer restart must trigger AppBar registration"
        );
        bar.set_monitor(monitor.clone());
        let mut current = monitor.clone();
        crate::monitor::win32::refresh_monitor_work_area(&mut current);
        assert!(
            current.work_left > monitor.work_left,
            "missing desktop reservation"
        );

        unsafe {
            SendMessageW(
                hwnd,
                WM_HOTKEY,
                Some(WPARAM(HOTKEY_APPBAR_ID as usize)),
                None,
            );
        }
        assert!(tray.poll_events().toggle_appbar);
        assert!(!tray.poll_events().toggle_appbar);
        bar.toggle_reservation(|| false);
        crate::monitor::win32::refresh_monitor_work_area(&mut current);
        assert_eq!(current.work_left, reserved);
        bar.toggle_reservation(|| true);
        bar.ensure_registered();
        crate::monitor::win32::refresh_monitor_work_area(&mut current);
        assert_eq!(current.work_left, monitor.work_left);
        bar.toggle_reservation(|| panic!("restoring space must not require confirmation"));
        crate::monitor::win32::refresh_monitor_work_area(&mut current);
        assert_eq!(current.work_left, reserved);

        let topmost =
            || unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST.0 != 0 };
        IS_COVERED_BY_FULLSCREEN.store(true, Ordering::SeqCst);
        bar.update_position();
        assert!(!topmost());
        IS_COVERED_BY_FULLSCREEN.store(false, Ordering::SeqCst);
        bar.update_position();
        assert!(topmost());

        bar.hide_window();
        bar.update_position();
        assert!(!unsafe { IsWindowVisible(hwnd) }.as_bool());
        bar.show_window();
        assert!(unsafe { IsWindowVisible(hwnd) }.as_bool());
        tray.remove();
        bar.unregister();
        ui.hide().unwrap();
    }

    impl Drop for TrayIcon {
        fn drop(&mut self) {
            self.remove();
        }
    }

    unsafe extern "system" fn tray_subclass_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
        _uid_subclass: usize,
        show_icon: usize,
    ) -> LRESULT {
        match resolve_frameless_message_action(msg, wparam.0) {
            FramelessMessageAction::Return(res) => return LRESULT(res),
            FramelessMessageAction::SanitizeStyle => {
                if lparam.0 != 0 {
                    let style_struct = unsafe { &mut *(lparam.0 as *mut STYLESTRUCT) };
                    let kind = wparam.0 as i32;
                    if kind == GWL_STYLE.0 {
                        style_struct.styleNew =
                            crate::appbar::sanitize_frameless_style(style_struct.styleNew, false);
                    } else if kind == GWL_EXSTYLE.0 {
                        style_struct.styleNew =
                            crate::appbar::sanitize_frameless_exstyle(style_struct.styleNew, None);
                    }
                }
            }
            FramelessMessageAction::PassThrough => {}
        }

        if msg == WM_HOTKEY {
            match wparam.0 as i32 {
                HOTKEY_APPBAR_ID => SHOULD_TOGGLE_APPBAR.store(true, Ordering::SeqCst),
                HOTKEY_TOGGLE_ID => SHOULD_TOGGLE_VISIBILITY.store(true, Ordering::SeqCst),
                HOTKEY_EDGE_ID => SHOULD_TOGGLE_SIDE.store(true, Ordering::SeqCst),
                HOTKEY_SCREEN_ID => SHOULD_CYCLE_SCREEN.store(true, Ordering::SeqCst),
                _ => {}
            }
            return LRESULT(0);
        }

        if msg == WM_SHOW_EXISTING_INSTANCE {
            SHOULD_SHOW_WINDOW.store(true, Ordering::SeqCst);
            return LRESULT(0);
        }

        if msg == WM_DISPLAYCHANGE {
            SHOULD_REFRESH_DISPLAYS.store(true, Ordering::SeqCst);
            SHOULD_REAPPLY_BACKDROP.store(true, Ordering::SeqCst);
        }

        let taskbar_created = TASKBAR_CREATED_MSG.load(Ordering::SeqCst);
        if is_backdrop_reapply_message(msg, taskbar_created) {
            SHOULD_REAPPLY_BACKDROP.store(true, Ordering::SeqCst);
            if taskbar_created != 0 && msg == taskbar_created {
                // Explorer lost the AppBar registration. set_monitor re-registers
                // active bars after refreshing the work area.
                SHOULD_REFRESH_DISPLAYS.store(true, Ordering::SeqCst);
                if show_icon == 0 {
                    return unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) };
                }
                unsafe {
                    let icon = TrayIcon::load_app_icon();
                    let mut tip = [0u16; 128];
                    let title = "ZenithBar - Hardware Diagnostics\0"
                        .encode_utf16()
                        .collect::<Vec<u16>>();
                    for (i, c) in title.iter().take(127).enumerate() {
                        tip[i] = *c;
                    }
                    let mut nid = NOTIFYICONDATAW {
                        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
                        hWnd: hwnd,
                        uID: 1,
                        uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
                        uCallbackMessage: WM_TRAYICON,
                        hIcon: icon,
                        szTip: tip,
                        ..Default::default()
                    };
                    let _ = Shell_NotifyIconW(NIM_ADD, &mut nid);
                }
            }
        }

        if msg == WM_APPBAR_CALLBACK {
            match wparam.0 {
                ABN_FULLSCREENAPP => {
                    let fg = unsafe { GetForegroundWindow() };
                    set_covered(hwnd, lparam.0 != 0 && same_monitor(hwnd, fg));
                    return LRESULT(0);
                }
                ABN_POSCHANGED => {
                    SHOULD_UPDATE_POS.store(true, Ordering::SeqCst);
                    return LRESULT(0);
                }
                _ => {}
            }
        }

        if msg == WM_TRAYICON {
            let event = lparam.0 as u32;
            match event {
                WM_RBUTTONUP => {
                    unsafe {
                        show_tray_menu(hwnd);
                    }
                    return LRESULT(0);
                }
                WM_LBUTTONDBLCLK => {
                    SHOULD_OPEN_SETTINGS.store(true, Ordering::SeqCst);
                    return LRESULT(0);
                }
                WM_LBUTTONUP => {
                    SHOULD_TOGGLE_VISIBILITY.store(true, Ordering::SeqCst);
                    return LRESULT(0);
                }
                _ => {}
            }
        }
        unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
    }

    fn to_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    unsafe fn show_tray_menu(hwnd: HWND) {
        unsafe {
            let hmenu = match CreatePopupMenu() {
                Ok(m) => m,
                Err(_) => return,
            };

            let culture = get_tray_culture();
            let s = crate::i18n::load_locale(if culture.is_empty() {
                "en-US"
            } else {
                &culture
            });

            let w_toggle = to_wide(&s.tray_toggle);
            let w_settings = to_wide(&s.tray_settings);
            let w_side = to_wide(&s.tray_toggle_edge);
            let w_screen = to_wide(&s.tray_cycle_monitor);
            let w_reload = to_wide(&s.tray_reload_sensors);
            let w_github = to_wide(&s.tray_github);
            let w_exit = to_wide(&s.tray_exit);

            let _ = AppendMenuW(
                hmenu,
                MF_STRING,
                ID_TOGGLE_VISIBILITY,
                windows::core::PCWSTR(w_toggle.as_ptr()),
            );
            let _ = AppendMenuW(
                hmenu,
                MF_STRING,
                ID_SETTINGS,
                windows::core::PCWSTR(w_settings.as_ptr()),
            );
            let _ = AppendMenuW(
                hmenu,
                MF_STRING,
                ID_TOGGLE_SIDE,
                windows::core::PCWSTR(w_side.as_ptr()),
            );
            let _ = AppendMenuW(
                hmenu,
                MF_STRING,
                ID_CYCLE_SCREEN,
                windows::core::PCWSTR(w_screen.as_ptr()),
            );
            let _ = AppendMenuW(
                hmenu,
                MF_STRING,
                ID_RELOAD_SENSORS,
                windows::core::PCWSTR(w_reload.as_ptr()),
            );
            let _ = AppendMenuW(hmenu, MF_SEPARATOR, 0, None);
            let _ = AppendMenuW(
                hmenu,
                MF_STRING,
                ID_GITHUB,
                windows::core::PCWSTR(w_github.as_ptr()),
            );
            let _ = AppendMenuW(hmenu, MF_SEPARATOR, 0, None);
            let _ = AppendMenuW(
                hmenu,
                MF_STRING,
                ID_EXIT,
                windows::core::PCWSTR(w_exit.as_ptr()),
            );

            let mut pt = POINT::default();
            let _ = GetCursorPos(&mut pt);

            let _ = SetForegroundWindow(hwnd);
            let cmd = TrackPopupMenuEx(
                hmenu,
                TPM_RIGHTBUTTON.0 | TPM_BOTTOMALIGN.0 | 0x0100, // TPM_RETURNCMD = 0x0100
                pt.x,
                pt.y,
                hwnd,
                None,
            );
            let _ = DestroyMenu(hmenu);

            match cmd.0 as usize {
                ID_TOGGLE_VISIBILITY => {
                    SHOULD_TOGGLE_VISIBILITY.store(true, Ordering::SeqCst);
                }
                ID_SETTINGS => {
                    SHOULD_OPEN_SETTINGS.store(true, Ordering::SeqCst);
                }
                ID_TOGGLE_SIDE => {
                    SHOULD_TOGGLE_SIDE.store(true, Ordering::SeqCst);
                }
                ID_CYCLE_SCREEN => {
                    SHOULD_CYCLE_SCREEN.store(true, Ordering::SeqCst);
                }
                ID_RELOAD_SENSORS => {
                    SHOULD_RELOAD_SENSORS.store(true, Ordering::SeqCst);
                }
                ID_GITHUB => {
                    use windows::Win32::UI::Shell::ShellExecuteW;
                    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
                    let _ = ShellExecuteW(
                        None,
                        w!("open"),
                        w!("https://github.com/odutra-dev/ZenithBar"),
                        None,
                        None,
                        SW_SHOWNORMAL,
                    );
                }
                ID_EXIT => {
                    SHOULD_EXIT.store(true, Ordering::SeqCst);
                }
                _ => {}
            }
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub mod win32 {
    use super::TrayEvents;
    use ksni::blocking::TrayMethods;
    use ksni::menu::StandardItem;
    use std::path::PathBuf;
    use std::sync::RwLock;
    use std::sync::atomic::{AtomicBool, Ordering};

    pub static SHOULD_TOGGLE_VISIBILITY: AtomicBool = AtomicBool::new(false);
    pub static SHOULD_OPEN_SETTINGS: AtomicBool = AtomicBool::new(false);
    pub static SHOULD_TOGGLE_SIDE: AtomicBool = AtomicBool::new(false);
    pub static SHOULD_CYCLE_SCREEN: AtomicBool = AtomicBool::new(false);
    pub static SHOULD_RELOAD_SENSORS: AtomicBool = AtomicBool::new(false);
    pub static SHOULD_UPDATE_POS: AtomicBool = AtomicBool::new(false);
    pub static SHOULD_SHOW_WINDOW: AtomicBool = AtomicBool::new(false);
    pub static SHOULD_EXIT: AtomicBool = AtomicBool::new(false);

    static TRAY_CULTURE: RwLock<String> = RwLock::new(String::new());

    pub fn set_always_top_state(_always_top: bool) {}

    pub fn is_fullscreen_covered() -> bool {
        false
    }

    pub fn set_tray_culture(culture: &str) {
        if let Ok(mut lock) = TRAY_CULTURE.write() {
            *lock = culture.to_string();
        }
    }

    pub fn get_tray_culture() -> String {
        TRAY_CULTURE
            .read()
            .map(|g| g.clone())
            .unwrap_or_else(|_| "en-US".to_string())
    }

    fn ensure_tray_icon_theme_dir() -> String {
        const ICON_BYTES: &[u8] = include_bytes!("../assets/icon.png");
        let base_dir = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
            .unwrap_or_else(|| std::env::temp_dir().join("zenithbar-share"));
        let icon_dir = base_dir.join("icons/hicolor/512x512/apps");
        let icon_file = icon_dir.join("zenithbar.png");
        if !icon_file.exists() {
            let _ = std::fs::create_dir_all(&icon_dir);
            let _ = std::fs::write(&icon_file, ICON_BYTES);
        }
        base_dir.join("icons").to_string_lossy().to_string()
    }

    struct ZenithLinuxTray {
        icon_theme_path: String,
    }

    impl ksni::Tray for ZenithLinuxTray {
        fn id(&self) -> String {
            "zenithbar".to_string()
        }

        fn title(&self) -> String {
            "ZenithBar".to_string()
        }

        fn icon_name(&self) -> String {
            "zenithbar".to_string()
        }

        fn icon_theme_path(&self) -> String {
            self.icon_theme_path.clone()
        }

        fn activate(&mut self, _x: i32, _y: i32) {
            SHOULD_TOGGLE_VISIBILITY.store(true, Ordering::SeqCst);
        }

        fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
            let culture = get_tray_culture();
            let s = crate::i18n::load_locale(if culture.is_empty() {
                "en-US"
            } else {
                &culture
            });

            vec![
                StandardItem {
                    label: s.tray_toggle,
                    activate: Box::new(|_| {
                        SHOULD_TOGGLE_VISIBILITY.store(true, Ordering::SeqCst);
                    }),
                    ..Default::default()
                }
                .into(),
                StandardItem {
                    label: s.tray_settings,
                    activate: Box::new(|_| {
                        SHOULD_OPEN_SETTINGS.store(true, Ordering::SeqCst);
                    }),
                    ..Default::default()
                }
                .into(),
                StandardItem {
                    label: s.tray_toggle_edge,
                    activate: Box::new(|_| {
                        SHOULD_TOGGLE_SIDE.store(true, Ordering::SeqCst);
                    }),
                    ..Default::default()
                }
                .into(),
                StandardItem {
                    label: s.tray_cycle_monitor,
                    activate: Box::new(|_| {
                        SHOULD_CYCLE_SCREEN.store(true, Ordering::SeqCst);
                    }),
                    ..Default::default()
                }
                .into(),
                StandardItem {
                    label: s.tray_reload_sensors,
                    activate: Box::new(|_| {
                        SHOULD_RELOAD_SENSORS.store(true, Ordering::SeqCst);
                    }),
                    ..Default::default()
                }
                .into(),
                ksni::MenuItem::Separator,
                StandardItem {
                    label: s.tray_github,
                    activate: Box::new(|_| {
                        let _ = std::process::Command::new("xdg-open")
                            .arg("https://github.com/odutra-dev/ZenithBar")
                            .spawn();
                    }),
                    ..Default::default()
                }
                .into(),
                ksni::MenuItem::Separator,
                StandardItem {
                    label: s.tray_exit,
                    activate: Box::new(|_| {
                        SHOULD_EXIT.store(true, Ordering::SeqCst);
                    }),
                    ..Default::default()
                }
                .into(),
            ]
        }
    }

    pub struct TrayIcon {
        handle: Option<ksni::blocking::Handle<ZenithLinuxTray>>,
    }

    impl TrayIcon {
        pub fn new(_hwnd_raw: isize) -> Self {
            Self { handle: None }
        }

        pub fn init(&mut self) -> bool {
            if self.handle.is_some() {
                return true;
            }
            let tray = ZenithLinuxTray {
                icon_theme_path: ensure_tray_icon_theme_dir(),
            };
            match tray.assume_sni_available(true).spawn() {
                Ok(handle) => {
                    self.handle = Some(handle);
                    crate::log_msg("[Linux Tray] StatusNotifierItem inicializado com sucesso.");
                    true
                }
                Err(err) => {
                    crate::log_msg(&format!(
                        "[Linux Tray] Aviso: falha ao iniciar StatusNotifierItem: {:?}",
                        err
                    ));
                    false
                }
            }
        }

        pub fn poll_events(&self) -> TrayEvents {
            TrayEvents {
                toggle_vis: SHOULD_TOGGLE_VISIBILITY.swap(false, Ordering::SeqCst),
                open_settings: SHOULD_OPEN_SETTINGS.swap(false, Ordering::SeqCst),
                toggle_side: SHOULD_TOGGLE_SIDE.swap(false, Ordering::SeqCst),
                cycle_screen: SHOULD_CYCLE_SCREEN.swap(false, Ordering::SeqCst),
                reload_sensors: SHOULD_RELOAD_SENSORS.swap(false, Ordering::SeqCst),
                update_pos: SHOULD_UPDATE_POS.swap(false, Ordering::SeqCst),
                show_window: SHOULD_SHOW_WINDOW.swap(false, Ordering::SeqCst),
                display_changed: false,
                reapply_backdrop: false,
                exit: SHOULD_EXIT.swap(false, Ordering::SeqCst),
            }
        }

        #[allow(dead_code)]
        pub fn remove(&mut self) {
            if let Some(handle) = self.handle.take() {
                handle.shutdown();
                crate::log_msg("[Linux Tray] StatusNotifierItem encerrado.");
            }
        }
    }

    impl Drop for TrayIcon {
        fn drop(&mut self) {
            self.remove();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        FramelessMessageAction, is_backdrop_reapply_message, resolve_frameless_message_action,
        should_demote_for_fullscreen,
    };

    #[test]
    fn fullscreen_demotes_only_when_same_monitor_and_valid_handles() {
        assert!(should_demote_for_fullscreen(true, 100, 100));
        assert!(!should_demote_for_fullscreen(true, 100, 200));
        assert!(!should_demote_for_fullscreen(false, 100, 100));
        assert!(!should_demote_for_fullscreen(true, 0, 100));
        assert!(!should_demote_for_fullscreen(true, 100, 0));
    }

    #[test]
    fn backdrop_reapply_messages_match_dwm_theme_setting_and_taskbar_created() {
        const TASKBAR_MSG: u32 = 0xC123;
        assert!(is_backdrop_reapply_message(0x031E, TASKBAR_MSG)); // WM_DWMCOMPOSITIONCHANGED
        assert!(is_backdrop_reapply_message(0x031A, TASKBAR_MSG)); // WM_THEMECHANGED
        assert!(is_backdrop_reapply_message(0x001A, TASKBAR_MSG)); // WM_SETTINGCHANGE
        assert!(is_backdrop_reapply_message(0x0320, TASKBAR_MSG)); // WM_DWMCOLORIZATIONCOLORCHANGED
        assert!(is_backdrop_reapply_message(TASKBAR_MSG, TASKBAR_MSG));
        assert!(!is_backdrop_reapply_message(0, 0));
        assert!(!is_backdrop_reapply_message(0x000F, TASKBAR_MSG)); // WM_PAINT
    }

    #[test]
    fn frameless_message_action_suppresses_non_client_chrome_and_erase_flicker() {
        // WM_NCCALCSIZE removes non-client titlebar height
        assert_eq!(
            resolve_frameless_message_action(0x0083, 1),
            FramelessMessageAction::Return(0)
        );
        assert_eq!(
            resolve_frameless_message_action(0x0083, 0),
            FramelessMessageAction::Return(0)
        );
        // WM_NCPAINT prevents DefWindowProc from drawing classic white titlebar
        assert_eq!(
            resolve_frameless_message_action(0x0085, 0),
            FramelessMessageAction::Return(0)
        );
        // WM_NCACTIVATE allows focus transition without painting classic caption
        assert_eq!(
            resolve_frameless_message_action(0x0086, 1),
            FramelessMessageAction::Return(1)
        );
        // WM_ERASEBKGND prevents white GDI background flash on screen updates
        assert_eq!(
            resolve_frameless_message_action(0x0014, 0),
            FramelessMessageAction::Return(1)
        );
        // WM_STYLECHANGING strips WS_CAPTION/WS_THICKFRAME before Windows applies them
        assert_eq!(
            resolve_frameless_message_action(0x007C, 0),
            FramelessMessageAction::SanitizeStyle
        );
        // Normal paint / mouse messages pass through untouched
        assert_eq!(
            resolve_frameless_message_action(0x000F, 0),
            FramelessMessageAction::PassThrough
        );
    }
}
