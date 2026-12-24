use super::Indicator;
use std::mem::size_of;
use windows::{
    core::{w, Result},
    Win32::{
        Foundation::{COLORREF, HANDLE, HWND, POINT, RECT, SIZE},
        Graphics::Gdi::*,
        UI::{Accessibility::{HIGHCONTRASTW, HCF_HIGHCONTRASTON}, WindowsAndMessaging::*},
    },
};

// DIB colors use 0xAARRGGBB. Win32 COLORREF uses 0x00BBGGRR.
fn swap_rgb(rgb: u32) -> u32 { rgb.swap_bytes() >> 8 }

// UpdateLayeredWindow expects premultiplied BGRA. Keep the small symbols
// and type opaque even when the panel below them is translucent.
fn premultiply(rgb: u32, alpha: u32) -> u32 {
    let channel = |shift: u32| ((((rgb >> shift) & 255) * alpha + 127) / 255) << shift;
    alpha << 24 | channel(16) | channel(8) | channel(0)
}

fn composite(background: u32, ink: u32, coverage: u32) -> u32 {
    if coverage == 0 { return background; }
    let channel = |shift: u32| {
        let base = (background >> shift) & 255;
        let color = ((ink | 0xff000000) >> shift) & 255;
        ((base * (255 - coverage) + color * coverage + 127) / 255) << shift
    };
    channel(24) | channel(16) | channel(8) | channel(0)
}

#[derive(Clone, Copy)]
struct Colors {
    surface: u32,
    opacity: u8,
    rim: u32,
    text: u32,
    track: u32,
    fill: u32,
    icon: u32,
}

impl Colors {
    const STANDARD: Self = Self {
        surface: 0x191a1a, opacity: 200, rim: 0x74756e, text: 0xfcfcf8,
        track: 0x494a48, fill: 0xff672b, icon: 0xe5e4de,
    };

    fn current() -> Self {
        let mut mode = HIGHCONTRASTW {
            cbSize: size_of::<HIGHCONTRASTW>() as u32, ..Default::default()
        };
        unsafe {
            if SystemParametersInfoW(SPI_GETHIGHCONTRAST, mode.cbSize,
                Some(std::ptr::addr_of_mut!(mode).cast()), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)).is_ok()
                && mode.dwFlags.0 & HCF_HIGHCONTRASTON.0 != 0 {
                let bg = swap_rgb(GetSysColor(COLOR_WINDOW));
                let fg = swap_rgb(GetSysColor(COLOR_WINDOWTEXT));
                return Self { surface: bg, opacity: 255, rim: fg, text: fg, track: bg, fill: fg, icon: fg };
            }
        }
        Self::STANDARD
    }
}

/// A reusable top-down bitmap. SelectObject keeps the bitmap alive in this
/// private memory DC until it is deselected in Drop.
pub(super) struct Meter {
    pub dpi: i32,
    pub size: SIZE,
    dc: HDC,
    bitmap: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u32,
    label: HFONT,
    symbol: HFONT,
}

