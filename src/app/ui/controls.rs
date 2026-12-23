use super::*;
use crate::model::{LISTS, STEPS};
impl App {
    pub(super) fn pickers(&mut self, ui: &Ui) {
        let p = ui.painter();
        for (i, (x, w, label)) in [(24., 215., "Field"), (251., 119., "Home")]
            .into_iter()
            .enumerate()
        {
            text(p, pos2(x, 351.), label, 14., MUTED);
            let r = rect(x, 366., w, 44.);
            let hit = click(ui, ("pick", i), r);
            if hit.clicked() {
                self.session.toggle_panel(i)
            }
            let open = self.session.panels.contains(&i);
            let ink = if open { rgb(0x85bfff) } else { TEXT };
            box_at(
                p,
                r,
                8,
                if open {
                    SELECTED
                } else if hot(&hit) {
                    HOVER
                } else {
                    rgb(0x161b22)
                },
                if open || hot(&hit) { BLUE } else { BORDER },
            );
            let selected = self.session.settings.selected[i];
            text(
                p,
                pos2(x + 10., 388.),
                if i == 0 && self.fields[selected].is_none() {
                    "No field available"
                } else {
                    LISTS[i][selected]
                },
                15.,
                ink,
            );
            let c = pos2(x + w - 18., 388.);
            p.add(Shape::line(
                vec![c + vec2(-3., -5.), c + vec2(2., 0.), c + vec2(-3., 5.)],
                (1.8, MUTED),
            ));
        }
    }
    pub(super) fn switches(&mut self, ui: &Ui) {
        let p = ui.painter();
        for (i, label) in STEPS.iter().enumerate() {
            let y = 448. + 46. * i as f32;
            let hit = click(ui, ("switch", i), rect(22., y - 22., 350., 44.));
            if hit.clicked() {
                self.session.toggle_step(i)
            }
            line(p, pos2(24., y - 23.), pos2(370., y - 23.), 1., LINE);
            text(
                p,
                pos2(24., y),
                label,
                16.,
                if hot(&hit) { BLUE } else { TEXT },
            );
            let enabled = self.session.settings.enabled[i];
            let t = ui.ctx().animate_bool(hit.id, enabled);
            p.rect_filled(
                rect(328., y - 12., 42., 24.),
                12,
                if enabled { rgb(0x318cf5) } else { BORDER },
            );
            p.circle_filled(pos2(340. + 18. * t, y), 9., Color32::WHITE);
        }
    }
    pub(super) fn start_button(&mut self, ui: &Ui) {
        let p = ui.painter();
        let r = rect(24., 621., 346., 53.);
        let enabled = self.session.available();
        let hit = click(ui, "start", r);
        if hit.clicked() && enabled {
            self.session.toggle_run()
        }
        let running = self.session.running;
        let fill = match (enabled, running, hot(&hit)) {
            (false, _, _) => LINE,
            (_, true, true) => rgb(0xcf3549),
            (_, true, _) => rgb(0xb62335),
            (_, false, true) => rgb(0x2ea043),
            _ => rgb(0x238636),
        };
        box_at(p, r, 9, fill, fill.gamma_multiply(0.9));
        if running {
            p.rect_filled(rect(161., 641., 13., 13.), 2, Color32::WHITE);
        } else {
            p.add(Shape::convex_polygon(
                vec![pos2(161., 639.), pos2(176., 647.5), pos2(161., 656.)],
                Color32::WHITE,
                Stroke::NONE,
            ));
        }
        text(
            p,
            pos2(185., 647.),
            if running { "Stop" } else { "Start" },
            19.,
            Color32::WHITE,
        );
        box_at(
            p,
            rect(326., 636., 30., 23.),
            5,
            fill,
            Color32::from_white_alpha(110),
        );
        text(p, pos2(333., 647.), "F6", 13., TEXT);
    }
    pub(super) fn footer(&self, ui: &Ui) {
        let p = ui.painter();
        let running = self.session.running;
        line(p, pos2(1., 696.), pos2(393., 696.), 1., LINE);
        p.circle_filled(
            pos2(27., 723.),
            3.6,
            if running { rgb(0x56d577) } else { MUTED },
        );
        text(p, pos2(38., 723.), self.session.status(), 13., TEXT);
        let coords = self
            .session
            .coordinates
            .map(|[x, y, z]| format!("X: {x:.1}   Y: {y:.1}   Z: {z:.1}"))
            .unwrap_or_else(|| "X: —    Y: —    Z: —".into());
        p.text(
            pos2(370., 723.),
            Align2::RIGHT_CENTER,
            coords,
            FontId::monospace(13.),
            MUTED,
        );
        if self.save_error {
            text(p, pos2(38., 739.), "Settings not saved", 11., rgb(0xff8989));
        }
    }
}
