//! Buttons, button groups, drop-down buttons and labels.

use egui::{
    Align2, Color32, CornerRadius, FontFamily, FontId, Frame, Label, Margin, Painter, Pos2, Rect, Response, RichText, Role, Sense, Stroke,
    StrokeKind, Ui, WidgetInfo, pos2, vec2,
};

use super::fonts;
use super::icons;
use super::tokens::Palette;

/// The weight of a label.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weight {
    /// Body text.
    Regular,
    /// Links.
    Medium,
    /// Row headings and buttons.
    Semibold,
    /// Page headings.
    Bold,
}

impl Weight {
    fn family(self) -> FontFamily {
        match self {
            Weight::Regular => fonts::regular(),
            Weight::Medium => fonts::medium(),
            Weight::Semibold => fonts::semibold(),
            Weight::Bold => fonts::bold(),
        }
    }
}

/// `text` as the window writes it.
pub fn rich(text: impl Into<String>, size: f32, weight: Weight, color: Color32) -> RichText {
    RichText::new(text).font(FontId::new(size, weight.family())).color(color)
}

/// One line of text, cut short with an ellipsis where it does not fit.
pub fn label(ui: &mut Ui, text: impl Into<String>, size: f32, weight: Weight, color: Color32) -> Response {
    ui.add(Label::new(rich(text, size, weight, color)).truncate())
}

/// Text painted at a point, for widgets that place their own text. Returns its rectangle.
pub fn text_at(painter: &Painter, at: Pos2, anchor: Align2, text: &str, size: f32, weight: Weight, color: Color32) -> Rect {
    painter.text(at, anchor, text, FontId::new(size, weight.family()), color)
}

/// Leaves `width` empty in a row.
pub fn space_x(ui: &mut Ui, width: f32) {
    ui.add_space(width);
}

/// The frame of a card or panel: a fill and a hairline, no rounding.
pub fn frame(fill: Color32, line: Color32, inner: Margin) -> Frame {
    Frame::new().fill(fill).stroke(Palette::hairline(line)).inner_margin(inner)
}

/// A one-point outline just inside `rect`.
pub fn outline(painter: &Painter, rect: Rect, color: Color32) {
    painter.rect_stroke(rect, CornerRadius::ZERO, Palette::hairline(color), StrokeKind::Inside);
}

/// The outline that shows which control has the keyboard.
pub fn focus_ring(ui: &Ui, response: &Response, rect: Rect) {
    if response.has_focus() {
        let link = Palette::get(ui.ctx()).link;
        ui.painter().rect_stroke(rect.expand(1.0), CornerRadius::ZERO, Stroke::new(2.0, link), StrokeKind::Outside);
    }
}

/// A hairline across the width left, between two rows.
pub fn row_rule(ui: &mut Ui) {
    let p = Palette::get(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::ZERO, p.divider);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Plain,
    Flat,
    Primary,
}

/// A push button.
#[must_use = "a button is drawn by `show`"]
pub struct Btn<'a> {
    text: &'a str,
    name: Option<String>,
    icon: Option<&'static str>,
    kind: Kind,
    height: f32,
    pad: f32,
    size: f32,
    width: Option<f32>,
    enabled: bool,
    pressed: Option<bool>,
    color: Option<Color32>,
}

impl<'a> Btn<'a> {
    /// A standard button that says `text`.
    pub fn new(text: &'a str) -> Self {
        Btn {
            text,
            name: None,
            icon: None,
            kind: Kind::Plain,
            height: 36.0,
            pad: 18.0,
            size: 13.0,
            width: None,
            enabled: true,
            pressed: None,
            color: None,
        }
    }

    /// The main action of its place.
    pub fn primary(mut self) -> Self {
        self.kind = Kind::Primary;
        self
    }

    /// A quieter button, the colour of the surface it stands on.
    pub fn flat(mut self) -> Self {
        self.kind = Kind::Flat;
        self
    }

    /// The small size.
    pub fn small(mut self) -> Self {
        (self.height, self.pad, self.size) = (30.0, 12.0, 12.5);
        self
    }

    /// The large size.
    pub fn big(mut self) -> Self {
        (self.height, self.pad, self.size) = (42.0, 22.0, 14.0);
        self
    }

    /// Another height, as in the editor's tool bar.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// An icon before the text.
    pub fn icon(mut self, icon: &'static str) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Exactly this width.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Whether it can be pressed now.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// A button that stays pressed while something is on.
    pub fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = Some(pressed);
        self
    }

