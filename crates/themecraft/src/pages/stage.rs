//! The template in the editor: it draws in the open theme, and a click on a part of it opens the popup for that part.

use craft_theme::{ColorToken, Mode};
use egui::{CornerRadius, Rect, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, pos2};

use super::dashed;
use super::popup::Place;
use crate::app::App;
use crate::docket::{Palette, outline};
use crate::model::choices::modes_of;
use crate::model::editing::View;
use crate::model::parts::Part;
use crate::templates::paint;

/// The space between light and dark side by side.
const GAP: f32 = 16.0;
/// The widest part whose popup opens beside it; a wider one has it open beside the pointer.
const NARROW: f32 = 260.0;

impl App {
    pub(crate) fn stage(&mut self, ui: &mut Ui, rect: Rect, view: &View) {
        self.editor.keep.push(rect);
        let both = self.editor.both && modes_of(&view.theme).len() > 1;
        let modes: &[Mode] = if both { &[Mode::Light, Mode::Dark] } else { &[self.editor.mode] };
        let modes = modes.to_vec();
        let width = (rect.width() - GAP * (modes.len() - 1) as f32) / modes.len() as f32;
        let mut parts: Vec<Part> = Vec::new();
        for (i, mode) in modes.into_iter().enumerate() {
            let pane = Rect::from_min_size(pos2(rect.left() + i as f32 * (width + GAP), rect.top()), egui::vec2(width, rect.height()));
            self.pane(ui, pane, mode, view, &mut parts);
        }
        if parts != self.editor.parts {
            // The Layers panel lists what was drawn last, so it draws again with this.
            self.editor.parts = parts;
            ui.ctx().request_repaint();
        }
    }

    fn pane(&mut self, ui: &mut Ui, pane: Rect, mode: Mode, view: &View, parts: &mut Vec<Part>) {
        if !pane.is_positive() {
            return;
        }
        let (packs, sets) = self.drafts(view);
        let skin = self.skins.of(&view.theme, mode, &packs, &sets);
        let inside = pane.shrink(1.0);
        let template = self.template();
        let (placed, tool) = paint(&ui.painter_at(inside), inside, 1.0, &skin, &template);
        self.editor.tool = tool;
        outline(ui.painter(), pane, Palette::get(ui.ctx()).line);
        let painter = ui.painter_at(inside);
        let accent = skin.color(ColorToken::AccentSolid);
        let chosen: Vec<Part> = self.editor.popup.as_ref().map(|popup| popup.parts.clone()).unwrap_or_default();
        let base = ui.scope_id().with(("part", mode == Mode::Dark));
        let mut seen: Vec<Part> = Vec::new();
        let mut clicked = None;
        let mut marks = Vec::new();
        for (i, placed) in placed.iter().enumerate() {
            let part = placed.part;
            let on = chosen.contains(&part);
            // Every one can be clicked; the keyboard and a screen reader meet each part once.
            let first = !seen.contains(&part);
            let response = if first {
                seen.push(part);
                let response = ui.interact(placed.rect, base.with(part), Sense::click());
                response.widget_info(|| WidgetInfo::selected(Role::Button, true, on, format!("{}, change it", part.name())));
                response
            } else {
                ui.interact(placed.rect, base.with(i), Sense::CLICK)
            };
            if on {
                marks.push((2, placed.rect));
            } else if self.editor.pointed.contains(&part) {
                marks.push((1, placed.rect));
            } else if response.hovered() {
                marks.push((0, placed.rect));
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if response.has_focus() {
                let ink = skin.color(ColorToken::TextNormal);
                painter.rect_stroke(placed.rect, CornerRadius::ZERO, Stroke::new(2.0, ink), StrokeKind::Inside);
            }
            if response.clicked() {
                clicked = Some((part, placed.rect, response));
            }
        }
        marks.sort_by_key(|(strength, _)| *strength);
        for (strength, rect) in marks {
            match strength {
                0 => dashed(&painter, rect, accent, 1.0),
                1 => dashed(&painter, rect, accent, 2.0),
                _ => drop(painter.rect_stroke(rect, CornerRadius::ZERO, Stroke::new(2.0, accent), StrokeKind::Inside)),
            }
        }
        parts.extend(seen.into_iter().filter(|part| !parts.contains(part)).collect::<Vec<_>>());
        if let Some((part, rect, response)) = clicked {
            let pointer = response.interact_pointer_pos();
            let at = pointer.unwrap_or_else(|| pos2(rect.left() + 200.0, rect.top() + (rect.height() / 2.0).min(60.0)));
            let (left, right) = if rect.width() < NARROW { (rect.left(), rect.right()) } else { (at.x, at.x) };
            let add = ui.input(|i| i.modifiers.command || i.modifiers.ctrl || i.modifiers.shift);
            self.editor.mode = mode;
            self.editor.anchor = Some(part);
            let place = Place { at: pos2(right, at.y), left, from: response.id, keyboard: pointer.is_none() };
            let chosen = if add { toggled(&chosen, &[part]) } else { vec![part] };
            self.choose(chosen, add, place);
        }
    }
}

/// `held` without `parts` when it has them all, else with them.
pub(super) fn toggled(held: &[Part], parts: &[Part]) -> Vec<Part> {
    if parts.iter().all(|part| held.contains(part)) {
        held.iter().filter(|part| !parts.contains(part)).copied().collect()
    } else {
        held.iter().chain(parts.iter().filter(|part| !held.contains(part))).copied().collect()
    }
}
