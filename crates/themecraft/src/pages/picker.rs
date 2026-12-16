//! The colour control of the popup: a square of shades, a strip of hues and the hex value.

use craft_theme::{Hsb, Lab, Mode, Rgba, Srgba};
use craft_ui_contract::style::rgba_color;
use egui::epaint::Vertex;
use egui::{Color32, CornerRadius, Key, Mesh, Pos2, Rect, Response, Role, Sense, Shape, Stroke, Ui, WidgetInfo, pos2, vec2};

use crate::docket::{Palette, focus_ring, hold_arrows, outline};
use crate::model::keys::ColorKey;

/// How far one arrow key moves the shade, and the hue in degrees.
const STEP: (f32, f32) = (0.02, 2.0);

/// The colour being chosen, and where every colour it changes started.
#[derive(Debug, Default)]
pub(super) struct Picker {
    keys: Vec<ColorKey>,
    mode: Option<Mode>,
    from: Vec<Rgba>,
    /// Kept apart from the colour itself, because a grey has no hue of its own.
    now: Option<Hsb>,
    pub(super) hex: String,
}

fn shown(hsb: Hsb) -> Rgba {
    Srgba::from_hsb(hsb).to_rgba()
}

impl Picker {
    /// Follows `keys`, whose colours in `mode` are `values` now. An undo or a change made elsewhere starts it again.
    pub(super) fn follow(&mut self, keys: &[ColorKey], mode: Mode, values: &[Rgba]) {
        let Some(first) = values.first().copied() else { return };
        let same = self.keys == keys && self.mode == Some(mode) && self.now.is_some_and(|now| shown(now) == first);
        if same {
            return;
        }
        let mut now = Srgba::from(first).to_hsb();
        if let Some(held) = self.now.filter(|_| now.s == 0.0) {
            now.h = held.h;
        }
        self.keys = keys.to_vec();
        self.mode = Some(mode);
        self.from = values.to_vec();
        self.now = Some(now);
        self.hex = first.to_hex();
    }

    /// The colour of key number `i` when the first is `color`: the same one, or with `apart` moved by as much as the
    /// first one moved from where it started.
    pub(super) fn moved(&self, i: usize, color: Rgba, apart: bool) -> Rgba {
        let (Some(first), Some(own)) = (self.from.first(), self.from.get(i)) else { return color };
        if i == 0 || !apart {
            return color;
        }
        let [to, first, own] = [color, *first, *own].map(|color| Srgba::from(color).to_lab());
        let lab = Lab { l: (own.l + to.l - first.l).clamp(0.0, 100.0), a: own.a + to.a - first.a, b: own.b + to.b - first.b };
        Srgba::from_lab(lab).to_rgba()
    }

    /// Takes a colour typed as hex.
    pub(super) fn typed(&mut self, color: Rgba) {
        let mut next = Srgba::from(color).to_hsb();
        if let Some(held) = self.now.filter(|_| next.s == 0.0) {
            next.h = held.h;
        }
        self.now = Some(next);
    }

    /// Draws the square and the strip. Returns the square's response and the new colour when it changed.
    pub(super) fn show(&mut self, ui: &mut Ui) -> (Response, Option<Rgba>) {
        let start = self.now.unwrap_or(Hsb { h: 0.0, s: 0.0, b: 0.0 });
        let mut now = start;
        let square = shade(ui, &mut now);
        ui.add_space(10.0);
        hue(ui, &mut now);
        self.now = Some(now);
        let changed = now != start;
        if changed {
            self.hex = shown(now).to_hex();
        }
        (square, changed.then(|| shown(now)))
    }
}

/// A rectangle whose corners have `colors`: top left, top right, bottom left, bottom right.
fn gradient(rect: Rect, colors: [Color32; 4]) -> Shape {
    let mut mesh = Mesh::default();
    let corners = [rect.left_top(), rect.right_top(), rect.left_bottom(), rect.right_bottom()];
    mesh.vertices = corners.into_iter().zip(colors).map(|(pos, color)| Vertex { pos, uv: egui::epaint::WHITE_UV, color }).collect();
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(2, 1, 3);
    Shape::mesh(mesh)
}