    /// The colour of the text, as for deleting.
    pub fn color(mut self, color: Color32) -> Self {
        self.color = Some(color);
        self
    }

    /// The name assistive technology reads, where the text alone does not say what the button acts on. It starts with
    /// the text.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// The width the button takes.
    pub fn measure(&self, ui: &Ui) -> f32 {
        let text = ui.painter().layout_no_wrap(self.text.to_owned(), FontId::new(self.size, fonts::semibold()), Color32::WHITE).size().x;
        self.width.unwrap_or(text + 2.0 * self.pad + if self.icon.is_some() { 24.0 } else { 0.0 })
    }

    /// Draws the button.
    pub fn show(self, ui: &mut Ui) -> Response {
        let p = Palette::get(ui.ctx());
        let size = vec2(self.measure(ui), self.height);
        let sense = if self.enabled { Sense::click() } else { Sense::hover() };
        let (rect, response) = ui.allocate_exact_size(size, sense);
        let hover = self.enabled && response.hovered();
        let on = self.pressed == Some(true);
        let fade = if self.enabled { 1.0 } else { 0.45 };
        let (fill, line, ink) = match self.kind {
            Kind::Primary => (if hover { p.accent.lerp_to_gamma(Color32::WHITE, 0.08) } else { p.accent }, p.accent, Color32::WHITE),
            _ if on => (p.chosen, p.line_control, p.ink),
            _ if hover => (p.hover, p.line_control, p.ink),
            Kind::Plain => (p.control, p.line_control, p.ink),
            Kind::Flat => (p.surface, p.line_control, p.ink),
        };
        let ink = self.color.unwrap_or(ink).gamma_multiply(fade);
        let painter = ui.painter();
        painter.rect_filled(rect, CornerRadius::ZERO, fill.gamma_multiply(fade));
        outline(painter, rect, line.gamma_multiply(fade));
        if on {
            painter.rect_filled(Rect::from_min_max(pos2(rect.left(), rect.bottom() - 2.0), rect.max), CornerRadius::ZERO, p.accent);
        }
        let galley = painter.layout_no_wrap(self.text.to_owned(), FontId::new(self.size, fonts::semibold()), ink);
        let whole = galley.size().x + if self.icon.is_some() { 24.0 } else { 0.0 };
        let mut x = rect.center().x - whole / 2.0;
        if let Some(icon) = self.icon {
            icons::paint(painter, icon, Rect::from_center_size(pos2(x + 8.0, rect.center().y), vec2(16.0, 16.0)), ink);
            x += 24.0;
        }
        let height = galley.size().y;
        painter.with_clip_rect(rect.shrink(1.0).intersect(painter.clip_rect())).galley(pos2(x, rect.center().y - height / 2.0), galley, ink);
        focus_ring(ui, &response, rect);
        let name = self.name.unwrap_or_else(|| self.text.to_owned());
        let (enabled, pressed) = (self.enabled, self.pressed);
        response.widget_info(|| match pressed {
            Some(pressed) => WidgetInfo::selected(Role::Button, enabled, pressed, &name),
            None => WidgetInfo::labeled(Role::Button, enabled, &name),
        });
        response
    }
}

/// A square button with an icon alone; `name` is its accessible name and its tooltip.
pub fn icon_button(ui: &mut Ui, icon: &'static str, name: &str, side: f32, plain: bool) -> Response {
    let p = Palette::get(ui.ctx());
    let (rect, response) = ui.allocate_exact_size(vec2(side, side), Sense::click());
    let hover = response.hovered();
    let painter = ui.painter();
    if !plain || hover {
        painter.rect_filled(rect, CornerRadius::ZERO, if hover { p.hover } else { p.control });
    }
    if !plain {
        outline(painter, rect, p.line_control);
    }
    icons::paint(painter, icon, Rect::from_center_size(rect.center(), vec2(16.0, 16.0)), if plain && !hover { p.muted } else { p.ink });
    focus_ring(ui, &response, rect);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
    response.on_hover_text(name)
}

/// Text that acts like a link.
pub fn link(ui: &mut Ui, text: &str) -> Response {
    let p = Palette::get(ui.ctx());
    let galley = ui.painter().layout_no_wrap(text.to_owned(), FontId::new(13.0, fonts::medium()), p.link);
    let (rect, response) = ui.allocate_exact_size(vec2(galley.size().x, 18.0), Sense::click());
    if response.hovered() {
        ui.painter().hline(rect.x_range(), rect.bottom() - 1.0, Palette::hairline(p.link));
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    ui.painter().galley(rect.min, galley, p.link);
    focus_ring(ui, &response, rect);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, text));
    response
}

