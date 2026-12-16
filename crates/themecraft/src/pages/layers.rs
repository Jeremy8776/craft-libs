//! The Layers panel: the parts the template shows, by group. Pointing at a row marks the part on the template; Ctrl
//! and Shift choose more than one.

use craft_ui_contract::style::rgba_color;
use egui::{Align2, CornerRadius, Margin, Rect, Response, Role, ScrollArea, Sense, Ui, WidgetInfo, pos2, vec2};

use super::popup::Place;
use super::stage::toggled;
use super::{column, paragraph, row, row_end};
use crate::app::App;
use crate::docket::{FULL, Palette, Weight, focus_ring, icon_button, label, outline, paint_icon, text_at};
use crate::model::editing::View;
use crate::model::parts::{Group, Kind, Part, groups};
use crate::templates::Skin;

/// The height of a row.
const ROW: f32 = 30.0;

/// A click on a row: the parts it stands for, and whether it is a group's.
struct Clicked {
    parts: Vec<Part>,
    group: bool,
    row: Response,
}

impl App {
    pub(crate) fn layers_panel(&mut self, ui: &mut Ui, rect: Rect, view: &View) {
        let p = Palette::get(ui.ctx());
        self.editor.keep.push(rect);
        ui.painter().rect_filled(rect, CornerRadius::ZERO, p.surface);
        outline(ui.painter(), rect, p.line);
        let mut panel = column(ui, "layers", rect.shrink2(vec2(0.0, 1.0)));
        panel.set_clip_rect(rect.intersect(ui.clip_rect()));
        panel.add_space(12.0);
        let (head, _) = panel.allocate_exact_size(vec2(rect.width(), 30.0), Sense::hover());
        label(&mut row(&mut panel, "title", head.with_min_x(head.left() + 24.0), 0.0), "Layers", 15.0, Weight::Bold, p.ink);
        if icon_button(&mut row_end(&mut panel, "close", head.with_max_x(head.right() - 12.0), 0.0), "close", "Close Layers", 30.0, false).clicked() {
            self.studio.settings.update(|settings| settings.layers = false);
        }
        egui::Frame::new().inner_margin(Margin { left: 24, right: 16, top: 4, bottom: 10 }).show(&mut panel, |ui| {
            paragraph(ui, "Click a group to change it as one. Hold Ctrl or Shift to choose more than one.", 12.0, p.muted);
        });
        let groups = groups(&self.editor.parts);
        let (packs, sets) = self.drafts(view);
        let skin = self.skins.of(&view.theme, self.editor.mode, &packs, &sets);
        let chosen: Vec<Part> = self.editor.popup.as_ref().map(|popup| popup.parts.clone()).unwrap_or_default();
        let mut pointed = Vec::new();
        let mut clicked = None;
        ScrollArea::vertical().auto_shrink(false).show(&mut panel, |ui| {
            for group in &groups {
                super::super::docket::row_rule(ui);
                ui.add_space(4.0);
                let folded = self.editor.folded.contains(group.name);
                let (fold, response) = group_row(ui, group, &chosen, folded);
                if fold.clicked() && !self.editor.folded.remove(group.name) {
                    self.editor.folded.insert(group.name);
                }
                if response.hovered() {
                    pointed.clone_from(&group.parts);
                }
                if response.clicked() {
                    clicked = Some(Clicked { parts: group.parts.clone(), group: true, row: response });
                }
                for part in group.parts.iter().filter(|_| !folded) {
                    let response = self.part_row(ui, *part, chosen.contains(part), &skin, view);
                    if response.hovered() {
                        pointed = vec![*part];
                    }
                    if response.clicked() {
                        clicked = Some(Clicked { parts: vec![*part], group: false, row: response });
                    }
                }
                ui.add_space(4.0);
            }
        });
        if pointed != self.editor.pointed {
            self.editor.pointed = pointed;
            ui.ctx().request_repaint();
        }
        if let Some(clicked) = clicked {
            self.click_layer(ui, clicked, &chosen, &groups, rect.right());
        }
    }

