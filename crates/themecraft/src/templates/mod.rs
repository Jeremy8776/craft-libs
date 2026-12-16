//! The app templates: one sample screen per Craft app, painted only from the theme's tokens.
//!
//! A template is laid out in scene units. The editor draws it at one point to a unit, as wide as it has room for; a
//! thumbnail is the same scene, [`THUMB`] units large, drawn small. While it draws, a template lists its parts
//! ([`Placed`]) so a click, the Layers panel and assistive technology can find them; a part comes after what it is on.

mod art;
mod documents;
mod frame;
mod media;
mod pen;
mod shapes;
mod skin;

pub use pen::{Pen, Placed};
pub use skin::{Skin, Skins};

use egui::{Painter, Rect, Vec2, vec2};

/// The size of a thumbnail's scene.
pub const THUMB: Vec2 = vec2(1000.0, 620.0);

/// The id of the launcher's template.
pub const LAUNCHER: &str = "launcher";

/// The apps a theme can be designed on: those with a sample screen here.
const APPS: [&str; 10] =
    ["photocraft", "lightcraft", "filmcraft", "wordcraft", "figcraft", "gridcraft", "deckcraft", "designcraft", "effectcraft", "cadcraft"];

/// Every template, by the id of its app, the launcher last.
pub fn ids() -> impl Iterator<Item = &'static str> {
    APPS.into_iter().chain([LAUNCHER])
}

/// The id of the template called `id`, when there is one.
pub fn known(id: &str) -> Option<&'static str> {
    ids().find(|known| *known == id)
}

/// Draws template `id` in `rect` as `skin` has it, at `scale` points to a unit. Returns its parts and the icon of its
/// chosen tool.
pub fn paint(painter: &Painter, rect: Rect, scale: f32, skin: &Skin, id: &str) -> (Vec<Placed>, Option<&'static str>) {
    let mut pen = Pen::new(painter, rect, scale, skin);
    match id {
        "lightcraft" => media::light(&mut pen),
        "filmcraft" => media::film(&mut pen),
        "effectcraft" => media::effect(&mut pen),
        "wordcraft" => documents::word(&mut pen),
        "gridcraft" => documents::grid(&mut pen),
        "deckcraft" => documents::deck(&mut pen),
        "designcraft" => documents::design(&mut pen),
        "figcraft" => shapes::fig(&mut pen),
        "cadcraft" => shapes::cad(&mut pen),
        LAUNCHER => shapes::launcher(&mut pen),
        _ => media::photo(&mut pen),
    }
    (pen.placed, pen.tool)
}

/// Draws a thumbnail of template `id` across `rect`.
pub fn paint_thumb(painter: &Painter, rect: Rect, skin: &Skin, id: &str) {
    paint(painter, rect, rect.width() / THUMB.x, skin, id);
}
