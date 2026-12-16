//! The popup for the chosen parts: the controls those parts have, and nothing else. A colour button opens the same
//! popup with one colour in it.

use std::sync::Arc;

use craft_theme::{Edge, EdgeSeed, KnobShape, Mode, ShapeSeed, ThemeDef, WellShape};
use craft_ui_contract::primitives::{IconSet, icon_names};
use craft_ui_contract::style::rgba_color;
use egui::{Area, CornerRadius, Id, Key, Margin, Modifiers, Order, Popup, Pos2, Rect, Response, Role, ScrollArea, Sense, Ui, WidgetInfo, pos2, vec2};

use super::picker::Picker;
use super::{paragraph, row, row_end};
use crate::app::App;
use crate::docket::{
    Btn, FULL, Palette, Slider, Weight, drop_button, focus_ring, frame, hex_field, icon_button, label, menu, outline, row_rule, search_field,
    segments,
};
use crate::model::choices::modes_of;
use crate::model::editing::View;
use crate::model::icons::{drawn_as, id_of, set_of};
use crate::model::keys::{ColorKey, capital};
use crate::model::parts::{Controls, Corner, Part, Pick, Role as ColorRole, controls, groups, icon_words};
use crate::templates::Skin;

/// The popup's width, and the width inside its sections.
const WIDTH: f32 = 296.0;
const INNER: f32 = WIDTH - 32.0;
/// How near the window's edge the popup goes.
const MARGIN: f32 = 12.0;
/// The button radius that means fully round, whatever the button's height.
const ROUND: f32 = 999.0;

/// Where a popup opens: beside `at`, or left of `left` when there is no room on the right.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Place {
    pub at: Pos2,
    pub left: f32,
    /// What opened it, which gets the keyboard back when it closes.
    pub from: Id,
    /// Whether the keyboard opened it, so that the popup takes it.
    pub keyboard: bool,
}

/// The open popup.
pub(crate) struct EditPopup {
    /// The parts it changes; empty for a single colour.
    pub parts: Vec<Part>,
    key: Option<ColorKey>,
    place: Place,
    pos: Pos2,
    size: egui::Vec2,
    /// Whether its controls are in two columns, because one is taller than the window.
    wide: bool,
    tab: usize,
    find: String,
    picker: Picker,
    /// Whether it was opened or changed in this frame, whose click then does not close it.
    fresh: bool,
    /// Whether Enter in its hex box said that it is done.
    done: bool,
    /// Whether its first control takes the keyboard.
    focus: bool,
    /// The icons of one set with none replaced, for the grid.
    plain: Option<(IconSet, Skin)>,
}

impl EditPopup {
    fn new(parts: Vec<Part>, key: Option<ColorKey>, place: Place, window: Rect) -> EditPopup {
        let beside = place.at.x + MARGIN;
        let x = if beside + WIDTH > window.right() - MARGIN { (place.left - WIDTH - MARGIN).max(window.left() + MARGIN) } else { beside };
        EditPopup {
            parts,
            key,
            place,
            pos: pos2(x, place.at.y - 40.0),
            size: vec2(WIDTH, 420.0),
            wide: false,
            tab: 0,
            find: String::new(),
            picker: Picker::default(),
            fresh: true,
            done: false,
            focus: place.keyboard,
            plain: None,
        }
    }

    fn controls(&self, shown: &[Part], tool: Option<&'static str>) -> Controls {
        match self.key {
            Some(key) => Controls {
                name: key.name(),
                who: key.hint().to_owned(),
                colours: vec![ColorRole { label: "Colour", keys: vec![(key, key.name())] }],
                ..Controls::default()
            },
            None => controls(&self.parts, &groups(shown), tool),
        }
    }

    /// Gives `response` the keyboard when the popup was opened with it and nothing in it has it yet.
    fn first(&mut self, response: &Response) {
        if std::mem::take(&mut self.focus) {
            response.request_focus();
        }
    }
}

/// The popup is drawn with what the open theme looks like now.
struct Shown<'a> {
    view: &'a View,
    skin: &'a Skin,
    mode: Mode,
}

