//! Boxes to type in, and the slider.

use std::ops::RangeInclusive;

use craft_theme::Rgba;
use egui::{Align2, CornerRadius, FontId, Key, Margin, Rect, Response, Role, Sense, TextEdit, Ui, WidgetInfo, pos2, vec2};

use super::fonts;
use super::icons;
use super::tokens::Palette;
use super::widgets::{Weight, focus_ring, outline, text_at};

/// A box to type one line in. `name` is its accessible name.
pub fn text_field(ui: &mut Ui, id: &str, name: &str, text: &mut String, width: f32, height: f32, limit: usize) -> Response {
    let p = Palette::get(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::ZERO, p.well);
    outline(ui.painter(), rect, p.line_control);
    let font = FontId::new(13.0, fonts::regular());
    TextBox { id, name, hint: "", limit, font, inner: rect.shrink2(vec2(12.0, 0.0)), ring: rect }.show(ui, text)
}

/// A box for a name that stands as a heading: its frame shows only while the pointer or the keyboard is on it.
pub fn title_field(ui: &mut Ui, id: &str, name: &str, text: &mut String, width: f32, height: f32, limit: usize) -> Response {
    let p = Palette::get(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let typing = ui.memory(|memory| memory.has_focus(egui::Id::unique(("themecraft-field", id))));
    if typing {
        ui.painter().rect_filled(rect, CornerRadius::ZERO, p.well);
    }
    if typing || ui.rect_contains_pointer(rect) {
        outline(ui.painter(), rect, p.line_control);
    }
    let font = FontId::new(16.0, fonts::bold());
    TextBox { id, name, hint: "", limit, font, inner: rect.shrink2(vec2(10.0, 0.0)), ring: rect }.show(ui, text)
}

/// One text box: where it is, what it is called and what it takes.
struct TextBox<'a> {
    id: &'a str,
    name: &'a str,
    hint: &'a str,
    limit: usize,
    font: FontId,
    /// Where the text goes.
    inner: Rect,
    /// What the focus outline goes round.
    ring: Rect,
}

impl TextBox<'_> {
    fn show(self, ui: &mut Ui, text: &mut String) -> Response {
        let p = Palette::get(ui.ctx());
        let field = TextEdit::singleline(text)
            .id(egui::Id::unique(("themecraft-field", self.id)))
            .frame(egui::Frame::NONE)
            .margin(Margin::ZERO)
            .desired_width(self.inner.width())
            .char_limit(self.limit)
            .font(self.font)
            .align(egui::Align2::LEFT_CENTER)
            .text_color(p.ink)
            .hint_text(super::widgets::rich(self.hint, 13.0, Weight::Regular, p.subtle));
        let response = ui.put(self.inner, field);
        response.widget_info(|| {
            let mut info = WidgetInfo::labeled(Role::TextInput, true, self.name);
            info.current_text_value = Some(text.clone());
            info
        });
        focus_ring(ui, &response, self.ring);
        response
    }
}

/// A search box with its icon; `keys` is the shortcut shown at its end.
pub fn search_field(ui: &mut Ui, id: &str, name: &str, text: &mut String, width: f32, height: f32, keys: &str) -> Response {
    let p = Palette::get(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::ZERO, p.well);
    outline(ui.painter(), rect, p.line_nav);
    icons::paint(ui.painter(), "search", Rect::from_center_size(pos2(rect.left() + 20.0, rect.center().y), vec2(16.0, 16.0)), p.subtle);
    let end = if keys.is_empty() {
        rect.right() - 12.0
    } else {
        text_at(ui.painter(), pos2(rect.right() - 12.0, rect.center().y), Align2::RIGHT_CENTER, keys, 13.0, Weight::Regular, p.subtle).left() - 8.0
    };
    let inner = Rect::from_min_max(pos2(rect.left() + 36.0, rect.top()), pos2(end, rect.bottom()));
    TextBox { id, name, hint: name, limit: 80, font: FontId::new(13.0, fonts::regular()), inner, ring: rect }.show(ui, text)
}

/// A colour as hex, after a swatch of it. `text` holds what is being typed. Returns the field and the colour, when what
/// was typed is one.
pub fn hex_field(ui: &mut Ui, id: &str, name: &str, text: &mut String, color: Rgba) -> (Response, Option<Rgba>) {
    let (rect, _) = ui.allocate_exact_size(vec2(112.0, 32.0), Sense::hover());
    hex_box(ui, id, name, text, color, rect)
}

/// A [`hex_field`] whose swatch is a button, to choose the colour with. `text` follows `color` while it is not being
/// typed. Returns the swatch's response, and the colour typed.
pub fn color_well(ui: &mut Ui, id: &str, name: &str, text: &mut String, color: Rgba) -> (Response, Option<Rgba>) {
    let (rect, _) = ui.allocate_exact_size(vec2(112.0, 32.0), Sense::hover());
    let swatch = ui.interact(rect.with_max_x(rect.left() + 32.0), egui::Id::unique(("themecraft-well", id)), Sense::click());
    if !ui.memory(|memory| memory.has_focus(egui::Id::unique(("themecraft-field", id)))) {
        *text = color.to_hex();
    }
    let (_, typed) = hex_box(ui, id, &format!("{name}, hex value"), text, color, rect);
    focus_ring(ui, &swatch, swatch.rect);
    swatch.widget_info(|| WidgetInfo::labeled(Role::Button, true, format!("{name}, choose a colour")));
    (swatch, typed)
}

