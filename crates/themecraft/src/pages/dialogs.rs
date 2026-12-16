//! The questions asked over the page: which apps use a theme, whether to delete one, which version of a theme to keep,
//! and Settings.

use std::collections::BTreeSet;

use craft_theme::ThemeId;
use egui::{Align, Align2, Context, CornerRadius, Layout, Rect, Role, Sense, Ui, WidgetInfo, pos2, vec2};

use super::{paragraph, row, row_end};
use crate::app::App;
use crate::docket::{
    Btn, Dialog as Window, Palette, Weight, dialog, focus_ring, label, link, outline, paint_app, paint_icon, row_rule, segments, text_at,
};
use crate::model::studio::Clash;
use crate::model::{APPS, app_name, theme_of, users_of};

/// The dialog that is open.
#[derive(Clone, Debug)]
pub(crate) enum Dialog {
    /// Which apps use a theme; `on` is the answer so far.
    Use { id: ThemeId, on: BTreeSet<&'static str> },
    /// Whether to delete a theme.
    Delete(ThemeId),
    /// ThemeCraft's own settings.
    Settings,
}

impl App {
    /// Shows the open dialog, if there is one.
    pub(crate) fn dialogs(&mut self, ctx: &Context) {
        if let Some(clash) = self.studio.clash() {
            self.conflict_dialog(ctx, clash);
            return;
        }
        let Some(open) = self.dialog.take() else { return };
        let still = match open {
            Dialog::Use { id, on } => self.use_dialog(ctx, id, on),
            Dialog::Delete(id) => self.delete_dialog(ctx, id),
            Dialog::Settings => self.settings_dialog(ctx),
        };
        self.dialog = self.dialog.take().or(still);
    }

