//! The frame every app's template shares: a header, an options bar, tools, side panels and a footer, with the document
//! in the middle.

use craft_theme::ColorToken as T;
use egui::{Color32, Rect, Vec2, pos2, vec2};

use super::pen::{Flow, Pen, cut_bottom, cut_left, cut_right, cut_top};
use crate::model::parts::Kind;

/// The bars of one app.
pub(super) struct Bars {
    pub id: &'static str,
    pub menus: &'static [&'static str],
    /// The main button.
    pub act: &'static str,
    /// What the footer says.
    pub foot: &'static str,
}

/// Draws the header and the footer. Returns what is between them.
pub(super) fn bars(pen: &mut Pen<'_>, bars: &Bars) -> Rect {
    let mut area = pen.area;
    let head = cut_top(&mut area, 34.0);
    pen.fill(head, T::SurfaceChrome);
    pen.rules(head, [false, true, false, false]);
    pen.part(Kind::Header, head);
    let mut flow = Flow::new(head.shrink2(vec2(12.0, 0.0)), 14.0);
    let icon = flow.take(vec2(18.0, 18.0));
    pen.app(icon, bars.id);
    pen.button_end(&mut flow, bars.act, true);
    for menu in bars.menus {
        let rect = flow.take(vec2(pen.measure(menu, false) + 1.0, 16.0));
        pen.words(rect, menu, T::TextNormal, false);
    }
    let foot = cut_bottom(&mut area, 24.0);
    pen.fill(foot, T::SurfaceChrome);
    pen.rules(foot, [true, false, false, false]);
    pen.part(Kind::Header, foot);
    pen.quiet(foot.shrink2(vec2(12.0, 4.0)), bars.foot);
    area
}

/// Draws the bar of options under the header. Its content goes along the line returned.
pub(super) fn options(pen: &mut Pen<'_>, area: &mut Rect) -> Flow {
    let bar = cut_top(area, 40.0);
    pen.fill(bar, T::SurfacePanel);
    pen.rules(bar, [false, true, false, false]);
    pen.part(Kind::Panel, bar);
    Flow::new(bar.shrink2(vec2(12.0, 0.0)), 10.0)
}

/// Draws the column of tools on the left; the second one is in use.
pub(super) fn tools(pen: &mut Pen<'_>, area: &mut Rect, names: &[&'static str]) {
    let bar = cut_left(area, 40.0);
    pen.fill(bar, T::SurfacePanel);
    pen.rules(bar, [false, false, false, true]);
    pen.part(Kind::Panel, bar);
    for (i, name) in names.iter().enumerate() {
        let rect = Rect::from_min_size(bar.min + vec2(7.0, 7.0 + 30.0 * i as f32), Vec2::splat(26.0));
        pen.tool_at(rect, name, i == 1);
    }
}

/// Which side a panel is on.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Side {
    Left,
    Right,
}

/// Draws a side panel. Its content goes down the column returned.
pub(super) fn side(pen: &mut Pen<'_>, area: &mut Rect, side: Side) -> Rect {
    let width = (if side == Side::Left { 180.0_f32 } else { 214.0 }).min(pen.area.width() * 0.32);
    let panel = if side == Side::Left { cut_left(area, width) } else { cut_right(area, width) };
    pen.fill(panel, T::SurfacePanel);
    pen.rules(panel, [false, false, side == Side::Right, side == Side::Left]);
    pen.part(Kind::Panel, panel);
    panel
}

/// Fills the middle, where the document is, and returns it less `pad` all round.
pub(super) fn canvas(pen: &mut Pen<'_>, area: Rect, pad: f32) -> Rect {
    pen.fill(area, T::SurfaceCanvas);
    pen.part(Kind::Canvas, area);
    area.shrink(pad)
}

/// The largest rectangle of `ratio` (width to height) in the middle of `area`, at most `most` wide.
pub(super) fn fit(area: Rect, ratio: f32, most: f32) -> Rect {
    let width = area.width().min(most).min(area.height() * ratio).max(0.0);
    Rect::from_center_size(area.center(), vec2(width, width / ratio))
}

/// One headed section of a side panel: rows are taken off the top of `rest`, and [`end`](Section::end) rules it off.
pub(super) struct Section {
    /// Where the next row goes.
    pub rest: Rect,
}

impl Section {
    /// Starts a section at the top of `column`.
    pub(super) fn new(pen: &mut Pen<'_>, column: Rect, title: &str) -> Section {
        let mut rest = column.shrink2(vec2(12.0, 0.0));
        rest.min.y += 12.0;
        let mut section = Section { rest };
        let row = section.row(16.0);
        pen.title(row, title);
        section
    }

    /// The next row, `height` high.
    pub(super) fn row(&mut self, height: f32) -> Rect {
        let row = Rect::from_min_size(self.rest.min, vec2(self.rest.width(), height));
        self.rest.min.y += height + 9.0;
        row
    }

    /// A labelled slider.
    pub(super) fn line(&mut self, pen: &mut Pen<'_>, name: &str, value: f32) {
        let mut row = self.row(16.0);
        let label = cut_left(&mut row, 52.0);
        pen.quiet(label, name);
        row.min.x += 8.0;
        pen.slider(row, value);
    }

    /// A row of colour swatches.
    pub(super) fn swatches(&mut self, pen: &mut Pen<'_>, colors: &[u32]) {
        let mut flow = Flow::new(self.row(16.0), 8.0);
        for color in colors {
            pen.swatch(&mut flow, hex(*color));
        }
    }

    /// Rows of names of which row `on` is chosen, each after `icon` when there is one.
    pub(super) fn list(&mut self, pen: &mut Pen<'_>, names: &[&str], on: usize, icon: Option<&'static str>) {
        for (i, name) in names.iter().enumerate() {
            let row = Rect::from_min_size(self.rest.min, vec2(self.rest.width(), 28.0));
            self.rest.min.y += 28.0;
            if i == on {
                pen.chosen(row);
            }
            let ink = if i == on { T::TextOnSelected } else { T::TextNormal };
            let mut flow = Flow::new(row.shrink2(vec2(8.0, 0.0)), 8.0);
            if let Some(icon) = icon {
                pen.small(&mut flow, icon, ink);
            }
            pen.words(flow.rest, name, ink, false);
        }
        self.rest.min.y += 9.0;
    }

    /// Ends the section with a line and returns the rest of `column`.
    pub(super) fn end(self, pen: &mut Pen<'_>, column: Rect) -> Rect {
        let y = self.rest.top() + 3.0;
        pen.rules(Rect::from_min_max(column.min, pos2(column.right(), y)), [false, true, false, false]);
        column.with_min_y(y)
    }
}

/// A fixed colour by its hex digits.
pub(super) fn hex(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

/// Lines of made-up text down `area`, `n` of them.
pub(super) fn text_lines(pen: &mut Pen<'_>, area: &mut Rect, n: usize) {
    for i in 0..n {
        let share = [1.0, 0.96, 0.98, 0.62].get(i % 4).copied().unwrap_or(1.0);
        let row = cut_top(area, 16.0);
        pen.paper(Rect::from_min_size(row.min, vec2(row.width() * share, 7.0)), Color32::from_black_alpha(62));
    }
}
