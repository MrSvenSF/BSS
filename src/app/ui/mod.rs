mod controls;
mod header;
mod panels;
mod stats;
use crate::app::App;
use crate::window::{HEIGHT, WIDTH};
use eframe::egui::*;
const fn rgb(n: u32) -> Color32 {
    Color32::from_rgb((n >> 16) as u8, (n >> 8) as u8, n as u8)
}
const BG: Color32 = rgb(0x0d1117);
const LINE: Color32 = rgb(0x30363d);
const BORDER: Color32 = rgb(0x414d60);
const TEXT: Color32 = rgb(0xe6edf3);
const MUTED: Color32 = rgb(0xa6b3c4);
const BLUE: Color32 = rgb(0x58a6ff);
const SELECTED: Color32 = rgb(0x132b46);
const HOVER: Color32 = rgb(0x212936);
fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}
fn box_at(p: &Painter, r: Rect, radius: u8, fill: Color32, line: Color32) {
    p.rect(
        r,
        radius,
        fill,
        Stroke::new(1_f32, line),
        StrokeKind::Inside,
    );
}
fn font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("strong".into()))
}
fn text(p: &Painter, at: Pos2, s: &str, size: f32, c: Color32) {
    p.text(at, Align2::LEFT_CENTER, s, font(size), c);
}
fn line(p: &Painter, a: Pos2, b: Pos2, width: f32, c: Color32) {
    p.line_segment([a, b], (width, c));
}
fn click(ui: &Ui, key: impl std::hash::Hash, r: Rect) -> Response {
    ui.interact(r, ui.id().with(key), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
}
fn hot(r: &Response) -> bool {
    r.hovered() || r.has_focus()
}
fn close(ui: &Ui, id: usize, at: Pos2) -> bool {
    let p = ui.painter();
    let r = Rect::from_center_size(at, vec2(34., 34.));
    let hit = click(ui, ("close", id), r);
    if hot(&hit) {
        p.rect_filled(r, 7, rgb(0xb62335));
    }
    for y in [-5., 5.] {
        let d = vec2(5., y);
        line(p, at - d, at + d, 1.6, TEXT);
    }
    hit.clicked()
}

impl App {
    pub(super) fn main_panel(&mut self, ui: &Ui) {
        box_at(ui.painter(), rect(0., 0., WIDTH, HEIGHT), 18, BG, BORDER);
        self.title_bar(ui);
        self.stats(ui);
        self.pickers(ui);
        self.switches(ui);
        self.start_button(ui);
        self.footer(ui);
    }
}
