//! Figtree, the face of ThemeCraft's own window, in the four weights the design uses.
//!
//! The face is not in storytold/craft-fonts yet, so the crate carries the launcher's copy with its licence
//! (`assets/README.md`). egui's own faces stay behind it for the characters Figtree does not draw.

use std::sync::Arc;

use egui::epaint::text::VariationCoords;
use egui::{Context, FontData, FontDefinitions, FontFamily, FontTweak};

const FIGTREE: &[u8] = include_bytes!("../../assets/fonts/Figtree-Variable.ttf");

/// Each weight's family name; the regular weight leads egui's proportional family.
const WEIGHTS: [(&str, f32); 3] = [("medium", 500.0), ("semibold", 600.0), ("bold", 700.0)];

/// The regular weight.
pub fn regular() -> FontFamily {
    FontFamily::Proportional
}

/// The medium weight, for links.
pub fn medium() -> FontFamily {
    FontFamily::Name("medium".into())
}

/// The semibold weight, for buttons and headings of rows.
pub fn semibold() -> FontFamily {
    FontFamily::Name("semibold".into())
}

/// The bold weight, for page headings.
pub fn bold() -> FontFamily {
    FontFamily::Name("bold".into())
}

fn face(weight: f32) -> Arc<FontData> {
    let coords = VariationCoords::new([(*b"wght", weight)]);
    Arc::new(FontData::from_static(FIGTREE).tweak(FontTweak { coords, ..Default::default() }))
}

/// Puts the faces on the window's context, once at start.
pub fn install(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    let fallback = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    fonts.font_data.insert("figtree".to_owned(), face(400.0));
    fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "figtree".to_owned());
    for (name, weight) in WEIGHTS {
        let key = format!("figtree-{name}");
        fonts.font_data.insert(key.clone(), face(weight));
        let faces = std::iter::once(key).chain(fallback.iter().cloned()).collect();
        fonts.families.insert(FontFamily::Name(name.into()), faces);
    }
    ctx.set_fonts(fonts);
}
