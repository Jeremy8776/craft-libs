//! All colours: every colour of the theme in one list, for the parts a template does not show and for people who know
//! the name they want.

use craft_theme::Mode;
use egui::{Align2, CornerRadius, Margin, Rect, ScrollArea, Sense, Ui, pos2, vec2};

use super::{column, paragraph, row, row_end};
use crate::app::App;
use crate::docket::{Btn, Palette, Weight, icon_button, label, outline, row_rule, search_field, text_at};
use crate::model::editing::View;
use crate::model::keys::ColorKey;

impl App {
    pub(crate) fn colours_panel(&mut self, ui: &mut Ui, rect: Rect, view: &View) {
        let p = Palette::get(ui.ctx());
        ui.painter().rect_filled(rect, CornerRadius::ZERO, p.surface);
        outline(ui.painter(), rect, p.line);
        let mut panel = column(ui, "colours", rect.shrink2(vec2(16.0, 13.0)));
        let width = panel.available_width();
        let (head, _) = panel.allocate_exact_size(vec2(width, 30.0), Sense::hover());
        label(&mut row(&mut panel, "title", head, 0.0), "All colours", 15.0, Weight::Bold, p.ink);
        if icon_button(&mut row_end(&mut panel, "close", head, 0.0), "close", "Close All colours", 30.0, false).clicked() {
            self.studio.settings.update(|settings| settings.colours = false);
        }
        panel.add_space(10.0);
        search_field(&mut panel, "find-colour", "Find a colour", &mut self.editor.find, width, 34.0, "");
        panel.add_space(10.0);
        let mode = if self.editor.mode == Mode::Dark { "dark" } else { "light" };
        label(&mut panel, format!("You are changing {mode}."), 13.0, Weight::Regular, p.muted);
        panel.add_space(4.0);
        let wanted = self.editor.find.trim().to_lowercase();
        let all = self.editor.every || !wanted.is_empty();
        let mut keys = ColorKey::main();
        if all {
            keys.extend(ColorKey::rest());
        }
        keys.retain(|key| key.name().to_lowercase().contains(&wanted));
        let list = panel.available_rect_before_wrap();
        // The bar of a scrolled list stands in the panel's margin, clear of the colours.
        let mut list = column(&mut panel, "list", list.with_max_x(rect.right() - 2.0));
        ScrollArea::vertical().auto_shrink(false).show(&mut list, |ui| {
            egui::Frame::new().inner_margin(Margin { right: 14, ..Margin::ZERO }).show(ui, |ui| {
                for key in &keys {
                    self.colour_row(ui, *key, view);
                }
                if keys.is_empty() {
                    paragraph(ui, "No colour matches.", 13.0, p.muted);
                }
                if !all {
                    ui.add_space(14.0);
                    let width = ui.available_width();
                    if Btn::new("Show every colour").width(width).show(ui).clicked() {
                        self.editor.every = true;
                    }
                }
            });
        });
    }

    fn colour_row(&mut self, ui: &mut Ui, key: ColorKey, view: &View) {
        let p = Palette::get(ui.ctx());
        let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::hover());
        if !ui.is_rect_visible(line.expand(200.0)) {
            row_rule(ui);
            return;
        }
        let name = key.name();
        let mut end = row_end(ui, ("colour", key), line, 4.0);
        self.well(&mut end, key, view);
        let mode = self.editor.mode;
        if key.is_own(&view.choices, mode) && icon_button(&mut end, "refresh", &format!("Put {name} back"), 28.0, true).clicked() {
            self.studio.change("Put back", false, |choices| key.set(choices, mode, None));
        }
        let text = ui.painter().with_clip_rect(line.with_max_x(line.right() - 148.0).intersect(ui.clip_rect()));
        let hint = key.hint();
        if hint.is_empty() {
            text_at(&text, pos2(line.left(), line.center().y), Align2::LEFT_CENTER, &name, 13.0, Weight::Semibold, p.ink);
        } else {
            text_at(&text, pos2(line.left(), line.center().y), Align2::LEFT_BOTTOM, &name, 13.0, Weight::Semibold, p.ink);
            text_at(&text, pos2(line.left(), line.center().y + 1.0), Align2::LEFT_TOP, hint, 12.0, Weight::Regular, p.muted);
        }
        row_rule(ui);
    }
}