impl App {
    /// Opens the popup for `parts`. With `keep`, parts are being added: an open popup stays where it is.
    pub(crate) fn choose(&mut self, parts: Vec<Part>, keep: bool, place: Place) {
        if parts.is_empty() {
            self.editor.popup = None;
            return;
        }
        let (shown, tool) = (self.editor.parts.clone(), self.editor.tool);
        match &mut self.editor.popup {
            Some(popup) if keep && !popup.parts.is_empty() => {
                let label = popup.controls(&shown, tool).colours.get(popup.tab).map(|role| role.label);
                popup.parts = parts;
                popup.tab = popup.controls(&shown, tool).colours.iter().position(|role| Some(role.label) == label).unwrap_or(0);
                popup.find.clear();
                popup.wide = false;
                popup.fresh = true;
            }
            held => {
                let place = Place { keyboard: place.keyboard && !keep, ..place };
                *held = Some(EditPopup::new(parts, None, place, self.window));
            }
        }
    }

    /// Opens the popup for one colour, under the button `swatch`.
    pub(crate) fn open_colour(&mut self, key: ColorKey, swatch: &Response) {
        let (left, at) = (swatch.rect.left(), pos2(swatch.rect.right(), swatch.rect.bottom() + 48.0));
        let place = Place { at, left, from: swatch.id, keyboard: swatch.interact_pointer_pos().is_none() };
        self.editor.popup = Some(EditPopup::new(Vec::new(), Some(key), place, self.window));
    }

    pub(crate) fn popup(&mut self, ui: &Ui) {
        let ctx = ui.ctx().clone();
        let (Some(view), Some(mut popup)) = (self.studio.view(), self.editor.popup.take()) else { return };
        // While parts are being added the popup lets clicks through, because it often covers the next part to add.
        let held = ctx.input(|i| i.modifiers.command || i.modifiers.ctrl || i.modifiers.shift);
        let adding = held && !popup.parts.is_empty() && !ctx.text_edit_focused();
        let window = ctx.content_rect();
        let low = (window.bottom() - popup.size.y - MARGIN).max(window.top() + MARGIN);
        let width = if popup.wide { 2.0 * WIDTH } else { WIDTH };
        let room = window.height() - 2.0 * MARGIN;
        let at = pos2(popup.pos.x.clamp(window.left(), (window.right() - width).max(window.left())), popup.pos.y.clamp(window.top() + MARGIN, low));
        let p = Palette::get(&ctx);
        let shown_controls = popup.controls(&self.editor.parts, self.editor.tool);
        let shown = Area::new(Id::unique("themecraft-edit-popup"))
            .order(Order::Foreground)
            .role(egui::accesskit::Role::Dialog)
            .accessible_name(shown_controls.name.clone())
            .interactable(!adding)
            .constrain(false)
            .fade_in(false)
            .fixed_pos(at)
            .show(&ctx, |ui| {
                if adding {
                    ui.set_opacity(0.3);
                }
                // An area offers its content no more than the size it had in the last frame, so it would never grow.
                ui.set_max_size(vec2(width, room));
                frame(p.pop, p.line_pop, Margin::ZERO).show(ui, |ui| {
                    ui.set_width(width);
                    let (close, moved) = head(ui, &shown_controls, width);
                    if moved != egui::Vec2::ZERO {
                        popup.pos = at + moved;
                    }
                    let height = (room - ui.min_rect().height()).max(120.0);
                    // Everything fits without scrolling from the window's least size up; the scroll area is for a
                    // window the system makes smaller.
                    let drawn = ScrollArea::vertical().max_height(height).show(ui, |ui| self.sections(ui, &mut popup, &shown_controls, &view));
                    if !popup.wide && drawn.content_size.y > height + 0.5 {
                        popup.wide = true;
                        ctx.request_discard("the popup needs two columns");
                    }
                    close
                })
            });
        let size = shown.response.rect.size();
        if size != popup.size {
            ctx.request_discard("the popup has another size");
        }
        popup.size = size;
        let outside = ctx
            .input(|i| i.pointer.primary_clicked().then(|| i.pointer.interact_pos()).flatten())
            .is_some_and(|click| !shown.response.rect.contains(click) && !self.editor.keep.iter().any(|rect| rect.contains(click)));
        let free = !self.editor.menu_open && !Popup::is_any_open(&ctx) && self.dialog.is_none();
        let escape = free && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
        let close = shown.inner.inner || popup.done || escape || (outside && !popup.fresh && !self.editor.menu_open);
        popup.fresh = false;
        if close {
            if popup.place.keyboard || escape {
                ctx.memory_mut(|memory| memory.request_focus(popup.place.from));
            }
            ctx.request_repaint();
        } else {
            self.editor.popup = Some(popup);
        }
    }

