use std::ffi::c_void;
use std::sync::{Mutex, OnceLock};

#[derive(Debug, Clone, Copy, Default)]
pub struct VideoViewport {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub visible: bool,
    pub fullscreen: bool,
}

#[cfg(windows)]
mod win {
    use super::*;
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
    use windows_sys::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND, DWMWCP_ROUND,
    };
    use windows_sys::Win32::Graphics::Gdi::{ClientToScreen, CreateSolidBrush};
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CallWindowProcW, CreateWindowExW, DefWindowProcW, IsIconic, IsWindowVisible, LoadCursorW,
        RegisterClassExW, SetWindowLongPtrW, SetWindowPos, ShowWindow, GWLP_WNDPROC, IDC_ARROW,
        SWP_NOACTIVATE, SWP_SHOWWINDOW, SW_HIDE, WM_ACTIVATE, WM_DESTROY, WM_MOVE,
        WM_SHOWWINDOW, WM_SIZE, WM_WINDOWPOSCHANGED, WNDCLASSEXW, WNDPROC, WS_CLIPCHILDREN,
        WS_CLIPSIBLINGS, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_POPUP,
    };

    struct HostState {
        ui_hwnd: isize,
        video_hwnd: isize,
        orig_wndproc: isize,
        viewport: VideoViewport,
    }

    static HOST_STATE: OnceLock<Mutex<HostState>> = OnceLock::new();

    unsafe extern "system" fn video_wndproc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        DefWindowProcW(hwnd, msg, wparam, lparam)
    }

    unsafe extern "system" fn ui_subclass_wndproc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        let orig: WNDPROC = HOST_STATE.get().and_then(|m| {
            let g = m.lock().ok()?;
            if g.orig_wndproc != 0 {
                Some(std::mem::transmute::<isize, unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT>(g.orig_wndproc))
            } else {
                None
            }
        });

        match msg {
            WM_WINDOWPOSCHANGED | WM_SIZE | WM_MOVE | WM_SHOWWINDOW | WM_ACTIVATE => {
                sync_video_window_internal();
            }
            WM_DESTROY => {
                if let Some(m) = HOST_STATE.get() {
                    if let Ok(g) = m.lock() {
                        if g.video_hwnd != 0 {
                            ShowWindow(g.video_hwnd as HWND, SW_HIDE);
                        }
                    }
                }
            }
            _ => {}
        }

        if orig.is_some() {
            CallWindowProcW(orig, hwnd, msg, wparam, lparam)
        } else {
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
    }

    pub fn init_video_host(ui_hwnd: isize) -> Result<isize, String> {
        if let Some(m) = HOST_STATE.get() {
            let g = m.lock().map_err(|_| "Host mutex poisoned")?;
            return Ok(g.video_hwnd);
        }

        unsafe {
            let hinstance = GetModuleHandleW(std::ptr::null());
            let class_name: Vec<u16> = "VlcAlphineVideoHost\0".encode_utf16().collect();
            let bg_brush = CreateSolidBrush(0x0015100E); // BGR for #0E1015

            let wc = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                style: 0,
                lpfnWndProc: Some(video_wndproc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: hinstance,
                hIcon: std::ptr::null_mut(),
                hCursor: LoadCursorW(std::ptr::null_mut(), IDC_ARROW),
                hbrBackground: bg_brush,
                lpszMenuName: std::ptr::null(),
                lpszClassName: class_name.as_ptr(),
                hIconSm: std::ptr::null_mut(),
            };
            RegisterClassExW(&wc);

            let title: Vec<u16> = "VLC Video Surface\0".encode_utf16().collect();
            let video_hwnd = CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                class_name.as_ptr(),
                title.as_ptr(),
                WS_POPUP | WS_CLIPCHILDREN | WS_CLIPSIBLINGS,
                0,
                0,
                640,
                360,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                hinstance,
                std::ptr::null(),
            );

            if video_hwnd.is_null() {
                return Err("Failed to create native video host HWND".to_string());
            }

            let corner_pref: i32 = DWMWCP_ROUND;
            let _ = DwmSetWindowAttribute(
                ui_hwnd as HWND,
                DWMWA_WINDOW_CORNER_PREFERENCE as u32,
                &corner_pref as *const i32 as *const c_void,
                std::mem::size_of::<i32>() as u32,
            );

            let orig = SetWindowLongPtrW(
                ui_hwnd as HWND,
                GWLP_WNDPROC,
                ui_subclass_wndproc as *const () as isize,
            );

            let _ = HOST_STATE.set(Mutex::new(HostState {
                ui_hwnd,
                video_hwnd: video_hwnd as isize,
                orig_wndproc: orig,
                viewport: VideoViewport::default(),
            }));

            Ok(video_hwnd as isize)
        }
    }

    pub fn update_viewport(viewport: VideoViewport) {
        if let Some(m) = HOST_STATE.get() {
            if let Ok(mut g) = m.lock() {
                g.viewport = viewport;
            }
            unsafe {
                sync_video_window_internal();
            }
        }
    }

    unsafe fn sync_video_window_internal() {
        let Some(m) = HOST_STATE.get() else {
            return;
        };
        let Ok(g) = m.lock() else {
            return;
        };
        let ui = g.ui_hwnd as HWND;
        let vid = g.video_hwnd as HWND;
        let vp = g.viewport;
        drop(g);

        if ui.is_null() || vid.is_null() {
            return;
        }

        let ui_visible = IsWindowVisible(ui) != 0 && IsIconic(ui) == 0;
        if !ui_visible || !vp.visible || vp.width <= 1 || vp.height <= 1 {
            ShowWindow(vid, SW_HIDE);
            return;
        }

        let mut origin = POINT { x: 0, y: 0 };
        ClientToScreen(ui, &mut origin);

        let corner_pref: i32 = if vp.fullscreen {
            DWMWCP_DONOTROUND
        } else {
            DWMWCP_ROUND
        };
        let _ = DwmSetWindowAttribute(
            ui,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            &corner_pref as *const i32 as *const c_void,
            std::mem::size_of::<i32>() as u32,
        );

        SetWindowPos(
            vid,
            ui,
            origin.x + vp.x,
            origin.y + vp.y,
            vp.width,
            vp.height,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
    }

    pub fn hide_video_window() {
        if let Some(m) = HOST_STATE.get() {
            if let Ok(mut g) = m.lock() {
                g.viewport.visible = false;
                let vid = g.video_hwnd as HWND;
                drop(g);
                if !vid.is_null() {
                    unsafe {
                        ShowWindow(vid, SW_HIDE);
                    }
                }
            }
        }
    }
}

#[cfg(windows)]
pub use win::{hide_video_window, init_video_host, update_viewport};

#[cfg(not(windows))]
pub fn init_video_host(_ui_hwnd: isize) -> Result<isize, String> {
    Ok(0)
}

#[cfg(not(windows))]
pub fn update_viewport(_viewport: VideoViewport) {}

#[cfg(not(windows))]
pub fn hide_video_window() {}