    /// A plain click chooses, Ctrl adds or takes away, and Shift chooses everything between.
    fn click_layer(&mut self, ui: &Ui, clicked: Clicked, chosen: &[Part], groups: &[Group], right: f32) {
        let modifiers = ui.input(|i| i.modifiers);
        let add = modifiers.command || modifiers.ctrl;
        let Clicked { mut parts, group, row } = clicked;
        let open = |group: &&Group| !self.editor.folded.contains(group.name);
        let listed: Vec<Part> = groups.iter().filter(open).flat_map(|group| group.parts.iter().copied()).collect();
        let place = |part: Option<Part>| part.and_then(|part| listed.iter().position(|listed| *listed == part));
        let range = (modifiers.shift && !group && !chosen.is_empty())
            .then(|| place(self.editor.anchor).zip(place(parts.first().copied())))
            .flatten()
            .and_then(|(a, b)| listed.get(a.min(b)..=a.max(b)));
        match range {
            Some(range) => parts = range.to_vec(),
            None => {
                self.editor.anchor = parts.first().copied();
                if add || modifiers.shift {
                    parts = toggled(chosen, &parts);
                }
            }
        }
        let at = pos2(right, row.rect.top() + 40.0);
        let place = Place { at, left: at.x, from: row.id, keyboard: row.interact_pointer_pos().is_none() };
        self.choose(parts, add || modifiers.shift, place);
    }

    fn part_row(&self, ui: &mut Ui, part: Part, on: bool, skin: &Skin, view: &View) -> Response {
        let p = Palette::get(ui.ctx());
        let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
        row_back(ui, rect, on, response.hovered());
        let mark = Rect::from_center_size(pos2(rect.left() + 46.0, rect.center().y), vec2(16.0, 16.0));
        let painter = ui.painter();
        match (part.kind, part.kind.mark()) {
            (Kind::Icon, _) => skin.icon(painter, part.tail, mark, p.ink),
            (Kind::AppIcon, _) => {
                if let Some(texture) = skin.picture(ui.ctx(), part.tail) {
                    painter.image(texture.id(), mark.expand(1.0), FULL, egui::Color32::WHITE);
                }
            }
            (_, Some(key)) => {
                let color = key.value(&skin.tokens, &view.choices, self.editor.mode);
                painter.rect_filled(mark, CornerRadius::ZERO, rgba_color(color));
                outline(painter, mark, p.line_control);
            }
            _ => paint_icon(painter, "square", mark, p.ink),
        }
        let text = painter.with_clip_rect(rect.with_max_x(rect.right() - 8.0).intersect(painter.clip_rect()));
        let name = part.name();
        text_at(&text, pos2(mark.right() + 10.0, rect.center().y), Align2::LEFT_CENTER, &name, 13.0, Weight::Regular, p.ink);
        focus_ring(ui, &response, rect.shrink(2.0));
        response.widget_info(|| WidgetInfo::selected(Role::Button, true, on, &name));
        response
    }
}

fn row_back(ui: &Ui, rect: Rect, on: bool, hovered: bool) {
    let p = Palette::get(ui.ctx());
    if on || hovered {
        ui.painter().rect_filled(rect, CornerRadius::ZERO, if on { p.chosen } else { p.hover });
    }
    if on {
        ui.painter().rect_filled(rect.with_max_x(rect.left() + 2.0), CornerRadius::ZERO, p.accent);
    }
}

/// The heading of a group: the button that folds it, and the row that chooses all of it.
fn group_row(ui: &mut Ui, group: &Group, chosen: &[Part], folded: bool) -> (Response, Response) {
    let p = Palette::get(ui.ctx());
    let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
    let fold_rect = Rect::from_min_size(line.min + vec2(8.0, 0.0), vec2(30.0, ROW));
    let fold = ui.interact(fold_rect, ui.scope_id().with((group.name, "fold")), Sense::click());
    let rect = line.with_min_x(fold_rect.right());
    let response = ui.interact(rect, ui.scope_id().with((group.name, "group")), Sense::click());
    let n = group.parts.iter().filter(|part| chosen.contains(part)).count();
    let on = n == group.parts.len();
    row_back(ui, line, on, response.hovered());
    let icon = Rect::from_center_size(fold_rect.center(), vec2(14.0, 14.0));
    let ink = if fold.hovered() { p.ink } else { p.subtle };
    paint_icon(ui.painter(), if folded { "chevron_right" } else { "chevron_down" }, icon, ink);
    text_at(ui.painter(), pos2(rect.left() + 2.0, rect.center().y), Align2::LEFT_CENTER, group.name, 13.0, Weight::Semibold, p.ink);
    let count = if n > 0 { format!("{n} of {}", group.parts.len()) } else { group.parts.len().to_string() };
    text_at(ui.painter(), pos2(rect.right() - 14.0, rect.center().y), Align2::RIGHT_CENTER, &count, 13.0, Weight::Regular, p.subtle);
    focus_ring(ui, &fold, fold_rect.shrink(2.0));
    focus_ring(ui, &response, rect.shrink(2.0));
    fold.widget_info(|| WidgetInfo::selected(Role::DisclosureTriangle, true, !folded, format!("{}, show its parts", group.name)));
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, on, format!("{}, {count}", group.name)));
    (fold, response)
}
