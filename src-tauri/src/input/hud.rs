use crate::gesture::Action;
use std::mem::size_of;
use windows::{
    core::{w, HSTRING},
    Win32::{
        Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, WPARAM},
        Graphics::Gdi::*,
        UI::{HiDpi::GetDpiForWindow, WindowsAndMessaging::*},
    },
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Indicator {
    action: Action,
    result: Option<(i32, bool)>,
    pending: bool,
}

impl Indicator {
    pub fn pending(action: Action, value: i32, muted: bool) -> Self {
        Self { action, result: Some((value, muted)), pending: true }
    }

    pub fn confirmed(action: Action, result: Option<(i32, bool)>) -> Self {
        Self { action, result, pending: false }
    }

    fn label(self) -> String {
        let label = if self.action == Action::Volume { "Volume" } else { "Brightness" };
        match self.result {
            None => format!("{label} unavailable"),
            Some((value, muted)) => {
                let muted = if muted { " · Muted" } else { "" };
                let suffix = if self.pending { "…" } else { "" };
                format!("{label}   {value}%{muted}{suffix}")
            }
        }
    }
}

// Use the system's static control colors, including high contrast. A layered
// transparent window passes clicks through without taking focus from the app.
pub(super) struct Hud {
    window: HWND,
    font: HFONT,
    dpi: i32,
    shown: Option<Indicator>,
}

impl Hud {
    pub fn new() -> windows::core::Result<Self> {
        unsafe {
            let window = CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE,
                w!("STATIC"), w!(""), WS_POPUP | WS_BORDER | WINDOW_STYLE(0x201), // SS_CENTER | SS_CENTERIMAGE
                0, 0, 0, 0, HWND::default(), HMENU::default(), HINSTANCE::default(), None,
            )?;
            let hud = Self { window, font: HFONT::default(), dpi: 0, shown: None };
            SetLayeredWindowAttributes(window, COLORREF(0), 255, LWA_ALPHA)?;
            Ok(hud)
        }
    }

    pub fn update(&mut self, next: Option<Indicator>) {
        if self.shown == next { return; }
        self.shown = next;
        unsafe {
            let Some(indicator) = next else {
                let _ = ShowWindow(self.window, SW_HIDE);
                return;
            };
            let active = GetForegroundWindow();
            let monitor = MonitorFromWindow(active, MONITOR_DEFAULTTONEAREST);
            let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
            if !GetMonitorInfoW(monitor, &mut info).as_bool() { return; }
            let area = info.rcWork;
            // Place our window on the destination monitor before measuring its
            // DPI. The foreground process may be unaware of display scaling.
            if self.dpi == 0 || MonitorFromWindow(self.window, MONITOR_DEFAULTTONEAREST) != monitor {
                if SetWindowPos(self.window, HWND_TOPMOST, area.left, area.top, 1, 1,
                    SWP_NOACTIVATE | SWP_HIDEWINDOW).is_err() {
                    self.shown = None;
                    return;
                }
            }
            let dpi = (GetDpiForWindow(self.window) as i32).max(96);
            let scale = |px: i32| px * dpi / 96;
            if self.dpi != dpi {
                let font = CreateFontW(-scale(16), 0, 0, 0, FW_SEMIBOLD.0 as i32, 0, 0, 0,
                    DEFAULT_CHARSET.0.into(), 0, 0, 0, 0, w!("Segoe UI"));
                if !font.is_invalid() {
                    SendMessageW(self.window, WM_SETFONT, WPARAM(font.0 as usize), LPARAM(0));
                    if !self.font.is_invalid() { let _ = DeleteObject(self.font); }
                    self.font = font;
                    self.dpi = dpi;
                }
            }
            let width = scale(246);
            let x = (area.left + area.right - width) / 2;
            let y = area.bottom - scale(82);
            let _ = SetWindowTextW(self.window, &HSTRING::from(indicator.label()));
            let _ = SetWindowPos(self.window, HWND_TOPMOST, x, y, width, scale(46),
                SWP_NOACTIVATE | SWP_SHOWWINDOW);
        }
    }
}

impl Drop for Hud {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.window);
            if !self.font.is_invalid() { let _ = DeleteObject(self.font); }
        }
    }
}
