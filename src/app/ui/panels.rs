use super::*;
use crate::model::LISTS;
impl App {
    pub(in crate::app) fn side_panel(&mut self, ui: &Ui, id: usize, bounds: Rect) {
        let p = ui.painter();
        box_at(p, bounds, 16, BG, BORDER);
        let x = bounds.left();
        let y = bounds.top();
        let items = LISTS[id];
        text(
            p,
            pos2(x + 20., y + 29.),
            ["Fields", "Homes"][id],
            19.,
            TEXT,
        );
        let badge = rect(x + 91., y + 19., 29., 21.);
        p.rect_filled(badge, 10, HOVER);
        p.text(
            badge.center(),
            Align2::CENTER_CENTER,
            items.len().to_string(),
            font(12.),
            MUTED,
        );
        if close(ui, id, pos2(bounds.right() - 30., y + 29.)) {
            self.session.toggle_panel(id);
        }
        line(p, pos2(x, y + 58.), pos2(bounds.right(), y + 58.), 1., LINE);
        let split = x + (bounds.width() * 0.46).max(183.);
        line(
            p,
            pos2(split, y + 58.),
            pos2(split, bounds.bottom() - 1.),
            1.,
            LINE,
        );
        let list = Rect::from_min_max(
            pos2(x + 5., y + 64.),
            pos2(split - 5., bounds.bottom() - 6.),
        );
        let max_scroll = (items.len() as f32 * 39. - list.height()).max(0.);
        let offset = &mut self.scroll[id];
        if ui.rect_contains_pointer(list) {
            *offset -= ui.input(|i| i.smooth_scroll_delta.y);
        }
        *offset = offset.clamp(0., max_scroll);
        if max_scroll > 0. {
            let thumb_h = list.height() * list.height() / (list.height() + max_scroll);
            let track = rect(split - 10., list.top(), 10., list.height());
            let thumb = ui.interact(track, Id::new(("scroll", id)), Sense::click_and_drag());
            if let Some(point) = thumb.interact_pointer_pos() {
                *offset = ((point.y - list.top() - thumb_h / 2.) / (list.height() - thumb_h))
                    .clamp(0., 1.)
                    * max_scroll;
            }
            p.rect_filled(
                rect(
                    split - 6.,
                    list.top() + *offset / max_scroll * (list.height() - thumb_h),
                    4.,
                    thumb_h,
                ),
                2,
                BORDER,
            );
        }
        let lp = p.with_clip_rect(list);
        for (i, name) in items.iter().enumerate() {
            let row = rect(
                list.left(),
                list.top() + 39. * i as f32 - *offset,
                list.width() - 6.,
                39.,
            );
            let visible = row.intersect(list);
            if !visible.is_positive() {
                continue;
            }
            let size = if row.width() < 195. { 14. } else { 15. };
            if id == 0 && self.fields[i].is_none() {
                text(
                    &lp,
                    row.left_center() + vec2(9., 0.),
                    name,
                    size,
                    rgb(0x697483),
                );
                continue;
            }
            let hit = click(ui, ("item", id, i), visible);
            if hit.clicked() {
                self.session.settings.selected[id] = i;
            }
            let current = i == self.session.settings.selected[id];
            if current || hot(&hit) {
                lp.rect_filled(row, 8, if current { SELECTED } else { HOVER });
            }
            let ink = if current { rgb(0x79baff) } else { TEXT };
            text(&lp, row.left_center() + vec2(9., 0.), name, size, ink);
            if current {
                let c = row.right_center() - vec2(14., 0.);
                lp.add(Shape::line(
                    vec![c + vec2(-6., 0.), c + vec2(-2., 4.), c + vec2(6., -4.)],
                    (2., ink),
                ));
            }
        }
        self.preview(ui, id, bounds, split);
    }
    fn preview(&self, ui: &Ui, id: usize, bounds: Rect, split: f32) {
        let items = LISTS[id];
        let p = ui.painter();
        let y = bounds.top();
        let width = bounds.right() - split - 30.;
        let selected = self.session.settings.selected[id];
        let texture = if id == 0 {
            let Some(field) = &self.fields[selected] else {
                let label = p.layout("No field images available".into(), font(15.), MUTED, width);
                p.galley(pos2(split + 15., y + 74.), label, MUTED);
                return;
            };
            field
        } else {
            &self.home
        };
        let size = texture.size_vec2();
        let scale = (width / size.x).min((bounds.height() - 124.) / size.y);
        let left = split + 15. + (width - size.x * scale) / 2.;
        let preview = Rect::from_min_size(pos2(left, y + 74.), size * scale);
        Image::from(texture).corner_radius(9).paint_at(ui, preview);
        let caption = items[selected];
        if id == 0 {
            let label = p.layout(caption.into(), font(16.), TEXT, width);
            p.galley(preview.left_bottom() + vec2(0., 12.), label, TEXT);
        } else {
            p.text(
                preview.center_bottom() + vec2(0., 12.),
                Align2::CENTER_TOP,
                caption,
                font(16.),
                TEXT,
            );
        }
    }
}
