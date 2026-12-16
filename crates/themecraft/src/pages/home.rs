//! Home: create a theme, then the themes on this PC. Themes published on craft.ing get their own group once the app
//! can publish; until then the group says so.

use std::collections::BTreeSet;

use craft_theme::{Mode, ThemeId};
use egui::{CornerRadius, Key, Modifiers, Rect, ScrollArea, Sense, Ui, pos2, vec2};

use super::{Dialog, card_back, card_button, column, empty, grid, mode_for, paragraph, rail, row, row_end, thumb, thumb_height};
use crate::app::App;
use crate::docket::{BAR_HEIGHT, Btn, Palette, Weight, icon_button, label, menu, paint_app, search_field, segments, title_bar_drag, window_buttons};
use crate::model::settings::edited_words;
use crate::model::{APPS, app_name, users_of};

/// The templates Home offers to start on at once.
const QUICK: [&str; 3] = ["photocraft", "wordcraft", "filmcraft"];
/// The height of a card under its thumbnail.
const CARD_BODY: f32 = 138.0;

/// Which groups Home shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Show {
    #[default]
    All,
    Saved,
    Published,
}

/// What Home remembers while the app runs.
#[derive(Debug, Default)]
pub(crate) struct Home {
    search: String,
    show: Show,
}

/// A theme as its card shows it.
struct Card {
    id: ThemeId,
    name: String,
    template: String,
    used: String,
    edited: String,
}

impl App {
    /// The cards of the themes whose name has the searched words.
    fn cards(&self) -> Vec<Card> {
        let wanted = self.home.search.trim().to_lowercase();
        let now = chrono::Local::now();
        let themes = self.studio.themes().into_iter().filter(|theme| theme.name.to_lowercase().contains(&wanted));
        themes
            .map(|theme| {
                let note = self.studio.settings.get().note(&theme.id);
                let users = users_of(&self.studio.client, &theme.id);
                let used = match users.len() {
                    0 => "Not used in an app yet".to_owned(),
                    n if n == APPS.len() => "Used in all apps".to_owned(),
                    _ => format!("Saved for {}", users.iter().map(|app| app_name(app)).collect::<Vec<_>>().join(", ")),
                };
                let edited = edited_words(note.edited, now);
                Card { id: theme.id.clone(), name: theme.name.clone(), template: note.template, used, edited }
            })
            .collect()
    }

    pub(crate) fn home_page(&mut self, ui: &mut Ui) {
        let whole = ui.max_rect();
        let bar = whole.with_max_y(whole.top() + BAR_HEIGHT);
        let total = self.studio.themes().len();
        self.home_bar(ui, bar, total > 0);
        let mut page = column(ui, "home", whole.with_min_y(bar.bottom()));
        let width = page.available_width();
        ScrollArea::vertical().auto_shrink(false).show(&mut page, |ui| {
            egui::Frame::new().inner_margin(rail(width)).show(ui, |ui| self.home_content(ui, total));
        });
    }

