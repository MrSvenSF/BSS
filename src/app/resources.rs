use crate::model::FIELDS;
use eframe::egui::*;
pub(crate) const ICON: &[u8] = include_bytes!("../../assets/icon.png");
pub(super) fn texture(ctx: &Context, name: &str, bytes: &[u8]) -> TextureHandle {
    let image = image::load_from_memory(bytes).unwrap().to_rgba8();
    upload(ctx, name, image)
}

fn upload(ctx: &Context, name: &str, image: image::RgbaImage) -> TextureHandle {
    ctx.load_texture(
        name,
        ColorImage::from_rgba_unmultiplied(
            [image.width() as usize, image.height() as usize],
            &image,
        ),
        TextureOptions::LINEAR,
    )
}

const BUNDLED: &[(&str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/fields.rs"));

pub(super) fn home_image(ctx: &Context, data: Option<&std::path::Path>) -> TextureHandle {
    match data.and_then(|dir| image::open(dir.join("homes.png")).ok()) {
        Some(image) => upload(ctx, "Homes", image.into_rgba8()),
        None => texture(ctx, "Homes", include_bytes!("../../data/homes.png")),
    }
}

pub(super) fn field_images(
    ctx: &Context,
    folder: Option<&std::path::Path>,
) -> Vec<Option<TextureHandle>> {
    let folder = folder.filter(|path| path.is_dir());
    FIELDS
        .iter()
        .map(|name| {
            let filename = name.to_ascii_lowercase().replace(' ', "-") + ".png";
            let image = if let Some(dir) = folder {
                image::open(dir.join(filename)).ok()?
            } else {
                let (_, bytes) = BUNDLED.iter().find(|(key, _)| *key == filename)?;
                image::load_from_memory(bytes).ok()?
            };
            Some(upload(ctx, name, image.thumbnail(512, 512).into_rgba8()))
        })
        .collect()
}

pub(super) fn install_fonts(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    if let Some(root) = std::env::var_os("WINDIR") {
        for (file, family) in [
            ("segoeui.ttf", FontFamily::Proportional),
            ("seguisb.ttf", FontFamily::Name("strong".into())),
        ] {
            if let Ok(bytes) = std::fs::read(std::path::Path::new(&root).join("Fonts").join(file)) {
                fonts
                    .font_data
                    .insert(file.into(), FontData::from_owned(bytes).into());
                fonts
                    .families
                    .entry(family)
                    .or_default()
                    .insert(0, file.into());
            }
        }
    }
    let fallback = fonts.families[&FontFamily::Proportional].clone();
    fonts
        .families
        .entry(FontFamily::Name("strong".into()))
        .or_default()
        .extend(fallback);
    ctx.set_fonts(fonts);
}
