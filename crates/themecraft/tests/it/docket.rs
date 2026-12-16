//! The window's own drawing.

use craft_themecraft::docket::{self, paint_app, paint_icon};
use egui::{Color32, Context, Pos2, RawInput, Rect, vec2};

#[test]
fn icons_and_app_pictures_draw_in_a_plain_egui_window() {
    let ctx = Context::default();
    docket::install_fonts(&ctx);
    docket::apply(&ctx, true);
    let count = |paint: &dyn Fn(&egui::Painter)| {
        let mut textures = 0;
        let mut meshes = 0;
        // Pictures are made in the first pass and drawn in the next.
        for _ in 0..3 {
            let input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(200.0, 200.0))), ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| paint(ui.painter()));
            textures += out.textures_delta.set.len();
            out.textures_delta.clear();
            meshes = ctx
                .tessellate(out.shapes, 1.0)
                .iter()
                .map(|shape| match &shape.primitive {
                    egui::epaint::Primitive::Mesh(mesh) => mesh.indices.len(),
                    egui::epaint::Primitive::Callback(_) => 1,
                })
                .sum();
        }
        (textures, meshes)
    };
    let at = Rect::from_min_size(Pos2::new(10.0, 10.0), vec2(24.0, 24.0));
    let (_, blank) = count(&|_| {});
    let (_, icon) = count(&|painter| paint_icon(painter, "search", at, Color32::WHITE));
    assert!(icon > blank, "the icon draws nothing");
    let (textures, app) = count(&|painter| paint_app(painter, "photocraft", at));
    assert!(app > blank && textures > 0, "the app picture draws nothing");
}

#[test]
fn every_icon_the_window_and_the_templates_name_is_in_the_catalog() {
    let names = craft_ui_contract::primitives::icon_names();
    for name in ["search", "check", "chevron_down", "close", "more", "plus", "settings", "refresh", "arrow_left_fixed", "square"] {
        assert!(names.contains(&name), "{name} is not in the catalog");
    }
}