impl Meter {
    pub fn new(dpi: i32) -> Option<Self> {
        let px = |v: i32| (v * dpi + 48) / 96;
        let size = SIZE { cx: px(256), cy: px(56) };
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: size.cx, biHeight: -size.cy, biPlanes: 1,
                biBitCount: 32, biCompression: BI_RGB.0, ..Default::default()
            },
            ..Default::default()
        };
        unsafe {
            let mut bits = std::ptr::null_mut();
            let bitmap = CreateDIBSection(HDC::default(), &info, DIB_RGB_COLORS,
                &mut bits, HANDLE::default(), 0).ok()?;
            let dc = CreateCompatibleDC(HDC::default());
            if dc.is_invalid() || bits.is_null() {
                if !dc.is_invalid() { let _ = DeleteDC(dc); }
                let _ = DeleteObject(bitmap);
                return None;
            }
            let old = SelectObject(dc, bitmap);
            if old.is_invalid() {
                let _ = DeleteDC(dc);
                let _ = DeleteObject(bitmap);
                return None;
            }
            let font = |height, weight, face| CreateFontW(-px(height), 0, 0, 0, weight,
                0, 0, 0, DEFAULT_CHARSET.0.into(), 0, 0, ANTIALIASED_QUALITY.0.into(), 0, face);
            let meter = Self {
                dpi, size, dc, old, bitmap, bits: bits.cast(),
                label: font(16, FW_SEMIBOLD.0 as i32, w!("Segoe UI")),
                symbol: font(21, FW_NORMAL.0 as i32, w!("Segoe Fluent Icons")),
            };
            if meter.label.is_invalid() || meter.symbol.is_invalid() { return None; }
            let _ = SetBkMode(dc, TRANSPARENT);
            Some(meter)
        }
    }

    fn text_mask(&self, value: &str, x: i32, right: i32, icon: bool) {
        let mut rect = RECT {
            left: x * self.dpi / 96, right: right * self.dpi / 96, top: 0, bottom: self.size.cy,
        };
        let mut utf16: Vec<_> = value.encode_utf16().collect();
        let align = if icon { DT_CENTER } else { DT_RIGHT };
        unsafe {
            let previous = SelectObject(self.dc, if icon { self.symbol } else { self.label });
            if previous.is_invalid() { return; }
            let _ = SetTextColor(self.dc, COLORREF(0xffffff));
            DrawTextW(self.dc, &mut utf16, &mut rect, DT_SINGLELINE | DT_VCENTER | align);
            SelectObject(self.dc, previous);
        }
    }

    fn paint(&mut self, indicator: Indicator, colors: Colors) {
        let width = self.size.cx as usize;
        let height = self.size.cy as usize;
        let scale = self.dpi as f32 / 96.0;
        // Only this DC uses the DIB. Finish any queued GDI work before
        // directly accessing its pixels, including after drawing text.
        unsafe {
            let _ = GdiFlush();
            std::slice::from_raw_parts_mut(self.bits, width * height).fill(0);
        }
        self.text_mask(indicator.glyph(), 13, 44, true);
        if let Some((value, _)) = indicator.result {
            self.text_mask(&format!("{value}%"), 190, 240, false);
        } else {
            self.text_mask(&indicator.label(), 46, 237, false);
        }
        let pixels = unsafe {
            let _ = GdiFlush();
            std::slice::from_raw_parts_mut(self.bits, width * height)
        };
        // GDI draws an antialiased white mask on black. Its intensity is
        // glyph coverage, independent of the alpha of the surrounding panel.
        let surface = premultiply(colors.surface, u32::from(colors.opacity));
        let icon_end = (45 * self.dpi / 96) as usize;
        let radius = 16.0 * scale;
        for (y, row) in pixels.chunks_exact_mut(width).enumerate() {
            let dy = radius - (y.min(height - 1 - y) as f32 + 0.5);
            for (x, pixel) in row.iter_mut().enumerate() {
                let dx = radius - (x.min(width - 1 - x) as f32 + 0.5);
                if dx > 0.0 || dy > 0.0 {
                    let distance = radius - dx.max(0.0).hypot(dy.max(0.0));
                    if distance < scale {
                        let a = ((distance + 0.5).clamp(0.0, 1.0) * 255.0).round() as u32;
                        *pixel = premultiply(colors.rim, a);
                        continue;
                    }
                }
                let ink = if x < icon_end || indicator.pending { colors.icon } else { colors.text };
                *pixel = composite(surface, ink, *pixel & 255);
            }
        }
        if let Some((value, muted)) = indicator.result {
            let left = (53.0 * scale).round() as usize;
            let right = (185.0 * scale).round() as usize;
            let filled = left + ((right - left) * value.clamp(0, 100) as usize + 50) / 100;
            let half = (3.0 * scale).round() as usize;
            let fill = if muted { colors.icon } else { colors.fill };
            for y in height / 2 - half..height / 2 + half {
                let dy = (y as f32 + 0.5 - (height / 2) as f32).abs();
                for x in left..right {
                    let dx = ((x - left).min(right - 1 - x) as f32 + 0.5).min(half as f32);
                    let inset = half as f32 - (half as f32 - dx).hypot(dy);
                    if inset < 0.0 { continue; }
                    let outline = colors.track == colors.surface && inset < scale;
                    let color = if x < filled || outline { fill } else { colors.track };
                    pixels[y * width + x] = 0xff000000 | color;
                }
            }
        }
    }

    pub fn show(&mut self, window: HWND, position: POINT, indicator: Indicator) -> Result<()> {
        self.paint(indicator, Colors::current());
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        unsafe {
            UpdateLayeredWindow(window, HDC::default(), Some(&position), Some(&self.size),
                self.dc, Some(&POINT::default()), COLORREF(0), Some(&blend), ULW_ALPHA)?;
            SetWindowPos(window, HWND_TOPMOST, 0, 0, 0, 0,
                SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW)
        }
    }
}