fn hex_box(ui: &mut Ui, id: &str, name: &str, text: &mut String, color: Rgba, rect: Rect) -> (Response, Option<Rgba>) {
    let p = Palette::get(ui.ctx());
    ui.painter().rect_filled(rect, CornerRadius::ZERO, p.well);
    let swatch = Rect::from_min_size(rect.min, vec2(32.0, 32.0));
    ui.painter().rect_filled(swatch, CornerRadius::ZERO, craft_ui_contract::style::rgba_color(color));
    ui.painter().vline(swatch.right(), rect.y_range(), Palette::hairline(p.line_control));
    let inner = Rect::from_min_max(pos2(swatch.right() + 8.0, rect.top()), pos2(rect.right() - 4.0, rect.bottom()));
    let font = FontId::new(12.0, egui::FontFamily::Monospace);
    let response = TextBox { id, name, hint: "", limit: 7, font, inner, ring: rect }.show(ui, text);
    let typed = response.changed().then(|| parse_hex(text)).flatten();
    let wrong = response.has_focus() && parse_hex(text).is_none();
    outline(ui.painter(), rect, if wrong { p.bad } else { p.line_control });
    (response, typed)
}

/// The opaque colour `text` names, with or without its `#`.
pub fn parse_hex(text: &str) -> Option<Rgba> {
    let digits = text.trim().trim_start_matches('#');
    (digits.len() == 6).then(|| Rgba::from_hex(&format!("#{digits}"))).flatten()
}

/// A slider with its name and value above it.
pub struct Slider<'a> {
    /// What it sets.
    pub name: &'a str,
    /// The value in words, as shown.
    pub words: &'a str,
    /// The lowest and highest value.
    pub range: RangeInclusive<f32>,
    /// What one arrow key changes it by; values are whole steps.
    pub step: f32,
}

impl Slider<'_> {
    /// Draws it at `value`. Returns the response of its track, and the new value when it changed.
    pub fn show(self, ui: &mut Ui, value: f32) -> (Response, Option<f32>) {
        let p = Palette::get(ui.ctx());
        let (low, high) = (*self.range.start(), *self.range.end());
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 42.0), Sense::hover());
        text_at(ui.painter(), rect.min, Align2::LEFT_TOP, self.name, 13.0, Weight::Semibold, p.ink);
        text_at(ui.painter(), rect.right_top(), Align2::RIGHT_TOP, self.words, 13.0, Weight::Regular, p.muted);
        let track = Rect::from_min_max(pos2(rect.left(), rect.bottom() - 20.0), rect.max);
        let response = ui.interact(track, ui.scope_id().with(("slider", self.name)), Sense::click_and_drag());
        let mut next = value;
        let usable = track.shrink2(vec2(4.0, 0.0));
        if let Some(at) = response.interact_pointer_pos().filter(|_| response.is_pointer_button_down_on() || response.dragged()) {
            let share = ((at.x - usable.left()) / usable.width().max(1.0)).clamp(0.0, 1.0);
            next = low + (share * (high - low) / self.step).round() * self.step;
        }
        if response.has_focus() {
            hold_arrows(ui, response.id);
            let steps = ui.input(|i| {
                let count = |key| i.num_presses(key) as f32;
                count(Key::ArrowRight) + count(Key::ArrowUp) - count(Key::ArrowLeft) - count(Key::ArrowDown)
            });
            next = (next + steps * self.step).clamp(low, high);
        }
        let x = usable.left() + (next - low) / (high - low).max(f32::EPSILON) * usable.width();
        let y = track.center().y;
        let painter = ui.painter();
        painter.rect_filled(Rect::from_min_max(pos2(track.left(), y - 1.0), pos2(track.right(), y + 1.0)), CornerRadius::ZERO, p.line_control);
        painter.rect_filled(Rect::from_min_max(pos2(track.left(), y - 1.0), pos2(x, y + 1.0)), CornerRadius::ZERO, p.accent);
        painter.rect_filled(Rect::from_center_size(pos2(x, y), vec2(8.0, 16.0)), CornerRadius::ZERO, p.ink);
        focus_ring(ui, &response, track);
        response.widget_info(|| WidgetInfo::slider(true, f64::from(next), format!("{}, {}", self.name, self.words)));
        let changed = (next - value).abs() > f32::EPSILON;
        (response, changed.then_some(next))
    }
}

/// Keeps the arrow keys for the focused widget `id`, so they change its value instead of moving the focus.
pub(crate) fn hold_arrows(ui: &Ui, id: egui::Id) {
    let filter = egui::EventFilter { horizontal_arrows: true, vertical_arrows: true, ..Default::default() };
    ui.memory_mut(|memory| memory.set_focus_lock_filter(id, filter));
}
