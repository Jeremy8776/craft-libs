//! What the window shows: Home, the template gallery, the editor, and what opens over them. Each is a part of
//! [`App`](crate::app::App), drawn from the studio's state and changing it only through the studio's methods.

mod colours;
mod dialogs;
mod editor;
mod gallery;
mod home;
mod layers;
mod picker;
mod popup;
mod stage;

pub(crate) use dialogs::Dialog;
pub(crate) use editor::Editor;
pub(crate) use home::Home;

use craft_theme::{Mode, ThemeDef};
use egui::{Align, Color32, CornerRadius, Label, Layout, Margin, Rect, Response, Role, Sense, Shape, Ui, UiBuilder, WidgetInfo, vec2};

use crate::docket::{Palette, Weight, focus_ring, outline, rich};
use crate::model::choices::modes_of;
use crate::templates::{Skin, THUMB, paint_thumb};

/// The least width of a card in a grid, and the space between cards.
const CARD: (f32, f32) = (312.0, 20.0);

/// A row in `rect`, its items centred on it and `gap` apart.
fn row(ui: &mut Ui, salt: impl egui::AsIdSalt, rect: Rect, gap: f32) -> Ui {
    let mut row = ui.new_child(UiBuilder::new().id_salt(salt).max_rect(rect).layout(Layout::left_to_right(Align::Center)));
    row.spacing_mut().item_spacing.x = gap;
    row
}

/// As [`row`], filled from the right.
fn row_end(ui: &mut Ui, salt: impl egui::AsIdSalt, rect: Rect, gap: f32) -> Ui {
    let mut row = ui.new_child(UiBuilder::new().id_salt(salt).max_rect(rect).layout(Layout::right_to_left(Align::Center)));
    row.spacing_mut().item_spacing.x = gap;
    row
}

/// A column in `rect`.
fn column(ui: &mut Ui, salt: impl egui::AsIdSalt, rect: Rect) -> Ui {
    ui.new_child(UiBuilder::new().id_salt(salt).max_rect(rect).layout(Layout::top_down(Align::Min)))
}

/// Text over as many lines as it needs.
fn paragraph(ui: &mut Ui, text: impl Into<String>, size: f32, color: Color32) -> Response {
    ui.add(Label::new(rich(text, size, Weight::Regular, color)).wrap())
}

/// The margins of a page `width` wide, whose content stops growing on a very wide window.
fn rail(width: f32) -> Margin {
    let side = if width < 1180.0 { 20.0 } else { 40.0 + ((width - 2240.0) / 2.0).max(0.0) };
    let side = side.round().clamp(0.0, f32::from(i8::MAX)) as i8;
    Margin { left: side, right: side, top: 24, bottom: 48 }
}

/// Lays `items` out as cards as tall as `height` says for their width, and draws each with `card`.
fn grid<T>(ui: &mut Ui, items: &[T], height: impl Fn(f32) -> f32, mut card: impl FnMut(&mut Ui, Rect, &T)) {
    let (least, gap) = CARD;
    let columns = ((ui.available_width() + gap) / (least + gap)).floor().max(1.0);
    let width = ((ui.available_width() + gap) / columns - gap).floor();
    for (i, line) in items.chunks(columns as usize).enumerate() {
        if i > 0 {
            ui.add_space(gap);
        }
        let (whole, _) = ui.allocate_exact_size(vec2(ui.available_width(), height(width)), Sense::hover());
        for (at, item) in line.iter().enumerate() {
            let left = whole.min + vec2(at as f32 * (width + gap), 0.0);
            card(ui, Rect::from_min_size(left, vec2(width, whole.height())), item);
        }
    }
}

/// The height of a thumbnail `width` wide.
fn thumb_height(width: f32) -> f32 {
    (width * THUMB.y / THUMB.x).round()
}

/// A thumbnail of `template` in `rect`, which clips it.
fn thumb(ui: &Ui, rect: Rect, skin: &Skin, template: &str) {
    if ui.is_rect_visible(rect) {
        paint_thumb(&ui.painter_at(rect), rect, skin, template);
    }
}

/// The mode a theme is shown in: `wanted` when it has it.
fn mode_for(theme: &ThemeDef, wanted: Mode) -> Mode {
    let modes = modes_of(theme);
    if modes.contains(&wanted) { wanted } else { modes.first().copied().unwrap_or(wanted) }
}

/// A button the size of `rect` that draws nothing but its outline; `chosen` marks it as the one in use.
fn card_button(ui: &Ui, rect: Rect, salt: impl egui::AsIdSalt, name: &str, chosen: bool) -> Response {
    let p = Palette::get(ui.ctx());
    let response = ui.interact(rect, ui.scope_id().with(salt), Sense::click());
    let line = if response.hovered() {
        p.link
    } else if chosen {
        p.accent
    } else {
        p.line
    };
    outline(ui.painter(), rect, line);
    focus_ring(ui, &response, rect);
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, chosen, name));
    response
}

/// A dashed outline just inside `rect`.
fn dashed(painter: &egui::Painter, rect: Rect, color: Color32, width: f32) {
    let r = rect.shrink(width / 2.0);
    let path = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
    painter.extend(Shape::dashed_line(&path, egui::Stroke::new(width, color), 4.0, 3.0));
}

/// A dashed box across the page that says why there is nothing in it.
fn empty(ui: &mut Ui, text: &str) {
    let p = Palette::get(ui.ctx());
    let width = ui.available_width();
    let shown = egui::Frame::new().inner_margin(Margin::same(22)).show(ui, |ui| {
        ui.set_width(width - 44.0);
        ui.vertical_centered(|ui| paragraph(ui, text, 13.0, p.muted));
    });
    dashed(ui.painter(), shown.response.rect, p.line_control, 1.0);
}

/// Fills `rect` and outlines it as a card.
fn card_back(ui: &Ui, rect: Rect) {
    let p = Palette::get(ui.ctx());
    ui.painter().rect_filled(rect, CornerRadius::ZERO, p.surface);
    outline(ui.painter(), rect, p.line);
}

/// The built-in looks by name, for a menu, with the place of the one called `current`.
fn looks(current: &str) -> (&'static [ThemeDef], Option<usize>) {
    let looks = craft_theme::builtins();
    (looks, looks.iter().position(|look| look.id.as_str() == current))
}