    fn use_dialog(&mut self, ctx: &Context, id: ThemeId, mut on: BTreeSet<&'static str>) -> Option<Dialog> {
        let theme = self.studio.theme(&id)?;
        let p = Palette::get(ctx);
        let (done, closed) = dialog(ctx, &format!("Use {} in", theme.name), 640.0, |ui| {
            Window::body(ui, |ui| {
                let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), 18.0), Sense::hover());
                label(&mut row(ui, "head", line, 0.0), "Apps on this PC", 13.0, Weight::Semibold, p.ink);
                let all = on.len() == APPS.len();
                if link(&mut row_end(ui, "all", line, 0.0), if all { "Clear all" } else { "Choose all" }).clicked() {
                    on = if all { BTreeSet::new() } else { APPS.iter().map(|(app, _)| *app).collect() };
                }
                ui.add_space(8.0);
                for pair in APPS.chunks(2) {
                    let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), 50.0), Sense::hover());
                    let width = (line.width() - 8.0) / 2.0;
                    for (i, (app, _)) in pair.iter().enumerate() {
                        let rect = Rect::from_min_size(line.min + vec2(i as f32 * (width + 8.0), 0.0), vec2(width, 50.0));
                        let chosen = on.contains(app);
                        if self.app_pick(ui, rect, app, &id, chosen) && !on.remove(app) {
                            on.insert(app);
                        }
                    }
                    ui.add_space(8.0);
                }
                ui.add_space(4.0);
                let some = !on.is_empty() && on.len() < APPS.len();
                let note = if some {
                    "Apps cannot have a theme of their own yet. Your choice is saved for the update that adds it. To change your apps now, choose all."
                } else {
                    "The launcher and every app that is up to date change at once, and again when you edit this theme."
                };
                paragraph(ui, note, 13.0, if some { p.ink } else { p.muted });
            });
            Window::buttons(ui, |ui| {
                let done = Btn::new("Done").primary().show(ui).clicked();
                let cancel = Btn::new("Cancel").flat().show(ui).clicked();
                if done { Some(true) } else { cancel.then_some(false) }
            })
        });
        if done == Some(true) {
            self.studio.use_in(&id, &on);
        }
        (done.is_none() && !closed).then_some(Dialog::Use { id, on })
    }

    /// One app to choose, with the theme it shows now when that is another one.
    fn app_pick(&self, ui: &Ui, rect: Rect, app: &'static str, id: &ThemeId, chosen: bool) -> bool {
        let p = Palette::get(ui.ctx());
        let other = theme_of(&self.studio.client, app).filter(|other| other != id && *other != ThemeId::suite_default());
        let other = other.and_then(|other| self.studio.theme(&other)).map(|other| other.name.clone());
        let response = ui.interact(rect, ui.scope_id().with(("app", app)), Sense::click());
        let fill = if chosen {
            p.chosen
        } else if response.hovered() {
            p.hover
        } else {
            p.surface
        };
        let painter = ui.painter_at(rect.expand(3.0));
        painter.rect_filled(rect, CornerRadius::ZERO, fill);
        outline(&painter, rect, if chosen { p.accent } else { p.line });
        paint_app(&painter, app, Rect::from_center_size(pos2(rect.left() + 25.0, rect.center().y), vec2(26.0, 26.0)));
        let x = rect.left() + 50.0;
        let note = other.map(|name| format!("{} {name}", if chosen { "Replaces" } else { "Now" }));
        let text = painter.with_clip_rect(rect.with_max_x(rect.right() - 36.0));
        match &note {
            Some(note) => {
                text_at(&text, pos2(x, rect.center().y - 1.0), Align2::LEFT_BOTTOM, app_name(app), 13.0, Weight::Regular, p.ink);
                text_at(&text, pos2(x, rect.center().y + 1.0), Align2::LEFT_TOP, note, 12.0, Weight::Regular, p.subtle);
            }
            None => drop(text_at(&text, pos2(x, rect.center().y), Align2::LEFT_CENTER, app_name(app), 13.0, Weight::Regular, p.ink)),
        }
        if chosen {
            paint_icon(&painter, "check", Rect::from_center_size(pos2(rect.right() - 20.0, rect.center().y), vec2(16.0, 16.0)), p.link);
        }
        focus_ring(ui, &response, rect);
        let name = [app_name(app).to_owned()].into_iter().chain(note).collect::<Vec<_>>().join(", ");
        response.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, chosen, &name));
        response.clicked()
    }

    fn delete_dialog(&mut self, ctx: &Context, id: ThemeId) -> Option<Dialog> {
        let theme = self.studio.theme(&id)?;
        let p = Palette::get(ctx);
        let users = users_of(&self.studio.client, &id);
        let back = match users.len() {
            0 => String::new(),
            n if n == APPS.len() => "All your apps will go back to the standard ArtCraft theme. ".to_owned(),
            _ => {
                let names = users.iter().map(|app| app_name(app)).collect::<Vec<_>>().join(", ");
                format!("{names} will go back to the standard ArtCraft theme. ")
            }
        };
        let (answer, closed) = dialog(ctx, &format!("Delete {}?", theme.name), 520.0, |ui| {
            Window::body(ui, |ui| paragraph(ui, format!("This deletes it from this PC. {back}You cannot undo this."), 13.0, p.ink));
            Window::buttons(ui, |ui| {
                let delete = Btn::new("Delete theme").color(p.bad).show(ui).clicked();
                let cancel = Btn::new("Cancel").flat().show(ui).clicked();
                if delete { Some(true) } else { cancel.then_some(false) }
            })
        });
        if answer == Some(true) {
            self.studio.delete(&id);
        }
        (answer.is_none() && !closed).then_some(Dialog::Delete(id))
    }

    fn settings_dialog(&mut self, ctx: &Context) -> Option<Dialog> {
        let light = self.studio.settings.get().light;
        let (chosen, closed) = dialog(ctx, "Settings", 640.0, |ui| {
            Window::body(ui, |ui| {
                let chosen = setting(ui, "ThemeCraft looks", "The app itself, not your theme.", |ui| {
                    segments(ui, "ThemeCraft looks", &[(true, "Light", true), (false, "Dark", true)], Some(light), 36.0, None)
                });
                row_rule(ui);
                setting(ui, "craft.ing", "Publishing is not available in ThemeCraft yet. You can export a theme as a file.", |_| ());
                chosen
            })
        });
        if let Some(light) = chosen {
            self.studio.settings.update(|settings| settings.light = light);
        }
        (!closed).then_some(Dialog::Settings)
    }

    /// The open theme's file changed while it was being edited here.
    fn conflict_dialog(&mut self, ctx: &Context, clash: Clash) {
        let p = Palette::get(ctx);
        let (title, text, other) = match clash {
            Clash::Theme => (
                "This theme was changed somewhere else",
                "Another app or window saved this theme while you were editing it here. Choose the version to keep.",
                "Use the other version",
            ),
            Clash::Drawings => (
                "These icons were changed somewhere else",
                "Another app or window saved this theme's icons while you were editing them here. Keep your version, or leave it unsaved for now.",
                "Not now",
            ),
        };
        let (answer, _) = dialog(ctx, title, 520.0, |ui| {
            Window::body(ui, |ui| paragraph(ui, text, 13.0, p.ink));
            Window::buttons(ui, |ui| {
                let mine = Btn::new("Keep my version").primary().show(ui).clicked();
                let theirs = Btn::new(other).flat().show(ui).clicked();
                if mine { Some(true) } else { theirs.then_some(false) }
            })
        });
        if let Some(mine) = answer {
            self.studio.resolve(mine);
        }
    }
}

/// One setting: its name, what it does, and its control at the end of the row.
fn setting<R>(ui: &mut Ui, name: &str, about: &str, control: impl FnOnce(&mut Ui) -> R) -> R {
    let p = Palette::get(ui.ctx());
    let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), 62.0), Sense::hover());
    let mut end = row_end(ui, (name, "control"), line, 0.0);
    let result = control(&mut end);
    let right = end.min_rect().left().min(line.right());
    let mut text = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(name)
            .max_rect(Rect::from_min_max(pos2(line.left(), line.top() + 13.0), pos2(right - 12.0, line.bottom())))
            .layout(Layout::top_down(Align::Min)),
    );
    label(&mut text, name, 13.0, Weight::Semibold, p.ink);
    label(&mut text, about, 12.0, Weight::Regular, p.muted);
    result
}
