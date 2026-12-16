//! The editor: its two bars, and the panels and template between them.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use craft_behavior::edit_history::Step;
use craft_theme::Mode;
use craft_theme::app_icons::AppIconSetDef;
use craft_theme::icon_pack::IconPackDef;
use craft_ui_contract::style::{AppIconSets, IconPacks};
use egui::{CornerRadius, Key, Margin, Modifiers, Popup, PopupCloseBehavior, Rect, Ui, vec2};

use super::popup::EditPopup;
use super::{mode_for, paragraph, row, row_end};
use crate::app::App;
use crate::docket::{
    BAR_HEIGHT, Btn, Palette, Weight, announce, color_well, drop_button, frame, label, segments, title_bar_drag, title_field, window_buttons,
};
use crate::model::app_name;
use crate::model::checks;
use crate::model::choices::modes_of;
use crate::model::editing::View;
use crate::model::keys::ColorKey;
use crate::model::parts::Part;
use crate::model::studio::Saved;

/// The margin at the sides of the editor.
const SIDE: f32 = 24.0;
/// The height of one line of the tool bar.
const TOOLS: f32 = 58.0;
/// The width of the Layers and All colours panels.
const PANELS: (f32, f32) = (248.0, 330.0);

/// The icon packs and app pictures with the open theme's drafts in them, and what they were made from.
struct Drafts {
    pack: Option<Arc<IconPackDef>>,
    app_icons: Option<Arc<AppIconSetDef>>,
    from: (Arc<IconPacks>, Arc<AppIconSets>),
    made: (Arc<IconPacks>, Arc<AppIconSets>),
}

/// What the editor remembers while a theme is open.
pub(crate) struct Editor {
    /// The mode being changed.
    pub mode: Mode,
    /// Whether light and dark show side by side.
    pub both: bool,
    /// Whether the template gallery shows in place of the template.
    pub gallery: bool,
    /// The groups of the Layers panel that are folded.
    pub folded: BTreeSet<&'static str>,
    /// Where a Shift click in the Layers panel counts from.
    pub anchor: Option<Part>,
    /// Whether several colours keep their differences when one control changes them.
    pub together: bool,
    /// Whether All colours lists every colour.
    pub every: bool,
    /// What All colours is searched for.
    pub find: String,
    /// The hex value being typed for each colour.
    pub hex: BTreeMap<ColorKey, String>,
    /// The parts the template showed last.
    pub parts: Vec<Part>,
    /// The icon of its chosen tool.
    pub tool: Option<&'static str>,
    /// The parts of the layer under the pointer.
    pub pointed: Vec<Part>,
    /// The open popup.
    pub popup: Option<EditPopup>,
    /// Where a click leaves the popup open.
    pub keep: Vec<Rect>,
    /// Whether a menu was open as the frame started, so that the click that closes it closes nothing else.
    pub menu_open: bool,
    name: Option<String>,
    drafts: Option<Drafts>,
}

impl Default for Editor {
    fn default() -> Self {
        Editor {
            mode: Mode::Dark,
            both: false,
            gallery: false,
            folded: BTreeSet::from(["Icons", "App icons"]),
            anchor: None,
            together: false,
            every: false,
            find: String::new(),
            hex: BTreeMap::new(),
            parts: Vec::new(),
            tool: None,
            pointed: Vec::new(),
            popup: None,
            keep: Vec::new(),
            menu_open: false,
            name: None,
            drafts: None,
        }
    }
}

impl Editor {
    /// Forgets everything about the theme that was open, except the mode it was shown in.
    pub fn start_again(&mut self) {
        *self = Editor { mode: self.mode, ..Editor::default() };
    }
}

fn same<T>(a: Option<&Arc<T>>, b: Option<&Arc<T>>) -> bool {
    a.map(Arc::as_ptr) == b.map(Arc::as_ptr)
}

