use super::*;
impl App {
    pub(super) fn title_bar(&mut self, ui: &Ui) {
        let p = ui.painter();
        let drag = ui.interact(rect(1., 1., 301., 65.), Id::new("grip"), Sense::drag());

        if drag.drag_started() {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag)
        }
        drag.on_hover_cursor(CursorIcon::Grab);
        for x in [22., 30.] {
            for y in [26., 34., 42.] {
                p.circle_filled(pos2(x, y), 2., MUTED);
            }
        }
        for x in [46., 302., 344.] {
            line(p, pos2(x, 21.), pos2(x, 47.), 1., LINE);
        }
        Image::from(&self.icon)
            .corner_radius(7)
            .paint_at(ui, rect(61., 18., 32., 32.));
        text(p, pos2(104., 33.), "BSS", 25., TEXT);
        let mini = click(ui, "minimize", rect(305., 16., 36., 36.)).on_hover_text("Minimize");
        if hot(&mini) {
            p.rect_filled(mini.rect, 7, HOVER);
        }
        line(p, pos2(317., 34.), pos2(329., 34.), 1.6, TEXT);
        if mini.clicked() {
            ui.ctx().send_viewport_cmd(ViewportCommand::Minimized(true))
        }
        if close(ui, 2, pos2(365., 34.)) {
            ui.ctx().send_viewport_cmd(ViewportCommand::Close)
        }
        line(p, pos2(1., 67.), pos2(393., 67.), 1., LINE);
    }
}
