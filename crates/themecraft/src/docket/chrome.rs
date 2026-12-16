//! The window's own frame: the top bar moves it, three buttons minimise, maximise and close it, and its edges resize
//! it. Behaves as the ArtCraft Launcher's does.

use egui::viewport::ResizeDirection;
use egui::{
    Align2, Color32, Context, CornerRadius, CursorIcon, Id, LayerId, Order, Rect, Role, Sense, Stroke, StrokeKind, Ui, ViewportCommand, WidgetInfo,
    pos2, vec2,
};

use super::tokens::Palette;

/// The height of the top bar.
pub const BAR_HEIGHT: f32 = 62.0;
/// The width of each window button.
const BUTTON_WIDTH: f32 = 46.0;
/// How far from the window's edge a press resizes it.
const EDGE: f32 = 5.0;
/// Half the size of a window button's mark.
const MARK: f32 = 5.0;

fn is_maximized(ctx: &Context) -> bool {
    ctx.input(|i| i.viewport().maximized.unwrap_or(false) || i.viewport().fullscreen.unwrap_or(false))
}

/// Lets the empty parts of `bar` move the window; a double click maximises it. Call it before the bar's own controls,
/// which then take their presses first.
pub fn title_bar_drag(ui: &Ui, bar: Rect) {
    let top = if is_maximized(ui.ctx()) { 0.0 } else { EDGE };
    let rect = Rect::from_min_max(bar.min + vec2(0.0, top), bar.max);
    let response = ui.interact(rect, ui.scope_id().with("title-bar"), Sense::CLICK | Sense::DRAG);
    if response.drag_started_by(egui::PointerButton::Primary) {
        ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
    }
    if response.double_clicked() {
        let maximized = ui.ctx().input(|i| i.viewport().maximized.unwrap_or(false));
        ui.ctx().send_viewport_cmd(ViewportCommand::Maximized(!maximized));
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum WindowButton {
    Minimize,
    Size,
    Close,
}

/// The three window buttons at the right end of `bar`. Returns how much width they take.
pub fn window_buttons(ui: &Ui, bar: Rect) -> f32 {
    let maximized = ui.ctx().input(|i| i.viewport().maximized.unwrap_or(false));
    for (i, button) in [WindowButton::Close, WindowButton::Size, WindowButton::Minimize].into_iter().enumerate() {
        let right = bar.right() - i as f32 * BUTTON_WIDTH;
        let rect = Rect::from_min_max(pos2(right - BUTTON_WIDTH, bar.top()), pos2(right, bar.bottom() - 1.0));
        if window_button(ui, button, rect, maximized) {
            ui.ctx().send_viewport_cmd(match button {
                WindowButton::Minimize => ViewportCommand::Minimized(true),
                WindowButton::Size => ViewportCommand::Maximized(!maximized),
                WindowButton::Close => ViewportCommand::Close,
            });
        }
    }
    3.0 * BUTTON_WIDTH
}

fn window_button(ui: &Ui, button: WindowButton, rect: Rect, maximized: bool) -> bool {
    let p = Palette::get(ui.ctx());
    // Below the resize band, so the window's edge stays reachable; maximised, the button reaches the corner.
    let band = if is_maximized(ui.ctx()) { 0.0 } else { EDGE };
    let hit = Rect::from_min_max(rect.min + vec2(0.0, band), rect.max - vec2(if button == WindowButton::Close { band } else { 0.0 }, 0.0));
    let response = ui.interact(hit, ui.scope_id().with(button), Sense::click());
    let (fill, ink) = match (button, response.hovered()) {
        (WindowButton::Close, true) => (Color32::from_rgb(0xC4, 0x2B, 0x1C), Color32::WHITE),
        (_, true) => (p.hover, p.ink),
        (_, false) => (Color32::TRANSPARENT, p.ink),
    };
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::ZERO, fill);
    let (c, stroke) = (rect.center(), Stroke::new(1.0, ink));
    let square = |at: Rect| painter.rect_stroke(at, CornerRadius::ZERO, stroke, StrokeKind::Inside);
    let name = match button {
        WindowButton::Minimize => {
            painter.hline(c.x - MARK..=c.x + MARK, c.y, stroke);
            "Minimise"
        }
        WindowButton::Size if maximized => {
            square(Rect::from_min_size(c + vec2(-MARK, 2.0 - MARK), vec2(2.0 * MARK - 2.0, 2.0 * MARK - 2.0)));
            painter.hline(c.x - MARK + 2.0..=c.x + MARK, c.y - MARK, stroke);
            painter.vline(c.x + MARK, c.y - MARK..=c.y + MARK - 2.0, stroke);
            "Restore"
        }
        WindowButton::Size => {
            square(Rect::from_center_size(c, vec2(2.0 * MARK, 2.0 * MARK)));
            "Maximise"
        }
        WindowButton::Close => {
            painter.line_segment([c + vec2(-MARK, -MARK), c + vec2(MARK, MARK)], stroke);
            painter.line_segment([c + vec2(-MARK, MARK), c + vec2(MARK, -MARK)], stroke);
            "Close"
        }
    };
    if response.has_focus() {
        painter.rect_stroke(rect.shrink(3.0), CornerRadius::ZERO, Stroke::new(2.0, p.link), StrokeKind::Inside);
    }
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
    let clicked = response.clicked();
    response.on_hover_text(name);
    clicked
}

/// A hairline round the window, and resizing from its edges and corners.
pub fn window_edges(ctx: &Context) {
    if is_maximized(ctx) {
        return;
    }
    let p = Palette::get(ctx);
    let window = ctx.content_rect();
    ctx.layer_painter(LayerId::new(Order::Foreground, Id::unique("window-border"))).rect_stroke(
        window,
        CornerRadius::ZERO,
        Palette::hairline(p.line),
        StrokeKind::Inside,
    );
    // Above every layer, so nothing near the edge takes a resize's press.
    let bands = [
        window.with_max_y(window.top() + EDGE),
        window.with_min_y(window.bottom() - EDGE),
        window.with_max_x(window.left() + EDGE),
        window.with_min_x(window.right() - EDGE),
    ];
    for (i, band) in bands.into_iter().enumerate() {
        egui::Area::new(Id::unique(("window-edge", i)))
            .order(Order::Tooltip)
            .movable(false)
            .constrain(false)
            .pivot(Align2::LEFT_TOP)
            .fixed_pos(band.min)
            .show(ctx, |ui| ui.allocate_response(band.size(), Sense::CLICK));
    }
    let Some(at) = ctx.input(|i| i.pointer.hover_pos()).filter(|at| window.contains(*at)) else { return };
    if let Some((direction, cursor)) = edge_at(window, at) {
        ctx.set_cursor_icon(cursor);
        if ctx.input(|i| i.pointer.primary_pressed()) {
            ctx.send_viewport_cmd(ViewportCommand::BeginResize(direction));
        }
    }
}

/// The edge or corner of `window` that `at` is on. A corner takes a little of each edge next to it.
fn edge_at(window: Rect, at: egui::Pos2) -> Option<(ResizeDirection, CursorIcon)> {
    use CursorIcon as C;
    use ResizeDirection as D;
    let side = |from_low: f32, from_high: f32, reach: f32| -> i8 {
        if from_low < reach {
            -1
        } else if from_high < reach {
            1
        } else {
            0
        }
    };
    let (left, right, top, bottom) = (at.x - window.left(), window.right() - at.x, at.y - window.top(), window.bottom() - at.y);
    let near = (side(left, right, EDGE), side(top, bottom, EDGE));
    if near == (0, 0) {
        return None;
    }
    let (x, y) = (side(left, right, 3.0 * EDGE), side(top, bottom, 3.0 * EDGE));
    let (x, y) = if x != 0 && y != 0 { (x, y) } else { near };
    Some(match (x, y) {
        (-1, -1) => (D::NorthWest, C::ResizeNorthWest),
        (1, -1) => (D::NorthEast, C::ResizeNorthEast),
        (-1, 1) => (D::SouthWest, C::ResizeSouthWest),
        (1, 1) => (D::SouthEast, C::ResizeSouthEast),
        (0, -1) => (D::North, C::ResizeNorth),
        (0, _) => (D::South, C::ResizeSouth),
        (-1, _) => (D::West, C::ResizeWest),
        _ => (D::East, C::ResizeEast),
    })
}