impl App {
    /// The icon packs and app pictures to draw `view` with, its unsaved ones included.
    pub(crate) fn drafts(&mut self, view: &View) -> (Arc<IconPacks>, Arc<AppIconSets>) {
        let from = (Arc::clone(&self.studio.packs), Arc::clone(&self.studio.app_sets));
        if let Some(held) = &self.editor.drafts
            && same(held.pack.as_ref(), view.pack.as_ref())
            && same(held.app_icons.as_ref(), view.app_icons.as_ref())
            && Arc::ptr_eq(&held.from.0, &from.0)
            && Arc::ptr_eq(&held.from.1, &from.1)
        {
            return held.made.clone();
        }
        let packs = view.pack.as_ref().map_or_else(|| Arc::clone(&from.0), |pack| from.0.with_pack(pack));
        let sets = view.app_icons.as_ref().map_or_else(|| Arc::clone(&from.1), |set| from.1.with_set(set));
        let made = (packs, sets);
        self.editor.drafts = Some(Drafts { pack: view.pack.clone(), app_icons: view.app_icons.clone(), from, made: made.clone() });
        made
    }

    pub(crate) fn editor_page(&mut self, ui: &mut Ui) {
        let whole = ui.max_rect();
        let bar = whole.with_max_y(whole.top() + BAR_HEIGHT);
        self.editor.keep.clear();
        self.editor.menu_open = Popup::is_any_open(ui.ctx());
        self.window = whole;
        let view = self.studio.view();
        self.editor_bar(ui, bar, view.as_deref());
        let rest = whole.with_min_y(bar.bottom());
        // A drag ends when the pointer lets go, whichever control it was on.
        let released = ui.input(|i| i.pointer.any_released());
        let Some(view) = view.filter(|_| !self.editor.gallery && !self.template().is_empty()) else {
            // A theme that was just opened has no view until its file is read; the gallery is for one with no template.
            if self.creating || self.editor.gallery || self.template().is_empty() {
                self.gallery(ui, rest);
            }
            self.studio.settle(released);
            return;
        };
        self.editor.mode = mode_for(&view.theme, self.editor.mode);
        let lines = if rest.width() < 1290.0 { 2.0 } else { 1.0 };
        let tools = rest.with_max_y(rest.top() + lines * 46.0 + TOOLS - 46.0);
        self.tool_bar(ui, tools, &view);
        let mut work = rest.with_min_y(tools.bottom()).with_max_y(rest.bottom() - SIDE);
        let settings = self.studio.settings.get();
        let (layers, colours) = (settings.layers, settings.colours);
        let mut stage = work;
        if layers {
            stage.min.x += PANELS.0;
        }
        if colours {
            stage.max.x -= PANELS.1;
        }
        if layers {
            self.layers_panel(ui, work.with_max_x(stage.left()), &view);
        } else {
            self.editor.pointed.clear();
        }
        work.min.x = stage.left() + SIDE;
        work.max.x = stage.right() - SIDE;
        self.stage(ui, work, &view);
        if colours {
            let right = stage.right();
            self.colours_panel(ui, Rect::from_min_max(egui::pos2(right, work.top()), egui::pos2(right + PANELS.1, work.bottom())), &view);
        }
        self.popup(ui);
        self.keys(ui);
        self.studio.settle(released);
    }

