//! The app templates: each draws, and everything it lists can be clicked and changed.

use craft_theme::{Mode, builtins};
use craft_themecraft::model::keys::ColorKey;
use craft_themecraft::model::parts::{Kind, Part, controls, groups};
use craft_themecraft::templates::{Placed, Skin, THUMB, ids, paint};
use egui::{Context, Pos2, RawInput, Rect, vec2};

/// Draws `template` across `size` and returns its parts.
fn drawn(skin: &Skin, template: &str, size: egui::Vec2) -> Vec<Placed> {
    let ctx = Context::default();
    craft_themecraft::docket::install_fonts(&ctx);
    let rect = Rect::from_min_size(Pos2::ZERO, size);
    let mut placed = Vec::new();
    for _ in 0..2 {
        let mut out = ctx.run_ui(RawInput { screen_rect: Some(rect), ..Default::default() }, |ui| {
            placed = paint(ui.painter(), rect, 1.0, skin, template).0;
        });
        out.textures_delta.clear();
    }
    placed
}

#[test]
fn every_template_lists_parts_that_can_be_seen_and_changed() {
    let icons = craft_ui_contract::primitives::icon_names();
    let skin = Skin::new(&builtins()[0], Mode::Dark, &Default::default(), &Default::default());
    for template in ids() {
        for size in [THUMB, vec2(1400.0, 800.0), vec2(520.0, 480.0)] {
            let whole = Rect::from_min_size(Pos2::ZERO, size);
            let placed = drawn(&skin, template, size);
            let parts: Vec<Part> = placed.iter().map(|placed| placed.part).collect();
            for kind in [Kind::Header, Kind::Icon] {
                assert!(parts.iter().any(|part| part.kind == kind), "{template} at {size:?} has no {kind:?}");
            }
            let groups = groups(&parts);
            for placed in &placed {
                let part = placed.part;
                assert!(placed.rect.is_positive() && whole.intersects(placed.rect), "{template} at {size:?}: {part:?} is out of sight");
                assert!(groups.iter().any(|group| group.parts.contains(&part)), "{template}: {part:?} is in no group");
                let has = controls(&[part], &groups, None);
                let any = !has.colours.is_empty() || !has.corners.is_empty() || !has.picks.is_empty() || has.icon.is_some() || has.app.is_some();
                assert!(any, "{template}: nothing about {part:?} can be changed");
                if part.kind == Kind::Icon {
                    assert!(icons.contains(&part.tail), "{template}: {} is not in the icon catalog", part.tail);
                }
            }
        }
    }
}

#[test]
fn every_colour_a_part_has_is_in_the_tool_bar_or_in_all_colours() {
    let bar = [ColorKey::Accent, ColorKey::Base];
    let listed: Vec<ColorKey> = bar.into_iter().chain(ColorKey::main()).chain(ColorKey::rest()).collect();
    let skin = Skin::new(&builtins()[0], Mode::Dark, &Default::default(), &Default::default());
    for template in ids() {
        for placed in drawn(&skin, template, THUMB) {
            for role in controls(&[placed.part], &[], None).colours {
                for (key, _) in role.keys {
                    assert!(listed.contains(&key), "{template}: nothing lists {key:?} of {:?}", placed.part);
                }
            }
        }
    }
}