    fn home_bar(&mut self, ui: &mut Ui, bar: Rect, search: bool) {
        let p = Palette::get(ui.ctx());
        ui.painter().rect_filled(bar, CornerRadius::ZERO, p.top);
        ui.painter().hline(bar.x_range(), bar.bottom() - 0.5, Palette::hairline(p.line));
        title_bar_drag(ui, bar);
        let side = f32::from(rail(bar.width()).left);
        let mut start = row(ui, "brand", bar.with_min_x(bar.left() + side).with_max_x(bar.left() + side + 200.0), 0.0);
        let (logo, _) = start.allocate_exact_size(vec2(28.0, 28.0), Sense::hover());
        paint_app(start.painter(), "themecraft", logo);
        start.add_space(10.0);
        label(&mut start, "Theme", 17.0, Weight::Bold, p.ink);
        label(&mut start, "Craft", 17.0, Weight::Bold, p.link);
        if search {
            let width = (bar.width() - 620.0).clamp(160.0, 440.0);
            let at = Rect::from_center_size(bar.center(), vec2(width, 38.0));
            let mut middle = row(ui, "search", at, 0.0);
            let field = search_field(&mut middle, "home-search", "Search your themes", &mut self.home.search, width, 38.0, "Ctrl K");
            if field.changed() {
                self.home.show = Show::All;
            }
            if self.dialog.is_none() && ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::K)) {
                field.request_focus();
            }
        }
        let buttons = window_buttons(ui, bar);
        let mut end = row_end(ui, "settings", bar.with_max_x(bar.right() - buttons - 18.0), 12.0);
        if icon_button(&mut end, "settings", "Settings", 36.0, false).clicked() {
            self.dialog = Some(Dialog::Settings);
        }
    }

    fn home_content(&mut self, ui: &mut Ui, total: usize) {
        if total == 0 {
            // The search box is gone with the last theme, so its words must not keep Create theme away.
            self.home.search.clear();
        }
        let searching = !self.home.search.trim().is_empty();
        if !searching {
            self.start_panel(ui);
        }
        if total == 0 {
            ui.add_space(28.0);
            let text = if self.studio.is_listed() { "Your themes will show here." } else { "Looking for your themes" };
            empty(ui, text);
            return;
        }
        if !searching {
            ui.add_space(28.0);
        }
        let saved = format!("Saved on this PC {total}");
        let items = [(Show::All, "All", true), (Show::Saved, saved.as_str(), true), (Show::Published, "Published on craft.ing 0", true)];
        if let Some(show) = segments(ui, "Show", &items, Some(self.home.show), 36.0, None) {
            self.home.show = show;
        }
        let cards = self.cards();
        if cards.is_empty() {
            ui.add_space(20.0);
            self.no_match(ui);
            return;
        }
        if self.home.show != Show::Published {
            heading(ui, "Saved on this PC", cards.len(), "Only you can see these");
            grid(ui, &cards, |width| thumb_height(width) + CARD_BODY, |ui, rect, card| self.card(ui, rect, card));
        }
        if self.home.show == Show::Published || (self.home.show == Show::All && !searching) {
            heading(ui, "Published on craft.ing", 0, "Anyone can install these");
            empty(ui, "Publishing is not available in ThemeCraft yet. To share a theme now, choose Export file in its menu and send the file.");
        }
    }

    fn no_match(&mut self, ui: &mut Ui) {
        let p = Palette::get(ui.ctx());
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 160.0), Sense::hover());
        super::dashed(ui.painter(), rect, p.line_control, 1.0);
        let mut inner = column(ui, "no-match", rect.shrink2(vec2(24.0, 48.0)));
        inner.vertical_centered(|ui| {
            label(ui, format!("No theme matches \"{}\"", self.home.search.trim()), 13.0, Weight::Semibold, p.ink);
            ui.add_space(12.0);
            if Btn::new("Clear search").show(ui).clicked() {
                self.home.search.clear();
            }
        });
    }

    fn start_panel(&mut self, ui: &mut Ui) {
        let p = Palette::get(ui.ctx());
        let width = ui.available_width();
        let beside = width >= 960.0;
        let text_width = if beside { (width / 3.0).max(320.0) } else { width };
        let well_width = if beside { width - text_width } else { width };
        let quick = ((well_width - 40.0 - 32.0) / 3.0).floor();
        let well_height = thumb_height(quick) + 40.0 + 40.0;
        let text_height = 226.0;
        let height = if beside { well_height.max(text_height) } else { well_height + text_height };
        let (whole, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        let (text, well) = if beside {
            (whole.with_max_x(whole.left() + text_width), whole.with_min_x(whole.left() + text_width))
        } else {
            (whole.with_max_y(whole.top() + text_height), whole.with_min_y(whole.top() + text_height))
        };
        card_back(ui, whole);
        ui.painter().rect_filled(well.shrink(0.5), CornerRadius::ZERO, p.well);
        let edge = if beside { [well.left_top(), well.left_bottom()] } else { [well.left_top(), well.right_top()] };
        ui.painter().line_segment(edge, Palette::hairline(p.line));
        let mut inner = column(ui, "start", text.shrink(28.0));
        label(&mut inner, "Create a theme", 26.0, Weight::Bold, p.ink);
        inner.add_space(10.0);
        inner.scope(|ui| {
            ui.set_max_width(ui.available_width().min(360.0));
            paragraph(ui, "Choose an app to design on, then click anything in it to change its colour, icon or shape.", 14.0, p.muted);
        });
        let foot = text.shrink(28.0);
        let mut buttons = row(ui, "start-buttons", foot.with_min_y(foot.bottom() - 42.0), 12.0);
        if Btn::new("Create theme").primary().big().icon("plus").show(&mut buttons).clicked() {
            self.creating = true;
        }
        if Btn::new("Open a file").flat().big().show(&mut buttons).clicked() {
            self.studio.ask_for_file();
        }
        let look = self.new_look.clone();
        let skin = self.skins.of(&look, mode_for(&look, Mode::Dark), &self.studio.packs, &self.studio.app_sets);
        for (i, id) in QUICK.into_iter().enumerate() {
            let at = well.min + vec2(20.0 + i as f32 * (quick + 16.0), 20.0);
            let rect = Rect::from_min_size(at, vec2(quick, thumb_height(quick) + 40.0));
            ui.painter().rect_filled(rect, CornerRadius::ZERO, p.surface);
            let picture = rect.with_max_y(rect.top() + thumb_height(quick));
            thumb(ui, picture, &skin, id);
            let mut caption = row(ui, ("quick", i), rect.with_min_y(picture.bottom()).shrink2(vec2(12.0, 0.0)), 10.0);
            let (icon, _) = caption.allocate_exact_size(vec2(20.0, 20.0), Sense::hover());
            paint_app(caption.painter(), id, icon);
            label(&mut caption, app_name(id), 13.0, Weight::Semibold, p.ink);
            let name = format!("Create a theme on {}", app_name(id));
            if card_button(ui, rect, ("quick-button", i), &name, false).clicked() {
                self.create_on(id);
            }
        }
    }

    fn card(&mut self, ui: &mut Ui, rect: Rect, card: &Card) {
        let p = Palette::get(ui.ctx());
        card_back(ui, rect);
        let id = card.id.as_str();
        let shot = rect.with_max_y(rect.top() + thumb_height(rect.width()));
        if let Some(theme) = self.studio.theme(&card.id) {
            let skin = self.skins.of(&theme, mode_for(&theme, Mode::Dark), &self.studio.packs, &self.studio.app_sets);
            thumb(ui, shot, &skin, &card.template);
        }
        let mut open = card_button(ui, shot, ("shot", id), &format!("Edit {}", card.name), false).clicked();
        let body = Rect::from_min_max(pos2(rect.left(), shot.bottom()), rect.max).shrink2(vec2(16.0, 14.0));
        let texts = body.with_max_y(body.top() + 60.0);
        let mut lines = column(ui, ("lines", id), texts.with_max_x(texts.right() - 44.0));
        label(&mut lines, &card.name, 16.0, Weight::Semibold, p.ink);
        label(&mut lines, &card.used, 13.0, Weight::Regular, p.muted);
        label(&mut lines, &card.edited, 13.0, Weight::Regular, p.muted);
        let mut end = row_end(ui, ("more", id), texts, 0.0);
        let more = icon_button(&mut end, "more", &format!("More for {}", card.name), 32.0, false);
        let items = [("Use in apps", false), ("Make a copy", false), ("Export file", false), ("", false), ("Delete", true)];
        let mut use_in = false;
        match menu(&more, &items, None) {
            Some(0) => use_in = true,
            Some(1) => self.studio.copy(&card.id),
            Some(2) => self.studio.export(&card.id),
            Some(4) => self.dialog = Some(Dialog::Delete(card.id.clone())),
            _ => {}
        }
        let mut buttons = row(ui, ("buttons", id), body.with_min_y(body.bottom() - 36.0), 8.0);
        let half = ((body.width() - 8.0) / 2.0).floor();
        open |= Btn::new("Edit").flat().width(half).name(format!("Edit: {}", card.name)).show(&mut buttons).clicked();
        use_in |= Btn::new("Use in apps").width(half).name(format!("Use in apps: {}", card.name)).show(&mut buttons).clicked();
        if use_in {
            self.ask_use(&card.id);
        }
        if open {
            self.studio.open(&card.id);
        }
    }

    /// Asks which apps use theme `id`.
    pub(crate) fn ask_use(&mut self, id: &ThemeId) {
        let on: BTreeSet<&'static str> = users_of(&self.studio.client, id).into_iter().collect();
        self.dialog = Some(Dialog::Use { id: id.clone(), on });
    }
}

/// The heading of a group of `count` themes.
fn heading(ui: &mut Ui, title: &str, count: usize, hint: &str) {
    let p = Palette::get(ui.ctx());
    ui.add_space(24.0);
    let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), 20.0), Sense::hover());
    let mut start = row(ui, title, line, 6.0);
    label(&mut start, title, 15.0, Weight::Semibold, p.ink);
    label(&mut start, count.to_string(), 15.0, Weight::Regular, p.subtle);
    let mut end = row_end(ui, (title, "hint"), line, 0.0);
    label(&mut end, hint, 13.0, Weight::Regular, p.muted);
    ui.add_space(12.0);
}