    fn sections(&mut self, ui: &mut Ui, popup: &mut EditPopup, has: &Controls, view: &View) {
        let (packs, sets) = self.drafts(view);
        let mode = self.editor.mode;
        let skin = self.skins.of(&view.theme, mode, &packs, &sets);
        let shown = Shown { view, skin: &skin, mode };
        if popup.wide {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.vertical(|ui| {
                    ui.set_width(WIDTH);
                    self.colour_part(ui, popup, has, &shown);
                });
                ui.vertical(|ui| {
                    ui.set_width(WIDTH);
                    self.icon_part(ui, popup, has, view);
                    self.other_parts(ui, popup, has, &shown);
                });
            });
            changed_parts(ui, popup, has, &shown);
        } else {
            self.icon_part(ui, popup, has, view);
            self.colour_part(ui, popup, has, &shown);
            changed_parts(ui, popup, has, &shown);
            self.other_parts(ui, popup, has, &shown);
        }
    }

    fn icon_part(&mut self, ui: &mut Ui, popup: &mut EditPopup, has: &Controls, view: &View) {
        if has.icon.is_some() || has.icon_set {
            section(ui, INNER, |ui| self.icon_section(ui, popup, has.icon, view));
        }
    }

    fn colour_part(&mut self, ui: &mut Ui, popup: &mut EditPopup, has: &Controls, shown: &Shown<'_>) {
        if !has.colours.is_empty() {
            section(ui, INNER, |ui| self.colour_section(ui, popup, has, shown));
        }
    }

    /// The corners, the shapes and the app picture.
    fn other_parts(&mut self, ui: &mut Ui, popup: &mut EditPopup, has: &Controls, shown: &Shown<'_>) {
        if !has.corners.is_empty() {
            section(ui, INNER, |ui| self.corner_section(ui, popup, &has.corners, shown));
        }
        for pick in &has.picks {
            section(ui, INNER, |ui| self.pick_section(ui, *pick, shown));
        }
        if let Some(app) = has.app {
            section(ui, INNER, |ui| self.app_section(ui, popup, app, shown));
        }
        if has.only_apps {
            section(ui, INNER, |ui| {
                let p = Palette::get(ui.ctx());
                paragraph(ui, "Each app icon has its own picture. Choose one app icon to change it.", 13.0, p.muted)
            });
        }
    }

    fn colour_section(&mut self, ui: &mut Ui, popup: &mut EditPopup, has: &Controls, shown: &Shown<'_>) {
        let p = Palette::get(ui.ctx());
        popup.tab = popup.tab.min(has.colours.len() - 1);
        let Some(role) = has.colours.get(popup.tab) else { return };
        if has.colours.len() > 1 {
            let tabs: Vec<(usize, &str, bool)> = has.colours.iter().enumerate().map(|(i, role)| (i, role.label, true)).collect();
            for line in tabs.chunks(4) {
                let width = INNER * line.len() as f32 / tabs.len().min(4) as f32;
                if let Some(tab) = segments(ui, "Colour to change", line, Some(popup.tab), 30.0, Some(width)) {
                    popup.tab = tab;
                }
            }
        } else {
            label(ui, role.label, 13.0, Weight::Semibold, p.ink);
        }
        ui.add_space(12.0);
        let Some(role) = has.colours.get(popup.tab) else { return };
        let keys: Vec<ColorKey> = role.keys.iter().map(|(key, _)| *key).collect();
        let value = |key: &ColorKey| key.value(&shown.skin.tokens, &shown.view.choices, shown.mode);
        let values: Vec<_> = keys.iter().map(value).collect();
        let many = keys.len() > 1;
        if many {
            let ways = [(false, "Same colour", true), (true, "Keep differences", true)];
            if let Some(together) = segments(ui, "How the colours change", &ways, Some(self.editor.together), 30.0, Some(INNER)) {
                self.editor.together = together;
            }
            ui.add_space(12.0);
        }
        popup.picker.follow(&keys, shown.mode, &values);
        let (square, mut next) = popup.picker.show(ui);
        popup.first(&square);
        ui.add_space(10.0);
        let (line, _) = ui.allocate_exact_size(vec2(INNER, 32.0), Sense::hover());
        let mut start = row(ui, "hex", line, 0.0);
        let first = next.or(values.first().copied()).unwrap_or(craft_theme::Rgba::BLACK);
        let mut hex = std::mem::take(&mut popup.picker.hex);
        let (field, typed) = hex_field(&mut start, "popup-hex", "Hex value", &mut hex, first);
        if field.lost_focus() {
            hex = typed.unwrap_or(first).to_hex();
            popup.done = ui.input(|i| i.key_pressed(Key::Enter));
        }
        popup.picker.hex = hex;
        if let Some(color) = typed.filter(|typed| *typed != first) {
            popup.picker.typed(color);
            next = Some(color);
        }
        let mut end = row_end(ui, "put-back", line, 8.0);
        let back = if many { "Put these colours back" } else { "Put this colour back" };
        if keys.iter().any(|key| key.is_own(&shown.view.choices, shown.mode)) && icon_button(&mut end, "refresh", back, 28.0, true).clicked() {
            self.studio.change("Put back", false, |choices| keys.iter().for_each(|key| key.set(choices, shown.mode, None)));
            return;
        }
        if modes_of(&shown.view.theme).len() > 1 && keys.iter().any(|key| key.by_mode()) {
            let mode = if shown.mode == Mode::Dark { "In dark only" } else { "In light only" };
            label(&mut end, mode, 13.0, Weight::Regular, p.muted);
        }
        if let Some(color) = next {
            let apart = self.editor.together;
            self.studio.change("Colour", true, |choices| {
                for (i, key) in keys.iter().enumerate() {
                    key.set(choices, shown.mode, Some(popup.picker.moved(i, color, apart)));
                }
            });
        }
    }

    fn corner_section(&mut self, ui: &mut Ui, popup: &mut EditPopup, corners: &[Corner], shown: &Shown<'_>) {
        let radius = shown.skin.tokens.shape.radius;
        let most = corners.iter().map(|corner| corner.most()).fold(0.0, f32::max);
        let now = match corners.first() {
            Some(Corner::Button) => radius.button,
            Some(Corner::Card) => radius.surface,
            _ => radius.control,
        };
        let now = now.min(most);
        let words = if now <= 0.0 {
            "Square".to_owned()
        } else if now >= most && corners.contains(&Corner::Button) {
            "Full".to_owned()
        } else {
            format!("{} px", now.round())
        };
        let (track, next) = Slider { name: "Corners", words: &words, range: 0.0..=most, step: 1.0 }.show(ui, now);
        popup.first(&track);
        if let Some(next) = next {
            self.studio.change("Corners", true, |choices| set_corners(&mut choices.shape, radius, corners, next));
        }
    }

    fn pick_section(&mut self, ui: &mut Ui, pick: Pick, shown: &Shown<'_>) {
        let p = Palette::get(ui.ctx());
        let shape = &shown.skin.tokens.shape;
        let (name, items, now) = match pick {
            Pick::Edges => ("Edges", ["Flat", "Raised"], !matches!(shape.edge, Edge::Flat)),
            Pick::Handle => ("Handle", ["Round", "Tab"], shape.knob == KnobShape::Tab),
            Pick::Wells => ("Shape", ["Square", "Round"], shape.wells == WellShape::Round),
        };
        let (line, _) = ui.allocate_exact_size(vec2(INNER, 30.0), Sense::hover());
        label(&mut row(ui, name, line, 0.0), name, 13.0, Weight::Semibold, p.ink);
        let items = [(false, items[0], true), (true, items[1], true)];
        let mut end = row_end(ui, (name, "choice"), line, 0.0);
        let Some(second) = segments(&mut end, name, &items, Some(now), 30.0, Some(170.0)).filter(|second| *second != now) else { return };
        self.studio.change("Shape", false, |choices| match pick {
            Pick::Edges => choices.shape.edge = Some(if second { EdgeSeed::Bevel { width: 1.0 } } else { EdgeSeed::Flat }),
            Pick::Handle => choices.shape.knob = Some(if second { KnobShape::Tab } else { KnobShape::Round }),
            Pick::Wells => choices.shape.wells = Some(if second { WellShape::Round } else { WellShape::Square }),
        });
    }

    fn app_section(&mut self, ui: &mut Ui, popup: &mut EditPopup, app: &'static str, shown: &Shown<'_>) {
        let p = Palette::get(ui.ctx());
        let own = shown.view.app_icons.as_ref().is_some_and(|set| set.apps.iter().any(|(id, _)| id.as_str() == app));
        let (line, _) = ui.allocate_exact_size(vec2(INNER, 48.0), Sense::hover());
        if let Some(texture) = shown.skin.picture(ui.ctx(), app) {
            ui.painter().image(texture.id(), line.with_max_x(line.left() + 48.0), FULL, egui::Color32::WHITE);
        }
        let about = if own { "Your picture" } else { "The icon it comes with" };
        label(&mut row(ui, "about", line.with_min_x(line.left() + 60.0), 0.0), about, 13.0, Weight::Regular, p.muted);
        ui.add_space(12.0);
        let (line, _) = ui.allocate_exact_size(vec2(INNER, 30.0), Sense::hover());
        let mut buttons = row(ui, "picture", line, 10.0);
        let width = if own { INNER - 110.0 } else { INNER };
        let choose = Btn::new("Choose a picture").small().width(width).show(&mut buttons);
        popup.first(&choose);
        if choose.clicked() {
            self.studio.ask_for_picture(app);
        }
        if own && Btn::new("Put back").small().flat().width(100.0).show(&mut buttons).clicked() {
            self.studio.set_app_picture(app, None);
        }
    }

    /// The set every icon is drawn from and, for one icon, the drawing it has.
    fn icon_section(&mut self, ui: &mut Ui, popup: &mut EditPopup, icon: Option<&'static str>, view: &View) {
        let p = Palette::get(ui.ctx());
        let pack = view.pack.as_deref();
        let set = set_of(&view.theme, pack);
        let (line, _) = ui.allocate_exact_size(vec2(INNER, 30.0), Sense::hover());
        label(&mut row(ui, "icon", line, 0.0), if icon.is_some() { "Icon" } else { "Icon set" }, 13.0, Weight::Semibold, p.ink);
        let drop = drop_button(&mut row_end(ui, "set", line, 0.0), "Icon set for every icon", &capital(set.id()), 130.0, 30.0, None);
        let sets: Vec<String> = IconSet::ALL.iter().map(|set| capital(set.id())).collect();
        let items: Vec<(&str, bool)> = sets.iter().map(|name| (name.as_str(), false)).collect();
        let chosen = menu(&drop, &items, IconSet::ALL.iter().position(|known| *known == set)).and_then(|at| IconSet::ALL.get(at));
        if let Some(chosen) = chosen.filter(|chosen| **chosen != set) {
            self.studio.set_icon_set(*chosen);
        }
        let Some(icon) = icon else { return };
        ui.add_space(10.0);
        let field = search_field(ui, "find-icon", "Find an icon", &mut popup.find, INNER, 32.0, "");
        popup.first(&field);
        ui.add_space(8.0);
        if popup.plain.as_ref().is_none_or(|(held, _)| *held != set) {
            let theme = ThemeDef { icon_pack: id_of(set), ..(*view.theme).clone() };
            popup.plain = Some((set, Skin::new(&theme, self.editor.mode, &Arc::default(), &Arc::default())));
        }
        let Some((_, plain)) = &popup.plain else { return };
        let now = drawn_as(pack, set, icon, icon_names());
        let names = found(&popup.find, now, icon);
        if let Some(name) = icon_grid(ui, &names, now, plain).filter(|name| *name != now) {
            self.studio.set_icon(icon, name);
        }
    }
}