    /// Undo and redo from the keyboard, unless a text box or a dialog has it.
    fn keys(&mut self, ui: &Ui) {
        if self.dialog.is_some() || ui.ctx().text_edit_focused() {
            return;
        }
        let redo = ui.input_mut(|i| i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z) || i.consume_key(Modifiers::COMMAND, Key::Y));
        if redo {
            self.studio.step(Step::Redo);
        } else if ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Z)) {
            self.studio.step(Step::Undo);
        }
    }

    /// Gives the theme the name being typed.
    pub(crate) fn take_name(&mut self) {
        if let Some(name) = self.editor.name.take() {
            self.studio.rename(&name);
        }
    }

    /// Back to Home.
    fn leave(&mut self) {
        self.take_name();
        self.studio.close();
        (self.creating, self.making) = (false, false);
        self.editor.start_again();
    }

    fn editor_bar(&mut self, ui: &mut Ui, bar: Rect, view: Option<&View>) {
        let p = Palette::get(ui.ctx());
        ui.painter().rect_filled(bar, CornerRadius::ZERO, p.top);
        ui.painter().hline(bar.x_range(), bar.bottom() - 0.5, Palette::hairline(p.line));
        title_bar_drag(ui, bar);
        let mut start = row(ui, "editor-bar", bar.with_min_x(bar.left() + SIDE), 12.0);
        let back = Btn::new("Themes").flat().icon("arrow_left_fixed").show(&mut start).clicked();
        let has_template = !self.template().is_empty();
        if let Some(view) = view {
            let mut name = self.editor.name.clone().unwrap_or_else(|| view.theme.name.clone());
            let field = title_field(&mut start, "theme-name", "Theme name", &mut name, 230.0, 36.0, 40);
            if field.changed() {
                self.editor.name = Some(name);
            }
            if field.lost_focus() {
                self.take_name();
            }
        } else {
            label(&mut start, "New theme", 16.0, Weight::Bold, p.ink);
        }
        let left = start.min_rect().right() + 12.0;
        let buttons = window_buttons(ui, bar);
        let mut end = row_end(ui, "editor-actions", bar.with_min_x(left).with_max_x(bar.right() - buttons - 18.0), 12.0);
        if let Some(view) = view.filter(|_| has_template) {
            if Btn::new("Use in apps").show(&mut end).clicked()
                && let Some(id) = self.studio.open_id().cloned()
            {
                self.ask_use(&id);
            }
            let redo = Btn::new("Redo").flat().enabled(self.studio.can_step(Step::Redo)).show(&mut end);
            end.add_space(-13.0);
            let undo = Btn::new("Undo").flat().enabled(self.studio.can_step(Step::Undo)).show(&mut end);
            self.editor.keep.extend([undo.rect, redo.rect]);
            if undo.clicked() {
                self.studio.step(Step::Undo);
            }
            if redo.clicked() {
                self.studio.step(Step::Redo);
            }
            self.issues(&mut end, view);
        }
        let state = match (view.is_some(), has_template, self.studio.saved()) {
            (false, ..) | (_, false, _) => "Choose a template to start",
            (.., Saved::Yes) => "Saved on this PC",
            (.., Saved::Soon) => "Saving",
            (.., Saved::Failed) => "Not saved",
        };
        let mut middle = row(ui, "editor-state", bar.with_min_x(left).with_max_x(end.min_rect().left() - 12.0), 0.0);
        let state = label(&mut middle, state, 13.0, Weight::Regular, p.muted);
        announce(&state);
        if back {
            self.leave();
        }
    }

    /// The count of text the person's changes made hard to read, with the list and its fix behind it.
    fn issues(&mut self, ui: &mut Ui, view: &View) {
        let p = Palette::get(ui.ctx());
        let lines = checks::lines(&view.issues);
        let count = lines.len();
        if count == 0 {
            return;
        }
        let button = Btn::new(&format!("{count} hard to read")).flat().color(p.warn).show(ui);
        let fixed = Popup::from_toggle_button_response(&button)
            .gap(4.0)
            .width(300.0)
            .frame(frame(p.pop, p.line_pop, Margin::symmetric(16, 14)))
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                ui.set_width(268.0);
                label(ui, "Hard to read", 13.0, Weight::Semibold, p.ink);
                paragraph(ui, "Your changes made this text hard to read.", 13.0, p.muted);
                ui.add_space(10.0);
                egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                    for line in &lines {
                        paragraph(ui, line.as_str(), 13.0, p.ink);
                    }
                });
                ui.add_space(14.0);
                let fix = Btn::new(if count == 1 { "Fix it" } else { "Fix all" }).small().width(268.0).show(ui).clicked();
                if fix {
                    ui.close();
                }
                fix
            });
        if fixed.is_some_and(|shown| shown.inner) {
            self.studio.fix_issues();
        }
    }

    /// A colour button with its hex value. Its popup opens under it.
    pub(crate) fn well(&mut self, ui: &mut Ui, key: ColorKey, view: &View) {
        let (packs, sets) = self.drafts(view);
        let skin = self.skins.of(&view.theme, self.editor.mode, &packs, &sets);
        let color = key.value(&skin.tokens, &view.choices, self.editor.mode);
        let mut text = self.editor.hex.remove(&key).unwrap_or_default();
        let (swatch, typed) = color_well(ui, &format!("{key:?}"), &key.name(), &mut text, color);
        self.editor.hex.insert(key, text);
        if let Some(color) = typed.filter(|typed| *typed != color) {
            let mode = self.editor.mode;
            self.studio.change("Colour", true, |choices| key.set(choices, mode, Some(color)));
        }
        if swatch.clicked() {
            self.open_colour(key, &swatch);
        }
    }

    fn tool_bar(&mut self, ui: &mut Ui, rect: Rect, view: &View) {
        let p = Palette::get(ui.ctx());
        let first = Rect::from_min_size(rect.min, vec2(rect.width(), TOOLS)).shrink2(vec2(SIDE, 0.0));
        let last = first.translate(vec2(0.0, rect.height() - TOOLS));
        let template = self.template();
        let mut start = row(ui, "tools", first, 8.0);
        label(&mut start, "Template", 13.0, Weight::Regular, p.muted);
        let picture = (template != crate::templates::LAUNCHER).then_some(template.as_str());
        if drop_button(&mut start, "Template", app_name(&template), 170.0, 34.0, picture).clicked() {
            self.editor.gallery = true;
            self.editor.popup = None;
        }
        start.add_space(6.0);
        label(&mut start, "Look", 13.0, Weight::Regular, p.muted);
        let drop = drop_button(&mut start, "Look", &view.look.name, 150.0, 34.0, None);
        self.look_menu(&drop, view.look.id.as_str());
        for key in [ColorKey::Accent, ColorKey::Base] {
            start.add_space(6.0);
            label(&mut start, key.name(), 13.0, Weight::Regular, p.muted);
            self.well(&mut start, key, view);
        }
        let mut end = row_end(ui, "view", last, 12.0);
        let settings = self.studio.settings.get();
        let (layers, colours) = (settings.layers, settings.colours);
        if Btn::new("All colours").flat().height(34.0).pressed(colours).show(&mut end).clicked() {
            self.studio.settings.update(|settings| settings.colours = !colours);
        }
        end.add_space(-13.0);
        if Btn::new("Layers").flat().height(34.0).pressed(layers).show(&mut end).clicked() {
            self.studio.settings.update(|settings| settings.layers = !layers);
        }
        let modes = modes_of(&view.theme);
        let has = |mode| modes.contains(&mode);
        let two = modes.len() > 1;
        let items = [(Some(Mode::Light), "Light", has(Mode::Light)), (Some(Mode::Dark), "Dark", has(Mode::Dark)), (None, "Both", two)];
        let now = if self.editor.both && two { None } else { Some(self.editor.mode) };
        let mut modes =
            end.new_child(egui::UiBuilder::new().max_rect(end.available_rect_before_wrap()).layout(egui::Layout::right_to_left(egui::Align::Center)));
        match segments(&mut modes, "Mode", &items, Some(now), 34.0, None) {
            Some(Some(mode)) => (self.editor.mode, self.editor.both) = (mode, false),
            Some(None) => self.editor.both = true,
            None => {}
        }
    }
}
