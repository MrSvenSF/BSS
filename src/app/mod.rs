mod resources;
#[cfg(test)]
mod tests;
mod ui;

use crate::model::{Session, Settings};
use crate::window::{fit, handle, work_area, Layout, HEIGHT};
use eframe::egui::*;
pub(crate) use resources::ICON;
use resources::{field_images, texture};
pub(crate) struct App {
    session: Session,
    icon: TextureHandle,
    pollen: TextureHandle,
    honey: TextureHandle,
    home: TextureHandle,
    fields: Vec<Option<TextureHandle>>,
    previous: Option<(Layout, f32)>,
    save_error: bool,
    scroll: [f32; 2],
}
impl App {
    pub(crate) fn new(ctx: &Context) -> Self {
        ctx.options_mut(|opt| opt.zoom_with_keyboard = false);
        resources::install_fonts(ctx);
        let data = std::env::current_exe()
            .ok()
            .and_then(|path| path.parent().map(|dir| dir.join("data")));
        let directory = data.as_ref().map(|dir| dir.join("Fields"));
        let fields = field_images(ctx, directory.as_deref());
        let mut session = if cfg!(feature = "preview") {
            Session {
                panels: vec![0, 1],
                settings: Settings {
                    selected: [12, 2],
                    ..Default::default()
                },
                ..Default::default()
            }
        } else {
            Session {
                settings: Settings::load(),
                ..Default::default()
            }
        };
        if fields[session.settings.selected[0]].is_none() {
            session.settings.selected[0] =
                fields.iter().position(Option::is_some).unwrap_or_default();
        }
        Self {
            fields,
            home: resources::home_image(ctx, data.as_deref()),
            session,
            icon: texture(ctx, "BSS", ICON),
            pollen: texture(ctx, "Pollen", include_bytes!("../../assets/bluete.png")),
            honey: texture(ctx, "Honey", include_bytes!("../../assets/honey.png")),
            previous: None,
            save_error: false,
            scroll: [0.; 2],
        }
    }
    fn show(&mut self, ctx: &Context, layout: &Layout) {
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.session.panels.pop();
        }
        if ctx.input(|i| {
            i.events.iter().any(|e| {
                matches!(
                    e,
                    Event::Key {
                        key: Key::F6,
                        pressed: true,
                        repeat: false,
                        ..
                    }
                )
            })
        }) {
            self.session.toggle_run();
        }
        CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
            self.main_panel(ui);
            for &(id, bounds) in &layout.panels {
                if self.session.panels.contains(&id) {
                    self.side_panel(ui, id, bounds)
                }
            }
        });
    }
}
impl eframe::App for App {
    fn update(&mut self, ctx: &Context, frame: &mut eframe::Frame) {
        let hwnd = handle(frame);
        let area = work_area(hwnd);
        let dpi = ctx.native_pixels_per_point().unwrap_or(1.);
        let width = (area.right - area.left) as f32;
        let height = (area.bottom - area.top) as f32;
        let scale = dpi.min((height - 12.) / HEIGHT).min((width - 12.) / 760.);
        let zoom = scale / dpi;
        if (ctx.zoom_factor() - zoom).abs() > 0.001 {
            ctx.set_zoom_factor(zoom)
        }
        let layout = Layout::new((width - 12.) / scale, &self.session.panels);
        if self.previous.as_ref() != Some(&(layout.clone(), scale)) {
            fit(hwnd, &layout, scale, area);
            self.previous = Some((layout.clone(), scale));
            ctx.request_repaint();
        }
        let settings = self.session.settings.clone();
        let open = self.session.panels.clone();
        self.show(ctx, &layout);
        if settings != self.session.settings && !cfg!(feature = "preview") {
            self.save_error = self.session.settings.save().is_err();
        }
        if open != self.session.panels || ctx.input(|i| i.pointer.any_click()) {
            ctx.request_repaint()
        }
    }
}
