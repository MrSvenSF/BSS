use eframe::egui::*;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows_sys::Win32::{
    Foundation::{HWND, RECT},
    Graphics::Gdi::*,
    UI::WindowsAndMessaging::*,
};

pub const WIDTH: f32 = 394.;
pub const HEIGHT: f32 = 750.;
const GAP: f32 = 14.;
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub panels: Vec<(usize, Rect)>,
    pub width: f32,
}
impl Layout {
    pub fn new(available: f32, open: &[usize]) -> Self {
        let mut width = WIDTH;
        let mut panels = Vec::new();
        if !open.is_empty() {
            let room = available - WIDTH - GAP;
            let stack = open.len() == 2 && room < 674.;
            let w = if stack {
                room
            } else {
                (room + GAP) / open.len() as f32 - GAP
            }
            .min(510.)
            .floor();
            for (index, &id) in open.iter().enumerate() {
                let height = if stack {
                    368.
                } else if id == 0 {
                    HEIGHT
                } else {
                    324.
                };
                let x = WIDTH + GAP + if stack { 0. } else { (w + GAP) * index as f32 };
                let y = if stack { index as f32 * 382. } else { 0. };
                panels.push((id, Rect::from_min_size(pos2(x, y), vec2(w, height))));
                width = x + w;
            }
        }
        Self { panels, width }
    }
}
pub fn handle(frame: &eframe::Frame) -> HWND {
    let RawWindowHandle::Win32(h) = frame.window_handle().unwrap().as_raw() else {
        unreachable!()
    };
    h.hwnd.get() as HWND
}
pub fn work_area(hwnd: HWND) -> RECT {
    // Use this monitor's work area, excluding the taskbar.
    unsafe {
        let mut info: MONITORINFO = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        if GetMonitorInfoW(monitor, &mut info) == 0 {
            return RECT {
                left: 0,
                top: 0,
                right: GetSystemMetrics(SM_CXSCREEN),
                bottom: GetSystemMetrics(SM_CYSCREEN),
            };
        }
        info.rcWork
    }
}
pub fn fit(hwnd: HWND, layout: &Layout, ppp: f32, area: RECT) {
    let px = |n: f32| (n * ppp).round() as i32;
    let w = px(layout.width);
    let h = px(HEIGHT);
    // One native window with a union of rounded panels. Gaps do not capture mouse clicks.
    unsafe {
        let mut r: RECT = std::mem::zeroed();
        if GetWindowRect(hwnd, &mut r) == 0 {
            return;
        }
        let x = r.left.clamp(area.left, (area.right - w).max(area.left));
        let y = r.top.clamp(area.top, (area.bottom - h).max(area.top));
        SetWindowPos(
            hwnd,
            std::ptr::null_mut(),
            x,
            y,
            w,
            h,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
        let region = CreateRoundRectRgn(0, 0, px(WIDTH) + 1, h + 1, px(36.), px(36.));
        if region.is_null() {
            return;
        }
        for (_, panel) in &layout.panels {
            let part = CreateRoundRectRgn(
                px(panel.left()),
                px(panel.top()),
                px(panel.right()) + 1,
                px(panel.bottom()) + 1,
                px(32.),
                px(32.),
            );
            if !part.is_null() {
                CombineRgn(region, region, part, RGN_OR);
                DeleteObject(part);
            }
        }
        // On success Windows owns the region.
        if SetWindowRgn(hwnd, region, 1) == 0 {
            DeleteObject(region);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn panel_sizes() {
        for width in [760., 900., 1040., 1200., 1440., 1920.] {
            for order in [vec![], vec![0], vec![1], vec![0, 1], vec![1, 0]] {
                let l = Layout::new(width, &order);
                assert!(l.width <= width);
                for (i, (_, rect)) in l.panels.iter().enumerate() {
                    assert!(rect.left() > WIDTH && rect.bottom() <= HEIGHT && rect.width() >= 330.);
                    if i == 0 {
                        assert_eq!(rect.top(), 0.)
                    } else {
                        assert!(!rect.intersects(l.panels[0].1))
                    }
                }
            }
        }
    }
}
