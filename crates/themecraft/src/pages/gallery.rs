//! The template gallery: the app a theme is designed on, and for a new theme the look it starts from. A theme is made
//! only once a template is chosen, so looking at the templates and leaving makes nothing.

use craft_theme::Mode;
use egui::{CornerRadius, Rect, ScrollArea, Sense, Ui, vec2};

use super::{card_button, column, grid, looks, mode_for, paragraph, rail, row, row_end, thumb, thumb_height};
use crate::app::App;
use crate::docket::{Btn, Palette, Weight, drop_button, label, menu, paint_app, paint_icon};
use crate::model::app_name;
use crate::templates::{LAUNCHER, ids};

/// The height of a template's caption.
const CAPTION: f32 = 50.0;

impl App {
    /// The gallery in `rect`: for a new theme, or for the open one.
    pub(crate) fn gallery(&mut self, ui: &mut Ui, rect: Rect) {
        let mut page = column(ui, "gallery", rect);
        let width = page.available_width();
        ScrollArea::vertical().auto_shrink(false).show(&mut page, |ui| {
            egui::Frame::new().inner_margin(rail(width)).show(ui, |ui| self.gallery_content(ui));
        });
    }

    fn gallery_content(&mut self, ui: &mut Ui) {
        let p = Palette::get(ui.ctx());
        let view = self.studio.view();
        let (theme, look) = match &view {
            Some(view) => (view.theme.clone(), view.look.clone()),
            None => (self.new_look.clone(), self.new_look.clone()),
        };
        let current = self.template();
        let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), 50.0), Sense::hover());
        let mut end = row_end(ui, "gallery-look", head, 12.0);
        if !current.is_empty() && Btn::new("Cancel").flat().height(34.0).show(&mut end).clicked() {
            self.editor.gallery = false;
        }
        let drop = drop_button(&mut end, "Look", &look.name, 170.0, 34.0, None);
        self.look_menu(&drop, look.id.as_str());
        label(&mut end, "Look", 13.0, Weight::Regular, p.muted);
        let mut text = column(ui, "gallery-head", head.with_max_x(end.min_rect().left() - 20.0));
        label(&mut text, "Choose a template", 20.0, Weight::Bold, p.ink);
        text.add_space(4.0);
        let about = "This is the app you design on. Your theme works in every app, and you can change template at any time.";
        label(&mut text, about, 13.0, Weight::Regular, p.muted);
        ui.add_space(24.0);
        if self.making {
            paragraph(ui, "Making your theme", 13.0, p.muted);
        }
        let skin = self.skins.of(&theme, mode_for(&theme, self.editor.mode), &self.studio.packs, &self.studio.app_sets);
        let templates: Vec<&'static str> = ids().collect();
        let mut chosen = None;
        grid(
            ui,
            &templates,
            |width| thumb_height(width) + CAPTION,
            |ui, rect, id| {
                ui.painter().rect_filled(rect, CornerRadius::ZERO, p.surface);
                let picture = rect.with_max_y(rect.top() + thumb_height(rect.width()));
                thumb(ui, picture, &skin, id);
                ui.painter().hline(rect.x_range(), picture.bottom(), Palette::hairline(p.line));
                let caption = rect.with_min_y(picture.bottom()).shrink2(vec2(14.0, 0.0));
                let mut line = row(ui, ("caption", *id), caption, 12.0);
                let (icon, _) = line.allocate_exact_size(vec2(26.0, 26.0), Sense::hover());
                if *id == LAUNCHER {
                    paint_icon(line.painter(), "layout_grid", icon.shrink(5.0), p.ink);
                } else {
                    paint_app(line.painter(), id, icon);
                }
                label(&mut line, app_name(id), 14.0, Weight::Semibold, p.ink);
                let on = current == **id;
                if on {
                    label(&mut row_end(ui, ("in-use", *id), caption, 0.0), "In use", 13.0, Weight::Regular, p.muted);
                }
                if card_button(ui, rect, ("template", *id), app_name(id), on).clicked() {
                    chosen = Some(*id);
                }
            },
        );
        if let Some(id) = chosen {
            if view.is_some() {
                self.studio.set_template(id);
                self.editor.gallery = false;
            } else {
                self.create_on(id);
            }
        }
    }

    /// The menu of looks under `button`: for the open theme, or for the one about to be made.
    pub(crate) fn look_menu(&mut self, button: &egui::Response, current: &str) {
        let (looks, at) = looks(current);
        let items: Vec<(&str, bool)> = looks.iter().map(|look| (look.name.as_str(), false)).collect();
        let Some(look) = menu(button, &items, at).and_then(|at| looks.get(at)) else { return };
        if self.studio.open_id().is_some() {
            self.studio.set_look(look.id.as_str());
        } else {
            self.new_look = std::sync::Arc::new(look.clone());
        }
        self.editor.mode = mode_for(look, self.editor.mode);
    }

    /// The template of the open theme; empty when it has none yet.
    pub(crate) fn template(&self) -> String {
        self.studio.open_id().map(|id| self.studio.settings.get().note(id).template).unwrap_or_default()
    }

    /// Makes a new theme on template `id`, unless one is being made already.
    pub(crate) fn create_on(&mut self, id: &str) {
        if !self.making {
            self.making = true;
            self.editor.mode = mode_for(&self.new_look, Mode::Dark);
            self.studio.create(&self.new_look, id);
        }
    }
}