/// The colours that the chosen tab changes, each with the parts it is on, when more than one part is chosen.
fn changed_parts(ui: &mut Ui, popup: &EditPopup, has: &Controls, shown: &Shown<'_>) {
    let Some(role) = has.colours.get(popup.tab).filter(|_| popup.parts.len() > 1) else { return };
    let p = Palette::get(ui.ctx());
    let (columns, width) = if popup.wide { (2, WIDTH + INNER) } else { (1, INNER) };
    section(ui, width, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for (at, keys) in role.keys.chunks(columns).enumerate() {
            let (line, _) = ui.allocate_exact_size(vec2(width, 24.0), Sense::hover());
            for (column, (key, places)) in keys.iter().enumerate() {
                let cell = Rect::from_min_size(line.min + vec2(column as f32 * WIDTH, 0.0), vec2(INNER, 24.0));
                let mut cell = row(ui, ("changed", at, column), cell, 10.0);
                let (mark, _) = cell.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
                let color = key.value(&shown.skin.tokens, &shown.view.choices, shown.mode);
                cell.painter().rect_filled(mark, CornerRadius::ZERO, rgba_color(color));
                outline(cell.painter(), mark, p.line_control);
                label(&mut cell, places, 13.0, Weight::Regular, p.ink);
            }
        }
    });
}

