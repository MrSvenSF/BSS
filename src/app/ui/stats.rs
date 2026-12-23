use super::*;
use std::f32::consts::TAU;

const CENTER: f32 = WIDTH / 2.;

fn ring(p: &Painter, center: Pos2, percent: u8) {
    // Draw the same 20 segments for the empty track and the filled portion.
    let filled = f32::from(percent) / 5.;
    for segment in 0..20 {
        let start = segment as f32;
        let arc = |end: f32, color| {
            let points = (0..=10)
                .map(|i| {
                    let angle = TAU * (start * 0.05 + 0.002 + i as f32 * end * 0.0046);
                    center + vec2(angle.sin(), -angle.cos()) * 81.
                })
                .collect();
            p.add(Shape::line(points, (12., color)));
        };
        arc(1., rgb(0x303946));
        if filled > start {
            arc((filled - start).min(1.), rgb(0x42a3ff));
        }
    }
}

impl App {
    pub(super) fn stats(&self, ui: &Ui) {
        let p = ui.painter();
        let stats = &self.session.counters;
        let percent = stats.percent();
        let center = pos2(CENTER, 174.);
        ring(p, center, percent);
        Image::from(&self.pollen).paint_at(ui, Rect::from_center_size(center, Vec2::splat(148.)));

        let label = p.layout_no_wrap("Pollen".into(), font(26.), TEXT);
        let value = p.layout_no_wrap(format!("{percent}%"), font(26.), BLUE);
        let left = CENTER - (label.size().x + 8. + value.size().x) / 2.;
        let value_x = left + label.size().x + 8.;
        p.galley(pos2(left, 286. - label.size().y / 2.), label, TEXT);
        p.galley(pos2(value_x, 286. - value.size().y / 2.), value, BLUE);

        let pollen = p.layout_no_wrap(
            format!("{} / {}", stats.pollen, stats.capacity),
            font(14.),
            MUTED,
        );
        let honey = p.layout_no_wrap(stats.honey.to_string(), font(15.), TEXT);
        let left = CENTER - (pollen.size().x + 54. + honey.size().x) / 2.;
        let divider = left + pollen.size().x + 14.;
        p.galley(pos2(left, 319. - pollen.size().y / 2.), pollen, MUTED);
        line(p, pos2(divider, 310.), pos2(divider, 328.), 1., LINE);
        Image::from(&self.honey).paint_at(ui, rect(divider + 14., 309., 18., 20.));
        p.galley(pos2(divider + 40., 319. - honey.size().y / 2.), honey, TEXT);
    }
}
