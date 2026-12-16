//! The icons of ThemeCraft's own window, drawn from the suite's catalog in the default set, and the pictures of the
//! apps. The theme being edited has its own icons, which [`crate::templates`] draws.

use std::sync::OnceLock;

use craft_behavior::IconId;
use craft_i18n::Direction;
use craft_theme::{AppSizes, Appearance, Contrast, Mode, Size, TextSize, ThemeId, builtins};
use craft_ui_contract::primitives::{IconSpec, paint_icon};
use craft_ui_contract::style::{AppIconSets, DataColor, IconPacks, UiTokens};
use egui::{Color32, Context, Id, Painter, Rect, TextureHandle, TextureOptions, pos2};

/// The appearance a template or an icon is resolved in.
pub fn appearance(mode: Mode) -> Appearance {
    Appearance { mode, contrast: Contrast::Standard, size: Size::default(), text_size: TextSize::default(), reduced_motion: false }
}

/// The tokens the window's icons draw with. Only their icon set and stroke are used: every colour is given.
fn tokens() -> Option<&'static UiTokens> {
    static TOKENS: OnceLock<Option<UiTokens>> = OnceLock::new();
    TOKENS
        .get_or_init(|| {
            let theme = builtins().iter().find(|theme| theme.id == ThemeId::suite_default())?;
            Some(UiTokens::of_theme(theme, appearance(Mode::Dark), None, &AppSizes::default(), &IconPacks::default(), &AppIconSets::default()))
        })
        .as_ref()
}

/// Draws the catalog icon `name` in the square inside `rect`, in `color`.
pub fn paint(painter: &Painter, name: &'static str, rect: Rect, color: Color32) {
    if let Some(tokens) = tokens() {
        paint_icon(painter, tokens, Direction::Ltr, rect, &IconSpec::svg(IconId::new(name)).data_color(DataColor::new(color)));
    }
}

/// The apps ThemeCraft has a picture of, with the picture as it ships (`assets/README.md` says where each is from).
const APPS: [(&str, &[u8]); 12] = [
    ("photocraft", include_bytes!("../../assets/apps/photocraft.png")),
    ("lightcraft", include_bytes!("../../assets/apps/lightcraft.png")),
    ("filmcraft", include_bytes!("../../assets/apps/filmcraft.png")),
    ("wordcraft", include_bytes!("../../assets/apps/wordcraft.png")),
    ("figcraft", include_bytes!("../../assets/apps/figcraft.png")),
    ("gridcraft", include_bytes!("../../assets/apps/gridcraft.png")),
    ("deckcraft", include_bytes!("../../assets/apps/deckcraft.png")),
    ("designcraft", include_bytes!("../../assets/apps/designcraft.png")),
    ("effectcraft", include_bytes!("../../assets/apps/effectcraft.png")),
    ("cadcraft", include_bytes!("../../assets/apps/cadcraft.png")),
    ("vectorcraft", include_bytes!("../../assets/apps/vectorcraft.png")),
    ("pdfcraft", include_bytes!("../../assets/apps/pdfcraft.png")),
];

/// ThemeCraft's own icon, as the window and the taskbar show it.
pub const THEMECRAFT: &[u8] = include_bytes!("../../assets/themecraft-256.png");

/// The whole of a texture.
pub const FULL: Rect = Rect { min: pos2(0.0, 0.0), max: pos2(1.0, 1.0) };

/// The texture of the picture app `id` ships; `themecraft` is ThemeCraft itself. Decoded once per context.
pub fn app_texture(ctx: &Context, id: &str) -> Option<TextureHandle> {
    let key = Id::unique(("themecraft-app-picture", id));
    if let Some(texture) = ctx.data(|data| data.get_temp::<TextureHandle>(key)) {
        return Some(texture);
    }
    let bytes = if id == "themecraft" { THEMECRAFT } else { APPS.iter().find(|(app, _)| *app == id)?.1 };
    let picture = eframe::icon_data::from_png_bytes(bytes).ok()?;
    let size = [picture.width as usize, picture.height as usize];
    let image = egui::ColorImage::from_rgba_unmultiplied(size, &picture.rgba);
    let options = TextureOptions { mipmap_mode: Some(egui::TextureFilter::Linear), ..TextureOptions::LINEAR };
    let texture = ctx.load_texture(format!("app-{id}"), image, options);
    ctx.data_mut(|data| data.insert_temp(key, texture.clone()));
    Some(texture)
}

/// Draws the picture app `id` ships in `rect`.
pub fn paint_app(painter: &Painter, id: &str, rect: Rect) {
    if let Some(texture) = app_texture(painter.ctx(), id) {
        painter.image(texture.id(), rect, FULL, Color32::WHITE);
    }
}
