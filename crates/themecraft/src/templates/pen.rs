//! What a template is drawn with: the theme's colours, corners and icons, and the parts drawn so far.
//!
//! Everything takes scene units. [`Flow`] lays things out along a line and [`cut_top`] and its kin take a strip off an
//! area, which is all the layout a template needs.

use craft_theme::ColorToken as T;
use craft_theme::{Edge, KnobShape, WellShape};
use craft_ui_contract::style::rgba_color;
use egui::{Align2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2, pos2, vec2};

use super::art;
use super::skin::Skin;
use crate::docket::{FULL, bold, regular};
use crate::model::parts::{Kind, Part};

/// The size of a template's text.
const TEXT: f32 = 12.0;

/// A part as it was drawn: what it is and where, in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed {
    /// The part.
    pub part: Part,
    /// Where it is on the screen.
    pub rect: Rect,
}

/// Takes `size` off the top of `area`.
pub(super) fn cut_top(area: &mut Rect, size: f32) -> Rect {
    let cut = area.with_max_y((area.top() + size).min(area.bottom()));
    area.min.y = cut.bottom();
    cut
}

/// Takes `size` off the bottom of `area`.
pub(super) fn cut_bottom(area: &mut Rect, size: f32) -> Rect {
    let cut = area.with_min_y((area.bottom() - size).max(area.top()));
    area.max.y = cut.top();
    cut
}

/// Takes `size` off the left of `area`.
pub(super) fn cut_left(area: &mut Rect, size: f32) -> Rect {
    let cut = area.with_max_x((area.left() + size).min(area.right()));
    area.min.x = cut.right();
    cut
}

/// Takes `size` off the right of `area`.
pub(super) fn cut_right(area: &mut Rect, size: f32) -> Rect {
    let cut = area.with_min_x((area.right() - size).max(area.left()));
    area.max.x = cut.left();
    cut
}

/// A line of things, centred on it, each `gap` after the last.
pub(super) struct Flow {
    /// What is left of the line.
    pub rest: Rect,
    gap: f32,
}

impl Flow {
    pub(super) fn new(rest: Rect, gap: f32) -> Flow {
        Flow { rest, gap }
    }

    /// Room for something `size` large at the start of what is left.
    pub(super) fn take(&mut self, size: Vec2) -> Rect {
        let rect = Rect::from_min_size(pos2(self.rest.left(), self.rest.center().y - size.y / 2.0), size);
        self.rest.min.x = rect.right() + self.gap;
        rect
    }

    /// Room for something `size` large at the end of what is left.
    pub(super) fn take_end(&mut self, size: Vec2) -> Rect {
        let rect = Rect::from_min_size(pos2(self.rest.right() - size.x, self.rest.center().y - size.y / 2.0), size);
        self.rest.max.x = rect.left() - self.gap;
        rect
    }
}

/// A template being drawn.
pub struct Pen<'a> {
    painter: Painter,
    origin: Pos2,
    scale: f32,
    skin: &'a Skin,
    /// The whole scene, in scene units.
    pub(super) area: Rect,
    pub(super) placed: Vec<Placed>,
    pub(super) tool: Option<&'static str>,
}