impl Drop for Meter {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            let _ = DeleteDC(self.dc);
            let _ = DeleteObject(self.bitmap);
            if !self.label.is_invalid() { let _ = DeleteObject(self.label); }
            if !self.symbol.is_invalid() { let _ = DeleteObject(self.symbol); }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gesture::Action;

    fn pixel(meter: &Meter, x: usize, y: usize) -> u32 {
        let width = meter.size.cx as usize;
        assert!(x < width && y < meter.size.cy as usize);
        // paint() flushed GDI before handing back this in-memory bitmap.
        unsafe { *meter.bits.add(y * width + x) }
    }

    #[test]
    fn only_the_backdrop_is_translucent_and_contrast_mode_is_opaque() {
        let mut colors = Colors::STANDARD;
        let surface = premultiply(colors.surface, u32::from(colors.opacity));
        assert_eq!(surface, 0xc8141414);
        assert_eq!(composite(surface, colors.text, 0), surface);
        assert_eq!(composite(surface, colors.text, 255), 0xfffcfcf8);
        assert_eq!(composite(surface, 0xffffff, 128) >> 24, 228);
        let mut meter = Meter::new(96).expect("in-memory indicator");
        let value = Indicator::pending(Action::Brightness, 50, false);
        for alpha in [200, 255] {
            colors.opacity = alpha;
            meter.paint(value, colors);
            assert_eq!(pixel(&meter, 120, 8) >> 24, u32::from(alpha));
            assert_eq!(pixel(&meter, 64, 28), 0xffff672b);
            assert_eq!(pixel(&meter, 176, 28), 0xff494a48);
            assert_eq!(pixel(&meter, 0, 0), 0);
        }
    }

    #[test]
    fn meter_repaints_levels_mute_and_missing_values_at_two_scales() {
        let colors = Colors {
            surface: 1, opacity: 200, rim: 2, text: 0xffffff, track: 0xff00ff, fill: 4, icon: 5,
        };
        for scale in [1usize, 2] {
            let mut meter = Meter::new(96 * scale as i32).expect("in-memory indicator");
            assert_eq!(meter.size.cx as usize, 256 * scale);
            assert_eq!(meter.size.cy as usize, 56 * scale);
            for (level, muted, left, right) in [
                (100, false, colors.fill, colors.fill),
                (50, false, colors.fill, colors.track),
                (50, true, colors.icon, colors.track),
                (0, false, colors.track, colors.track),
            ] {
                meter.paint(Indicator::confirmed(Action::Volume, Some((level, muted))), colors);
                assert_eq!(pixel(&meter, 0, 0), 0);
                assert_eq!(pixel(&meter, 64 * scale, 28 * scale), 0xff000000 | left);
                assert_eq!(pixel(&meter, 176 * scale, 28 * scale), 0xff000000 | right);
            }
            meter.paint(Indicator::confirmed(Action::Brightness, None), colors);
            assert!((53 * scale..185 * scale).all(|x|
                pixel(&meter, x, 26 * scale) != (0xff000000 | colors.track)));
        }
    }
}