/// Where the pointer presses on `response`.
fn pressed(response: &Response) -> Option<Pos2> {
    response.interact_pointer_pos().filter(|_| response.is_pointer_button_down_on() || response.dragged())
}

fn presses(ui: &Ui, more: Key, less: Key) -> f32 {
    ui.input(|i| i.num_presses(more) as f32 - i.num_presses(less) as f32)
}

fn shade(ui: &mut Ui, now: &mut Hsb) -> Response {
    let p = Palette::get(ui.ctx());
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 128.0), Sense::click_and_drag());
    if let Some(at) = pressed(&response) {
        now.s = ((at.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
        now.b = 1.0 - ((at.y - rect.top()) / rect.height()).clamp(0.0, 1.0);
    }
    if response.has_focus() {
        hold_arrows(ui, response.id);
        now.s = (now.s + STEP.0 * presses(ui, Key::ArrowRight, Key::ArrowLeft)).clamp(0.0, 1.0);
        now.b = (now.b + STEP.0 * presses(ui, Key::ArrowUp, Key::ArrowDown)).clamp(0.0, 1.0);
    }
    let pure = rgba_color(shown(Hsb { h: now.h, s: 1.0, b: 1.0 }));
    let painter = ui.painter();
    painter.add(gradient(rect, [Color32::WHITE, pure, Color32::WHITE, pure]));
    painter.add(gradient(rect, [Color32::TRANSPARENT, Color32::TRANSPARENT, Color32::BLACK, Color32::BLACK]));
    outline(painter, rect, p.line_control);
    let dot = pos2(rect.left() + now.s * rect.width(), rect.top() + (1.0 - now.b) * rect.height());
    let mark = Rect::from_center_size(dot, vec2(12.0, 12.0));
    painter.rect_stroke(mark, CornerRadius::ZERO, Stroke::new(1.0, Color32::BLACK), egui::StrokeKind::Outside);
    painter.rect_stroke(mark, CornerRadius::ZERO, Stroke::new(2.0, Color32::WHITE), egui::StrokeKind::Inside);
    focus_ring(ui, &response, rect);
    let value = shown(*now).to_hex();
    response.widget_info(|| {
        let mut info = WidgetInfo::labeled(Role::Slider, true, "Shade, arrow keys change it");
        info.current_text_value = Some(value.clone());
        info
    });
    response.on_hover_cursor(egui::CursorIcon::Crosshair)
}

fn hue(ui: &mut Ui, now: &mut Hsb) {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 16.0), Sense::click_and_drag());
    if let Some(at) = pressed(&response) {
        now.h = ((at.x - rect.left()) / rect.width()).clamp(0.0, 1.0) * 359.0;
    }
    if response.has_focus() {
        hold_arrows(ui, response.id);
        let steps = presses(ui, Key::ArrowRight, Key::ArrowLeft) + presses(ui, Key::ArrowUp, Key::ArrowDown);
        now.h = (now.h + STEP.1 * steps).clamp(0.0, 359.0);
    }
    let strip = rect.shrink2(vec2(0.0, 3.0));
    let sixth = strip.width() / 6.0;
    let painter = ui.painter();
    for i in 0..6_u8 {
        let [from, to] = [i, i + 1].map(|at| rgba_color(shown(Hsb { h: f32::from(at) * 60.0, s: 1.0, b: 1.0 })));
        let part = Rect::from_min_size(strip.min + vec2(f32::from(i) * sixth, 0.0), vec2(sixth, strip.height()));
        painter.add(gradient(part, [from, to, from, to]));
    }
    let knob = Rect::from_center_size(pos2(rect.left() + now.h / 359.0 * rect.width(), rect.center().y), vec2(8.0, 16.0));
    painter.rect_filled(knob, CornerRadius::ZERO, Color32::WHITE);
    outline(painter, knob, Color32::BLACK);
    focus_ring(ui, &response, rect);
    let degrees = f64::from(now.h.round());
    response.widget_info(|| WidgetInfo::slider(true, degrees, "Hue"));
}
