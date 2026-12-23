use super::*;
use crate::model::FIELDS;
fn frame(ctx: &Context, app: &mut App, events: Vec<Event>) -> FullOutput {
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1500., 820.))),
        events,
        ..Default::default()
    };
    let layout = Layout::new(1500., &app.session.panels);
    ctx.run(input, |ctx| app.show(ctx, &layout))
}
fn click(ctx: &Context, app: &mut App, x: f32, y: f32) {
    let pos = pos2(x, y);
    frame(ctx, app, vec![Event::PointerMoved(pos)]);
    for pressed in [true, false] {
        frame(
            ctx,
            app,
            vec![Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            }],
        );
    }
}
#[test]
fn bundled_field_images() {
    let ctx = Context::default();
    let images = field_images(&ctx, None);
    for name in ["Stump Field", "Pine Tree Forest"] {
        let index = FIELDS.iter().position(|v| *v == name).unwrap();
        let size = images[index].as_ref().unwrap().size();
        assert_eq!(size[0] * 9, size[1] * 16);
    }
}

#[test]
fn all_homes_share_the_same_preview() {
    let ctx = Context::default();
    let mut app = App::new(&ctx);
    app.session.panels = vec![1];
    let shared = app.home.id();
    frame(&ctx, &mut app, vec![]);
    for i in 0..crate::model::HOMES.len() {
        click(&ctx, &mut app, 480., 83. + 39. * i as f32);
        assert_eq!(app.session.settings.selected[1], i);
        let output = frame(&ctx, &mut app, vec![]);
        let primitives = ctx.tessellate(output.shapes, output.pixels_per_point);
        assert!(primitives.iter().any(|item| matches!(&item.primitive,
            epaint::Primitive::Mesh(mesh) if mesh.texture_id == shared)));
    }
}

#[test]
fn menu_input() {
    let ctx = Context::default();
    let mut app = App::new(&ctx);
    app.session = Session::default();
    app.fields = field_images(&ctx, None);
    app.fields[16] = None;
    app.session.settings.selected[0] = 9;
    frame(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, 120., 390.);
    click(&ctx, &mut app, 300., 390.);
    assert_eq!(app.session.panels, [0, 1]);
    click(&ctx, &mut app, 480., 703.);
    assert_eq!(app.session.settings.selected[0], 9);
    click(&ctx, &mut app, 480., 550.);
    assert_eq!(app.session.settings.selected[0], 12);
    click(&ctx, &mut app, 480., 432.);
    click(&ctx, &mut app, 980., 280.);
    assert_eq!(app.session.settings.selected, [9, 5]);
    assert_eq!(app.session.panels, [0, 1]);
    click(&ctx, &mut app, 889., 29.);
    assert_eq!(app.session.panels, [1]);
    click(&ctx, &mut app, 300., 390.);
    assert!(app.session.panels.is_empty());
    for i in 0..4 {
        click(&ctx, &mut app, 345., 448. + 46. * i as f32);
    }
    assert!(!app.session.available());
    click(&ctx, &mut app, 345., 448.);
    click(&ctx, &mut app, 200., 647.);
    assert!(app.session.running);
    let f6 = Event::Key {
        key: Key::F6,
        physical_key: Some(Key::F6),
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    frame(&ctx, &mut app, vec![f6]);
    assert_eq!(app.session.status(), "Paused");
}