/// The icons whose name has the words of `wanted`: the one in use first, then the one the app asks for.
fn found(wanted: &str, now: &str, own: &str) -> Vec<&'static str> {
    let wanted = wanted.trim().to_lowercase().replace('-', " ");
    let mut names: Vec<&'static str> = icon_names().iter().copied().filter(|name| name.replace(['_', '-'], " ").contains(&wanted)).collect();
    names.sort_by_key(|name| (*name != now, *name != own));
    names
}

/// The icons to choose from, six to a row. Returns the one clicked.
fn icon_grid(ui: &mut Ui, names: &[&'static str], now: &str, plain: &Skin) -> Option<&'static str> {
    let p = Palette::get(ui.ctx());
    if names.is_empty() {
        paragraph(ui, "No icon matches.", 13.0, p.muted);
        return None;
    }
    let mut clicked = None;
    let height = (names.len().div_ceil(6) as f32 * 41.0).min(168.0);
    let (whole, _) = ui.allocate_exact_size(vec2(INNER, height), Sense::hover());
    let mut area = super::column(ui, "icon-grid", whole);
    let cell = (INNER / 6.0).floor();
    ScrollArea::vertical().max_height(height).auto_shrink(false).show_rows(&mut area, 41.0, names.len().div_ceil(6), |ui, rows| {
        for names in names.chunks(6).skip(rows.start).take(rows.len()) {
            let (line, _) = ui.allocate_exact_size(vec2(INNER, 41.0), Sense::hover());
            for (i, name) in names.iter().enumerate() {
                let rect = Rect::from_min_size(line.min + vec2(i as f32 * cell, 0.0), vec2(cell, 41.0));
                let response = ui.interact(rect, ui.scope_id().with(*name), Sense::click());
                let on = *name == now;
                if on || response.hovered() {
                    ui.painter().rect_filled(rect, CornerRadius::ZERO, if on { p.chosen } else { p.hover });
                }
                if on {
                    outline(ui.painter(), rect, p.accent);
                    outline(ui.painter(), rect.shrink(1.0), p.accent);
                }
                plain.icon(ui.painter(), name, Rect::from_center_size(rect.center(), vec2(19.0, 19.0)), p.ink);
                focus_ring(ui, &response, rect.shrink(3.0));
                let words = icon_words(name);
                response.widget_info(|| WidgetInfo::selected(Role::Button, true, on, &words));
                if response.clicked() {
                    clicked = Some(*name);
                }
                response.on_hover_text(words);
            }
        }
    });
    outline(ui.painter(), whole, p.line);
    clicked
}

/// Puts `corners` at `value`, each at most its own roundest. `now` has the corners that stay.
fn set_corners(shape: &mut ShapeSeed, now: craft_theme::RadiusSet, corners: &[Corner], value: f32) {
    for corner in corners {
        let own = value.min(corner.most());
        match corner {
            Corner::Button => shape.button_radius = Some(if value >= corner.most() { ROUND } else { own }),
            Corner::Small => shape.radius.get_or_insert(now).control = own,
            Corner::Card => shape.radius.get_or_insert(now).surface = own,
        }
    }
}

/// The head of the popup: its title, what it changes and its close button. Returns whether that was pressed, and how
/// far the head was dragged.
fn head(ui: &mut Ui, has: &Controls, width: f32) -> (bool, egui::Vec2) {
    let p = Palette::get(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(vec2(width, 60.0), Sense::hover());
    let drag = ui.interact(rect, ui.scope_id().with("drag"), Sense::DRAG).on_hover_cursor(egui::CursorIcon::Move);
    let mut text = super::column(ui, "head", rect.with_max_x(rect.right() - 44.0).shrink2(vec2(16.0, 10.0)));
    label(&mut text, &has.name, 14.0, Weight::Semibold, p.ink);
    text.add_space(2.0);
    label(&mut text, &has.who, 12.0, Weight::Regular, p.muted).on_hover_text(&has.who);
    let close = Rect::from_min_size(pos2(rect.right() - 38.0, rect.top() + 12.0), vec2(28.0, 28.0));
    let closed = icon_button(&mut row(ui, "close", close, 0.0), "close", "Close", 28.0, true).clicked();
    (closed, drag.drag_delta())
}

/// One section of the popup under a line, its content `width` wide.
fn section<R>(ui: &mut Ui, width: f32, content: impl FnOnce(&mut Ui) -> R) {
    row_rule(ui);
    egui::Frame::new().inner_margin(Margin::symmetric(16, 14)).show(ui, |ui| {
        ui.set_width(width);
        content(ui)
    });
}