impl<'a> Pen<'a> {
    pub(super) fn new(painter: &Painter, rect: Rect, scale: f32, skin: &'a Skin) -> Pen<'a> {
        let scale = scale.max(0.01);
        let painter = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
        painter.rect_filled(rect, 0.0, skin.color(T::SurfaceBackground));
        let area = Rect::from_min_size(Pos2::ZERO, rect.size() / scale);
        Pen { painter, origin: rect.min, scale, skin, area, placed: Vec::new(), tool: None }
    }

    fn at(&self, at: Pos2) -> Pos2 {
        self.origin + at.to_vec2() * self.scale
    }

    fn rect(&self, rect: Rect) -> Rect {
        Rect::from_min_max(self.at(rect.min), self.at(rect.max))
    }

    fn corner(&self, rect: Rect, radius: f32) -> CornerRadius {
        let most = rect.width().min(rect.height()).max(0.0) / 2.0;
        CornerRadius::same((radius.min(most) * self.scale).round().clamp(0.0, 255.0) as u8)
    }

    /// A hairline that stays visible, and thin, at every scale.
    fn hairline(&self, color: Color32) -> Stroke {
        Stroke::new(self.scale.clamp(0.5, 1.0), color)
    }

    /// Draws only inside `rect` until [`unclip`](Self::unclip) gets back what this returns.
    pub(super) fn clip(&mut self, rect: Rect) -> Rect {
        let old = self.painter.clip_rect();
        self.painter.set_clip_rect(self.rect(rect).intersect(old));
        old
    }

    /// Ends a [`clip`](Self::clip).
    pub(super) fn unclip(&mut self, old: Rect) {
        self.painter.set_clip_rect(old);
    }

    /// Lists `part` at `rect`, where it shows.
    pub(super) fn part(&mut self, part: impl Into<Part>, rect: Rect) {
        let rect = self.rect(rect).intersect(self.painter.clip_rect());
        if rect.is_positive() {
            self.placed.push(Placed { part: part.into(), rect });
        }
    }

    pub(super) fn fill(&mut self, rect: Rect, token: T) {
        self.painter.rect_filled(self.rect(rect), 0.0, self.skin.color(token));
    }

    /// A fill in a fixed colour: part of a document, not of the app.
    pub(super) fn paper(&mut self, rect: Rect, color: Color32) {
        self.painter.rect_filled(self.rect(rect), 0.0, color);
    }

    fn rounded(&mut self, rect: Rect, radius: f32, fill: T, line: Option<T>) {
        let (at, corner) = (self.rect(rect), self.corner(rect, radius));
        self.painter.rect_filled(at, corner, self.skin.color(fill));
        if let Some(line) = line {
            self.painter.rect_stroke(at, corner, self.hairline(self.skin.color(line)), StrokeKind::Inside);
        }
    }

    /// A line on the edges of `rect` the flags name: top, bottom, left, right.
    pub(super) fn rules(&mut self, rect: Rect, [top, bottom, left, right]: [bool; 4]) {
        let (r, stroke) = (self.rect(rect), self.hairline(self.skin.color(T::LineDivider)));
        let half = stroke.width / 2.0;
        for (on, y) in [(top, r.top() + half), (bottom, r.bottom() - half)] {
            if on {
                self.painter.hline(r.x_range(), y, stroke);
            }
        }
        for (on, x) in [(left, r.left() + half), (right, r.right() - half)] {
            if on {
                self.painter.vline(x, r.y_range(), stroke);
            }
        }
    }

    /// A stroke through `points`, in the colour of `token`.
    pub(super) fn path(&mut self, points: &[Pos2], token: T, width: f32) {
        let points = points.iter().map(|at| self.at(*at)).collect();
        self.painter.line(points, Stroke::new((width * self.scale).max(0.5), self.skin.color(token)));
    }

    fn font(&self, size: f32, strong: bool) -> FontId {
        FontId::new(size * self.scale, if strong { bold() } else { regular() })
    }

    /// The width of `text` in scene units.
    pub(super) fn measure(&self, text: &str, strong: bool) -> f32 {
        self.painter.layout_no_wrap(text.to_owned(), self.font(TEXT, strong), Color32::WHITE).size().x / self.scale
    }

    /// Text in a fixed colour, as in a document.
    pub(super) fn ink(&mut self, at: Pos2, anchor: Align2, text: &str, size: f32, strong: bool, color: Color32) {
        self.painter.text(self.at(at), anchor, text, self.font(size, strong), color);
    }

    /// Text in the colour of `token`, cut off at the end of `rect`.
    pub(super) fn words(&mut self, rect: Rect, text: &str, token: T, strong: bool) {
        let old = self.clip(rect.expand2(vec2(0.0, 4.0)));
        self.ink(rect.left_center(), Align2::LEFT_CENTER, text, TEXT, strong, self.skin.color(token));
        self.unclip(old);
    }

    /// Text in the middle of `rect`.
    pub(super) fn words_in(&mut self, rect: Rect, text: &str, token: T) {
        self.ink(rect.center(), Align2::CENTER_CENTER, text, TEXT, false, self.skin.color(token));
    }

    /// A heading, which is the Text part.
    pub(super) fn title(&mut self, rect: Rect, text: &str) {
        let rect = rect.with_max_x(rect.right().min(rect.left() + self.measure(text, true) + 1.0));
        self.words(rect, text, T::TextNormal, true);
        self.part(Kind::Text, rect);
    }

    /// A label in the quiet colour.
    pub(super) fn quiet(&mut self, rect: Rect, text: &str) {
        self.words(rect, text, T::TextMuted, false);
        self.part(Kind::Quiet, rect.with_max_x(rect.right().min(rect.left() + self.measure(text, false))));
    }

    /// A label in the quiet colour, next on the line.
    pub(super) fn quiet_in(&mut self, flow: &mut Flow, text: &str) {
        let rect = flow.take(vec2(self.measure(text, false) + 1.0, 16.0));
        self.quiet(rect, text);
    }

    fn glyph(&mut self, rect: Rect, name: &'static str, token: T) {
        self.skin.icon(&self.painter, name, self.rect(rect), self.skin.color(token));
    }

    /// A small icon before some text.
    pub(super) fn small(&mut self, flow: &mut Flow, name: &'static str, token: T) {
        let rect = flow.take(vec2(14.0, 14.0));
        self.glyph(rect, name, token);
        self.part(Part { kind: Kind::Icon, tail: name }, rect);
    }

    /// A tool, next on the line; `on` is the one in use.
    pub(super) fn tool(&mut self, flow: &mut Flow, name: &'static str, on: bool) {
        let rect = flow.take(vec2(26.0, 26.0));
        self.tool_at(rect, name, on);
    }

    /// A tool in `rect`.
    pub(super) fn tool_at(&mut self, rect: Rect, name: &'static str, on: bool) {
        if on {
            self.rounded(rect, self.skin.tokens.shape.radius.control, T::StateSelected, None);
            self.tool = Some(name);
        }
        self.glyph(rect.shrink(5.0), name, if on { T::TextOnSelected } else { T::TextNormal });
        self.part(if on { Kind::Tool.into() } else { Part { kind: Kind::Icon, tail: name } }, rect);
    }

    /// A button across `rect`; `main` is the main one of the screen.
    pub(super) fn button_at(&mut self, rect: Rect, text: &str, main: bool) {
        let (fill, line, ink) =
            if main { (T::AccentStrong, T::AccentStrong, T::TextOnStrong) } else { (T::SurfaceControl, T::LineControlEdge, T::TextNormal) };
        let radius = self.skin.tokens.shape.radius.button;
        self.rounded(rect, radius, fill, Some(line));
        if let Edge::Bevel { light, dark, width } = self.skin.tokens.shape.edge {
            let (r, width) = (self.rect(rect).shrink(self.scale), (width * self.scale).max(0.5));
            let inset = f32::from(self.corner(rect, radius).nw) * 0.6;
            self.painter.hline(r.left() + inset..=r.right() - inset, r.top() + width / 2.0, Stroke::new(width, rgba_color(light)));
            self.painter.hline(r.left() + inset..=r.right() - inset, r.bottom() - width / 2.0, Stroke::new(width, rgba_color(dark)));
        }
        self.words_in(rect, text, ink);
        self.part(if main { Kind::Primary } else { Kind::Button }, rect);
    }

    /// The size of a button that says `text`.
    pub(super) fn button_size(&self, text: &str) -> Vec2 {
        vec2(self.measure(text, false) + 26.0, 26.0)
    }

    /// A standard button, next on the line.
    pub(super) fn button(&mut self, flow: &mut Flow, text: &str) {
        let rect = flow.take(self.button_size(text));
        self.button_at(rect, text, false);
    }

    /// A button at the end of the line.
    pub(super) fn button_end(&mut self, flow: &mut Flow, text: &str, main: bool) {
        let rect = flow.take_end(self.button_size(text));
        self.button_at(rect, text, main);
    }

    /// A text box `width` wide, next on the line.
    pub(super) fn field(&mut self, flow: &mut Flow, text: &str, width: f32) {
        let rect = flow.take(vec2(width, 26.0));
        self.field_at(rect);
        self.words(rect.shrink2(vec2(8.0, 0.0)), text, T::TextNormal, false);
    }

    fn field_at(&mut self, rect: Rect) {
        self.rounded(rect, self.skin.tokens.shape.radius.control, T::SurfaceSunken, Some(T::LineControlEdge));
        self.part(Kind::Field, rect);
    }

    /// A search box `width` wide, next on the line.
    pub(super) fn search(&mut self, flow: &mut Flow, text: &str, width: f32) {
        let rect = flow.take(vec2(width, 26.0));
        self.field_at(rect);
        let mut inner = Flow::new(rect.shrink2(vec2(8.0, 0.0)), 6.0);
        self.small(&mut inner, "search", T::TextNormal);
        self.words(inner.rest, text, T::TextFaint, false);
    }

    /// A slider across `rect` at `value` percent.
    pub(super) fn slider(&mut self, rect: Rect, value: f32) {
        let rect = Rect::from_center_size(rect.center(), vec2(rect.width(), 14.0));
        let y = rect.center().y;
        let line = |to: f32| Rect::from_min_max(pos2(rect.left(), y - 1.5), pos2(to, y + 1.5));
        let x = rect.left() + rect.width() * value / 100.0;
        let pill = self.skin.tokens.shape.radius.pill;
        self.rounded(line(rect.right()), pill, T::SurfaceSunken, None);
        self.rounded(line(x), pill, T::AccentSolid, None);
        let (size, radius) = match self.skin.tokens.shape.knob {
            KnobShape::Tab => (vec2(7.0, 13.0), 1.0),
            KnobShape::Round => (vec2(12.0, 12.0), 6.0),
        };
        self.rounded(Rect::from_center_size(pos2(x, y), size), radius, T::SurfaceKnob, Some(T::LineControlEdge));
        self.part(Kind::Slider, rect);
    }

    /// The mark of the current time on a timeline, in the accent colour; it counts as a slider.
    pub(super) fn marker(&mut self, rect: Rect) {
        self.fill(rect, T::AccentSolid);
        self.part(Kind::Slider, rect.expand2(vec2(2.0, 0.0)));
    }

    /// The fill of a chosen row or item.
    pub(super) fn chosen(&mut self, rect: Rect) {
        self.rounded(rect, self.skin.tokens.shape.radius.control, T::StateSelected, None);
        self.part(Kind::Selected, rect);
    }

    /// The frame of a card.
    pub(super) fn card(&mut self, rect: Rect) {
        self.rounded(rect, self.skin.tokens.shape.radius.surface, T::SurfacePanel, Some(T::LineBorder));
        self.part(Kind::Card, rect);
    }

    /// A colour swatch, next on the line.
    pub(super) fn swatch(&mut self, flow: &mut Flow, color: Color32) {
        let rect = flow.take(vec2(16.0, 16.0));
        let radius = match self.skin.tokens.shape.wells {
            WellShape::Round => 8.0,
            WellShape::Square => self.skin.tokens.shape.radius.sm,
        };
        let (at, corner) = (self.rect(rect), self.corner(rect, radius));
        self.painter.rect_filled(at, corner, color);
        self.painter.rect_stroke(at, corner, self.hairline(self.skin.color(T::LineControlEdge)), StrokeKind::Inside);
        self.part(Kind::Swatch, rect);
    }

    /// A clip on a timeline.
    pub(super) fn clip_bar(&mut self, rect: Rect, kind: Kind) {
        let token = match kind {
            Kind::Voice => T::DataSeries3,
            Kind::Music => T::DataSeries6,
            _ => T::DataSeries5,
        };
        self.rounded(rect, self.skin.tokens.shape.radius.control, token, None);
        self.part(kind, rect);
    }

    /// The picture of app `app`.
    pub(super) fn app(&mut self, rect: Rect, app: &'static str) {
        if let Some(texture) = self.skin.picture(self.painter.ctx(), app) {
            self.painter.image(texture.id(), self.rect(rect), FULL, Color32::WHITE);
        }
        self.part(Part { kind: Kind::AppIcon, tail: app }, rect);
    }

    /// Landscape `n` across `rect`.
    pub(super) fn picture(&mut self, rect: Rect, n: usize) {
        art::landscape(&self.painter, self.rect(rect), n);
    }
}