/// A row of joined buttons of which one is chosen: each item's value, text and whether it can be chosen. `width` is
/// the whole group's; without it each button fits its text. Returns the item clicked.
pub fn segments<T: Copy + PartialEq>(
    ui: &mut Ui,
    name: &str,
    items: &[(T, &str, bool)],
    current: Option<T>,
    height: f32,
    width: Option<f32>,
) -> Option<T> {
    let p = Palette::get(ui.ctx());
    let pad = if height < 32.0 { 10.0 } else { 18.0 };
    let text_width = |ui: &Ui, text: &str| ui.painter().layout_no_wrap(text.to_owned(), FontId::new(13.0, fonts::semibold()), p.ink).size().x;
    let widths: Vec<f32> = match width {
        Some(width) => vec![(width / items.len().max(1) as f32).floor(); items.len()],
        None => items.iter().map(|(_, text, _)| (text_width(ui, text) + 2.0 * pad).ceil()).collect(),
    };
    let mut clicked = None;
    let (whole, group) = ui.allocate_exact_size(vec2(widths.iter().sum(), height), Sense::hover());
    ui.painter().rect_filled(whole, CornerRadius::ZERO, p.well);
    let mut x = whole.left();
    for (i, ((value, text, enabled), width)) in items.iter().zip(&widths).enumerate() {
        let rect = Rect::from_min_size(pos2(x, whole.top()), vec2(*width, height));
        x += width;
        let on = current == Some(*value);
        let sense = if *enabled { Sense::click() } else { Sense::hover() };
        let response = ui.interact(rect, group.id.with(i), sense);
        let hover = *enabled && response.hovered();
        let (weight, ink) = if on { (Weight::Semibold, p.ink) } else { (Weight::Regular, if hover { p.ink } else { p.muted }) };
        let ink = if *enabled { ink } else { ink.gamma_multiply(0.45) };
        let painter = ui.painter();
        if on || hover {
            painter.rect_filled(rect, CornerRadius::ZERO, if on { p.chosen } else { p.hover });
        }
        if i > 0 {
            painter.vline(rect.left(), rect.y_range(), Palette::hairline(p.line_nav));
        }
        if on {
            painter.rect_filled(Rect::from_min_max(pos2(rect.left(), rect.bottom() - 2.0), rect.max), CornerRadius::ZERO, p.accent);
        }
        text_at(painter, rect.center(), Align2::CENTER_CENTER, text, 13.0, weight, ink);
        focus_ring(ui, &response, rect);
        response.widget_info(|| WidgetInfo::selected(Role::RadioButton, *enabled, on, format!("{text}, {name}")));
        if response.clicked() {
            clicked = Some(*value);
        }
    }
    outline(ui.painter(), whole, p.line_nav);
    clicked
}

/// A button that opens a menu and shows the current choice: `name` says what is chosen, `app` puts an app's picture
/// before the text.
pub fn drop_button(ui: &mut Ui, name: &str, text: &str, width: f32, height: f32, app: Option<&str>) -> Response {
    let p = Palette::get(ui.ctx());
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::ZERO, if response.hovered() { p.hover } else { p.well });
    outline(painter, rect, p.line_control);
    let mut left = rect.left() + 12.0;
    if let Some(app) = app {
        icons::paint_app(painter, app, Rect::from_center_size(pos2(left + 9.0, rect.center().y), vec2(18.0, 18.0)));
        left += 28.0;
    }
    let right = rect.right() - 34.0;
    let clip = Rect::from_min_max(pos2(left, rect.top()), pos2(right, rect.bottom())).intersect(painter.clip_rect());
    text_at(&painter.with_clip_rect(clip), pos2(left, rect.center().y), Align2::LEFT_CENTER, text, 13.0, Weight::Regular, p.ink);
    icons::paint(painter, "chevron_down", Rect::from_center_size(pos2(rect.right() - 19.0, rect.center().y), vec2(14.0, 14.0)), p.subtle);
    focus_ring(ui, &response, rect);
    response.widget_info(|| {
        let mut info = WidgetInfo::labeled(Role::ComboBox, true, format!("{name}: {text}"));
        info.current_text_value = Some(text.to_owned());
        info
    });
    response
}
