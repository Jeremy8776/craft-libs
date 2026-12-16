//! What opens over the page: menus, dialogs, and the message at the bottom that says what just happened.

use std::time::Duration;

use egui::{
    Align, Align2, Area, Context, CornerRadius, Id, Layout, Margin, Modal, Order, Popup, PopupCloseBehavior, Rect, Response, Role, ScrollArea, Sense,
    Ui, WidgetInfo, accesskit, pos2, vec2,
};
use web_time::Instant;

use super::icons;
use super::tokens::Palette;
use super::widgets::{Weight, frame, icon_button, label, text_at};

/// How long a message stays.
const TOAST_TIME: Duration = Duration::from_secs(5);

/// The rows of a menu: each item's text and whether it deletes something; an empty text is a line between groups.
/// The row `current` has a tick. Returns the row clicked.
pub fn menu_rows(ui: &mut Ui, items: &[(&str, bool)], current: Option<usize>) -> Option<usize> {
    let p = Palette::get(ui.ctx());
    let mut clicked = None;
    let width = ui.available_width();
    for (i, (text, deletes)) in items.iter().enumerate() {
        if text.is_empty() {
            let (line, _) = ui.allocate_exact_size(vec2(width, 9.0), Sense::hover());
            ui.painter().hline(line.x_range(), line.center().y, Palette::hairline(p.divider));
            continue;
        }
        let (rect, response) = ui.allocate_exact_size(vec2(width, 38.0), Sense::click());
        if response.hovered() || response.has_focus() {
            ui.painter().rect_filled(rect, CornerRadius::ZERO, p.hover);
        }
        let ink = if *deletes { p.bad } else { p.ink };
        text_at(ui.painter(), pos2(rect.left() + 14.0, rect.center().y), Align2::LEFT_CENTER, text, 13.0, Weight::Regular, ink);
        if current == Some(i) {
            let tick = Rect::from_center_size(pos2(rect.right() - 22.0, rect.center().y), vec2(16.0, 16.0));
            icons::paint(ui.painter(), "check", tick, p.link);
        }
        response.widget_info(|| match current {
            Some(current) => WidgetInfo::selected(Role::MenuItemRadio, true, current == i, *text),
            None => WidgetInfo::labeled(Role::MenuItem, true, *text),
        });
        if response.clicked() {
            clicked = Some(i);
            ui.close();
        }
    }
    clicked
}

/// The menu of `button`: it opens with a click on the button and closes with a choice, Escape or a click outside.
/// Returns the row clicked.
pub fn menu(button: &Response, items: &[(&str, bool)], current: Option<usize>) -> Option<usize> {
    let p = Palette::get(&button.ctx);
    let widest = items
        .iter()
        .map(|(text, _)| button.ctx.fonts_mut(|f| f.layout_no_wrap((*text).to_owned(), egui::FontId::proportional(13.0), p.ink).size().x))
        .fold(0.0, f32::max);
    let width = (widest + 62.0).max(200.0).max(button.rect.width());
    let shown = Popup::menu(button)
        .gap(4.0)
        .width(width)
        .frame(frame(p.pop, p.line_pop, Margin::ZERO))
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            ui.set_width(width);
            ScrollArea::vertical().max_height(360.0).show(ui, |ui| menu_rows(ui, items, current)).inner
        });
    shown.and_then(|shown| shown.inner)
}

/// An open dialog's parts.
#[derive(Debug)]
pub struct Dialog;

impl Dialog {
    /// The body, with the dialog's margins, scrolled where it is taller than the window.
    pub fn body<R>(ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> R {
        let height = (ui.ctx().content_rect().height() - 190.0).max(160.0);
        ScrollArea::vertical()
            .max_height(height)
            .show(ui, |ui| egui::Frame::new().inner_margin(Margin::symmetric(24, 20)).show(ui, content).inner)
            .inner
    }

    /// The row of buttons at the bottom. They are added from the right, the main action first.
    pub fn buttons<R>(ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> R {
        super::widgets::row_rule(ui);
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 68.0), Sense::hover());
        let mut row = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink2(vec2(24.0, 16.0))).layout(Layout::right_to_left(Align::Center)));
        row.spacing_mut().item_spacing.x = 12.0;
        content(&mut row)
    }
}

/// A dialog over the page with `title`, `width` wide. Returns the content's result, and whether it was closed with its
/// button, Escape or a click outside.
pub fn dialog<R>(ctx: &Context, title: &str, width: f32, content: impl FnOnce(&mut Ui) -> R) -> (R, bool) {
    let p = Palette::get(ctx);
    let id = Id::unique(("themecraft-dialog", title));
    let modal = Modal::new(id).backdrop_color(p.scrim).frame(frame(p.surface, p.line_pop, Margin::ZERO));
    let shown = modal.show(ctx, |ui| {
        ui.set_width(width.min(ctx.content_rect().width() - 32.0));
        ui.ctx().accesskit_node_builder(ui.unique_id(), |node| {
            node.set_role(Role::Dialog);
            node.set_label(title);
        });
        let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), 60.0), Sense::hover());
        let mut row = ui.new_child(egui::UiBuilder::new().max_rect(head.shrink2(vec2(24.0, 0.0))).layout(Layout::right_to_left(Align::Center)));
        let close = icon_button(&mut row, "close", "Close", 32.0, false).clicked();
        row.with_layout(Layout::left_to_right(Align::Center), |ui| label(ui, title, 17.0, Weight::Bold, p.ink));
        super::widgets::row_rule(ui);
        (content(ui), close)
    });
    let dismissed = shown.should_close();
    let (inner, close) = shown.inner;
    (inner, close || dismissed)
}

/// A message at the bottom of the window that goes by itself.
#[derive(Clone, Debug, Default)]
pub struct Toast(Option<(String, Instant)>);

impl Toast {
    /// Shows `text` in place of any message before it.
    pub fn say(&mut self, text: impl Into<String>) {
        self.0 = Some((text.into(), Instant::now()));
    }

    /// The message on screen.
    pub fn text(&self) -> Option<&str> {
        self.0.as_ref().map(|(text, _)| text.as_str())
    }

    /// Draws the message while its time lasts.
    pub fn show(&mut self, ctx: &Context) {
        let Some((text, since)) = &self.0 else { return };
        let age = since.elapsed();
        if age >= TOAST_TIME {
            self.0 = None;
            return;
        }
        ctx.request_repaint_after(TOAST_TIME - age);
        let p = Palette::get(ctx);
        Area::new(Id::unique("themecraft-toast")).order(Order::Tooltip).anchor(Align2::CENTER_BOTTOM, vec2(0.0, -28.0)).interactable(false).show(
            ctx,
            |ui| {
                frame(p.pop, p.line_pop, Margin::symmetric(18, 13)).show(ui, |ui| {
                    let response = ui.add(egui::Label::new(super::widgets::rich(text.as_str(), 13.0, Weight::Regular, p.ink)).extend());
                    announce(&response);
                });
            },
        );
    }
}

/// Has assistive technology read the label `response` when its text changes, wherever the focus is.
pub fn announce(response: &Response) {
    response.ctx.accesskit_node_builder(response.id, |node| node.set_live(accesskit::Live::Polite));
}
