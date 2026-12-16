//! The window, used as a person uses it: by the names on its controls, with the pointer and with the keyboard.

use std::sync::Arc;
use std::time::{Duration, Instant};

use craft_host::{Picked, ScriptedFiles};
use craft_settings::Location;
use craft_theme::ThemeId;
use craft_theme_store::SuiteClient;
use craft_themecraft::app::App;
use craft_themecraft::docket;
use craft_themecraft::model::studio::{Saved, Studio};
use craft_themecraft::model::{APPS, users_of};
use egui::{Key, Modifiers, Pos2, Rect, Role, Vec2, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};

/// The choice a popup has only for more than one colour.
const KEEP: &str = "Keep differences, How the colours change";

struct Window {
    harness: Harness<'static, App>,
    files: Arc<ScriptedFiles>,
}

impl Window {
    fn sized(size: Vec2, files: ScriptedFiles) -> Window {
        let files = Arc::new(files);
        let app = App::new(Studio::new(SuiteClient::memory(), files.clone(), Location::Memory));
        let harness = Harness::builder().with_size(size).with_context_setup(docket::install_fonts).build_ui_state(
            |ui, app: &mut App| {
                let ctx = ui.ctx().clone();
                app.logic(&ctx);
                app.show(ui);
            },
            app,
        );
        Window { harness, files }
    }

    fn new() -> Window {
        Window::sized(vec2(1440.0, 900.0), ScriptedFiles::new())
    }

    /// A window with a new theme open on PhotoCraft's template.
    fn editing(files: ScriptedFiles) -> Window {
        let mut window = Window::sized(vec2(1440.0, 900.0), files);
        window.press("Create theme");
        window.press("PhotoCraft");
        window.until("the editor opens", |window| window.has("Close Layers"));
        window.steps();
        window
    }

    fn steps(&mut self) {
        self.harness.run_steps(4);
    }

    fn app(&mut self) -> &mut App {
        self.harness.state_mut()
    }

    fn has(&self, name: &str) -> bool {
        self.harness.query_all_by_label(name).next().is_some()
    }

    fn until(&mut self, what: &str, mut done: impl FnMut(&mut Window) -> bool) {
        let end = Instant::now() + Duration::from_secs(10);
        while !done(self) {
            assert!(Instant::now() < end, "never: {what}; on the window: {:?}", self.names());
            self.harness.step();
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    fn names(&self) -> Vec<String> {
        self.harness.root().children_recursive().filter_map(|node| node.accesskit_node().label().or_else(|| node.value())).collect()
    }

    /// Where the control called `name` is.
    fn at(&self, name: &str) -> Rect {
        let found = self.harness.query_all_by_label(name).find(|node| node.accesskit_node().role() != Role::Label);
        found.unwrap_or_else(|| panic!("no control is called {name:?}; on the window: {:?}", self.names())).rect()
    }

    fn click_at(&mut self, at: Pos2, modifiers: Modifiers) {
        self.harness.event(egui::Event::ModifiersChanged(modifiers));
        self.harness.hover_at(at);
        self.harness.step();
        for pressed in [true, false] {
            self.harness.event(egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers });
            self.harness.step();
        }
        self.harness.event(egui::Event::ModifiersChanged(Modifiers::NONE));
        self.steps();
    }

    /// Clicks the control called `name`.
    fn press(&mut self, name: &str) {
        let at = self.at(name).center();
        self.click_at(at, Modifiers::NONE);
    }

    fn key(&mut self, modifiers: Modifiers, key: Key) {
        self.harness.key_press_modifiers(modifiers, key);
        self.steps();
    }

    fn ids(&mut self) -> Vec<ThemeId> {
        self.app().studio.themes().iter().map(|theme| theme.id.clone()).collect()
    }

    fn colour(&mut self, token: craft_theme::ColorToken) -> String {
        let view = self.app().studio.view().expect("an open theme");
        craft_theme::resolve(&view.theme, docket::appearance(craft_theme::Mode::Dark), None).tokens.color(token).to_hex()
    }
}

#[test]
fn home_makes_a_theme_only_when_a_template_is_chosen() {
    let mut window = Window::new();
    assert!(window.has("Create a theme"));
    window.press("Create theme");
    assert!(window.has("Choose a template"));
    window.press("Themes");
    assert!(window.has("Create a theme"), "back leads Home");
    assert_eq!(window.ids(), []);
    window.press("Create theme");
    window.press("WordCraft");
    window.until("the theme is saved", |window| window.ids().len() == 1 && window.app().studio.saved() == Saved::Yes);
    window.press("Themes");
    assert!(window.has("Saved on this PC") && window.has("Published on craft.ing"));
}

#[test]
fn a_theme_is_used_in_apps_copied_exported_and_deleted_from_its_card() {
    let path = std::path::PathBuf::from("mine.json");
    let mut window = Window::editing(ScriptedFiles::answering([Picked::Saved { path: path.clone(), file_type: None }]));
    let id = window.ids().remove(0);
    let name = window.app().studio.themes()[0].name.clone();
    window.press("Themes");
    window.press(&format!("Use in apps: {name}"));
    window.press("Choose all");
    window.press("WordCraft");
    window.press("Done");
    window.until("the apps use it", |window| users_of(&window.app().studio.client, &id).len() == APPS.len() - 1);
    window.press(&format!("More for {name}"));
    window.press("Make a copy");
    window.until("the copy is in the list", |window| window.ids().len() == 2);
    window.press(&format!("More for {name}"));
    window.press("Export file");
    let files = window.files.clone();
    window.until("the file is written", |_| files.file(&path).is_some());
    window.press(&format!("More for {name}"));
    window.press("Delete");
    window.press("Delete theme");
    window.until("the theme is gone", |window| !window.ids().contains(&id));
    window.until("the apps let go of it", |window| users_of(&window.app().studio.client, &id).is_empty());
    assert_eq!(window.ids().len(), 1);
}

#[test]
fn search_finds_themes_and_says_when_there_are_none() {
    let mut window = Window::editing(ScriptedFiles::new());
    let name = window.app().studio.themes()[0].name.clone();
    window.press("Themes");
    window.key(Modifiers::COMMAND, Key::K);
    window.harness.event(egui::Event::Text("zzz".to_owned()));
    window.steps();
    assert!(window.has("No theme matches \"zzz\""));
    window.press("Clear search");
    assert!(window.has(&format!("Edit: {name}")));
    window.key(Modifiers::COMMAND, Key::K);
    window.harness.event(egui::Event::Text(name.clone()));
    window.steps();
    window.press(&format!("More for {name}"));
    window.press("Delete");
    window.press("Delete theme");
    window.until("the theme is gone", |window| window.ids().is_empty());
    window.steps();
    assert!(window.has("Create theme"), "a search for the last theme does not outlive it");
}

#[test]
fn a_click_on_a_part_opens_its_popup_and_a_colour_changes_the_theme() {
    use craft_theme::ColorToken as T;
    let mut window = Window::editing(ScriptedFiles::new());
    let before = window.colour(T::SurfaceControl);
    window.press("Button, change it");
    assert!(window.has("Hex value") && window.names().iter().any(|name| name.starts_with("Corners")), "{:?}", window.names());
    let field = window.at("Hex value").center();
    window.click_at(field, Modifiers::NONE);
    window.key(Modifiers::COMMAND, Key::A);
    window.harness.event(egui::Event::Text("#1f8a8c".to_owned()));
    window.steps();
    assert_ne!(window.colour(T::SurfaceControl), before);
    window.press("Undo");
    assert_eq!(window.colour(T::SurfaceControl), before);
    assert!(window.has("Hex value"), "undo leaves the popup open");
    window.key(Modifiers::NONE, Key::Escape);
    assert!(!window.has("Hex value"), "Escape closes the popup");
}

#[test]
fn ctrl_and_shift_choose_more_than_one_layer() {
    let mut window = Window::editing(ScriptedFiles::new());
    let click = |window: &mut Window, name: &str, modifiers| {
        let at = window.at(name).center();
        window.click_at(at, modifiers);
    };
    click(&mut window, "Button", Modifiers::NONE);
    assert!(!window.has(KEEP));
    click(&mut window, "Header", Modifiers::COMMAND);
    assert!(window.has(KEEP), "{:?}", window.names());
    click(&mut window, "Header", Modifiers::COMMAND);
    assert!(!window.has(KEEP), "a second Ctrl click takes it away");
    click(&mut window, "Canvas", Modifiers::SHIFT);
    assert!(window.has(KEEP));
}

/// The popup shows all its controls at once, at the window's least size too: for one part after a smaller popup, and
/// for every part of the template together.
#[test]
fn a_popup_shows_all_its_controls_without_scrolling() {
    for size in [vec2(1024.0, 640.0), vec2(1440.0, 900.0)] {
        let mut window = Window::sized(size, ScriptedFiles::new());
        window.press("Create theme");
        window.press("PhotoCraft");
        window.until("the editor opens", |window| window.has("Close Layers"));
        window.steps();
        let check = |window: &Window, what: &str| {
            let popup = window.harness.ctx.memory(|memory| memory.area_rect(egui::Id::unique("themecraft-edit-popup"))).expect("a popup");
            assert!(Rect::from_min_size(Pos2::ZERO, size).contains_rect(popup), "{what} at {size:?}: the popup is at {popup:?}");
            let dialog = window.harness.query_all_by_role(Role::Dialog).next().expect("a popup");
            let is_control = |role| matches!(role, Role::Button | Role::TextInput | Role::Slider | Role::RadioButton);
            let drawn = dialog.children_recursive().filter(|node| is_control(node.accesskit_node().role()));
            let controls: Vec<_> = drawn.map(|node| (node.accesskit_node().label(), node.rect())).collect();
            assert!(controls.len() > 3, "{what} at {size:?}: {controls:?}");
            for (name, rect) in controls {
                assert!(popup.expand(1.0).contains_rect(rect), "{what} at {size:?}: {name:?} is at {rect:?}, outside {popup:?}");
            }
        };
        for part in ["Canvas", "Button", "Main button"] {
            window.press(part);
            check(&window, part);
        }
        let groups: Vec<String> = window.names().iter().filter_map(|name| name.strip_suffix(", show its parts").map(str::to_owned)).collect();
        assert!(groups.len() > 4, "{groups:?}");
        // The two groups of icons start folded.
        for group in groups.iter().filter(|group| !group.ends_with("cons")) {
            window.press(&format!("{group}, show its parts"));
        }
        for group in &groups {
            let name =
                window.names().into_iter().find(|name| name.starts_with(&format!("{group}, ")) && !name.ends_with("parts")).expect("a group row");
            let at = window.at(&name).center();
            window.click_at(at, Modifiers::COMMAND);
        }
        assert!(window.has(KEEP), "{:?}", window.names());
        check(&window, "every part");
    }
}

/// "Use in apps" shows every app and its note at once at the window's least size, whichever note it has.
#[test]
fn the_apps_dialog_shows_every_app_without_scrolling() {
    let mut window = Window::sized(vec2(1024.0, 640.0), ScriptedFiles::new());
    window.press("Create theme");
    window.press("PhotoCraft");
    window.until("the editor opens", |window| window.has("Close Layers"));
    let name = window.app().studio.themes()[0].name.clone();
    window.press("Themes");
    // By keyboard: at this size the card is below the edge of the page.
    window.harness.get_by_label(&format!("Use in apps: {name}")).focus();
    window.steps();
    window.key(Modifiers::NONE, Key::Enter);
    for step in ["WordCraft", "Choose all"] {
        window.press(step);
        let buttons = window.at("Done").top();
        let shown: Vec<_> = window
            .harness
            .root()
            .children_recursive()
            .filter(|node| node.accesskit_node().role() == Role::CheckBox)
            .map(|node| (node.accesskit_node().label(), node.rect()))
            .collect();
        assert_eq!(shown.len(), APPS.len(), "{shown:?}");
        let note = window.harness.root().children_recursive().filter(|node| node.accesskit_node().role() == Role::Label);
        let note = note.filter(|node| node.value().is_some_and(|text| text.starts_with("Apps cannot") || text.starts_with("The launcher and")));
        let lowest = note.map(|node| node.rect().bottom()).fold(0.0, f32::max);
        assert!(lowest > shown.iter().map(|(_, rect)| rect.bottom()).fold(0.0, f32::max), "the note is under the apps");
        // The buttons' row starts 16 points over them; what is lower than that is cut off.
        assert!(lowest <= buttons - 16.0, "after {step}: the note ends at {lowest}, the buttons start at {buttons}");
    }
}

#[test]
fn every_control_is_in_the_window_has_a_name_and_is_clear_of_the_others() {
    for size in [vec2(1024.0, 640.0), vec2(1440.0, 900.0), vec2(2560.0, 1400.0)] {
        let mut window = Window::sized(size, ScriptedFiles::new());
        let whole = Rect::from_min_size(Pos2::ZERO, size);
        let check = |window: &Window, page: &str| {
            let mut seen: Vec<(String, Rect)> = Vec::new();
            for node in window.harness.root().children_recursive() {
                let data = node.accesskit_node();
                if !matches!(data.role(), Role::Button | Role::TextInput | Role::CheckBox | Role::Slider | Role::RadioButton) {
                    continue;
                }
                let name = data.label().unwrap_or_default();
                let rect = node.rect();
                assert!(!name.is_empty(), "{page} at {size:?}: the control at {rect:?} has no name");
                seen.push((name.clone(), rect));
                assert!(rect.left() >= -1.0 && rect.right() <= whole.right() + 1.0, "{page} at {size:?}: {name:?} is at {rect:?}");
            }
            for node in window.harness.root().children_recursive().filter(|node| node.accesskit_node().role() == Role::Label) {
                seen.push((node.value().unwrap_or_default(), node.rect()));
            }
            assert!(seen.iter().filter(|(_, rect)| whole.contains_rect(*rect)).count() > 8, "{page} at {size:?} shows {seen:?}");
            // A part of the template lies on other parts, and the popup on the page.
            let own = |name: &str| !name.ends_with("change it");
            for (i, (name, rect)) in seen.iter().enumerate().filter(|(_, (name, _))| own(name) && !["the popup", "Settings"].contains(&page)) {
                for (other, at) in seen.iter().skip(i + 1).filter(|(other, _)| own(other)) {
                    let common = rect.shrink(1.0).intersect(at.shrink(1.0));
                    let nested = rect.expand(1.0).contains_rect(*at) || at.expand(1.0).contains_rect(*rect);
                    assert!(nested || !common.is_positive(), "{page} at {size:?}: {name:?} {rect:?} is over {other:?} {at:?}");
                }
            }
        };
        check(&window, "Home");
        window.press("Create theme");
        check(&window, "the gallery");
        window.press("PhotoCraft");
        window.until("the editor opens", |window| window.has("Close Layers"));
        window.steps();
        if !window.has("All colours") {
            window.press("All colours");
        }
        check(&window, "the editor");
        window.press("Button, change it");
        check(&window, "the popup");
        window.key(Modifiers::NONE, Key::Escape);
        window.press("Themes");
        check(&window, "Home with a theme");
        window.press("Settings");
        check(&window, "Settings");
    }
}

#[test]
fn the_keyboard_alone_opens_a_part_and_comes_back_to_it() {
    let mut window = Window::editing(ScriptedFiles::new());
    window.harness.get_by_label("Button, change it").focus();
    window.steps();
    window.key(Modifiers::NONE, Key::Enter);
    assert!(window.has("Hex value"), "{:?}", window.names());
    assert!(!window.harness.get_by_label("Button, change it").is_focused(), "the popup takes the keyboard");
    window.key(Modifiers::NONE, Key::Escape);
    assert!(window.harness.get_by_label("Button, change it").is_focused(), "closing gives it back");
}

#[test]
fn an_opened_file_says_so_when_it_is_not_a_theme() {
    let files = ScriptedFiles::answering([Picked::Paths(vec!["notes.txt".into()])]).with_file("notes.txt", "not a theme");
    let mut window = Window::sized(vec2(1440.0, 900.0), files);
    window.press("Open a file");
    window.until("the window says why", |window| window.names().iter().any(|name| name.contains("was not added")));
    assert_eq!(window.ids(), []);
}

/// Types `text` in place of what the box called `name` holds.
fn retype(window: &mut Window, name: &str, text: &str) {
    window.press(name);
    window.key(Modifiers::COMMAND, Key::A);
    window.harness.event(egui::Event::Text(text.to_owned()));
    window.steps();
}

#[test]
fn text_made_hard_to_read_is_counted_and_fixed() {
    let mut window = Window::editing(ScriptedFiles::new());
    let counted = |window: &Window| window.names().iter().find(|name| name.ends_with("hard to read")).cloned();
    assert_eq!(counted(&window), None, "a look is readable as it comes");
    window.press("Button, change it");
    retype(&mut window, "Hex value", "#f4f4f4");
    window.key(Modifiers::NONE, Key::Enter);
    assert!(!window.has("Hex value"), "Enter in the hex box closes the popup");
    window.until("the change is looked at", |window| counted(window).is_some());
    let button = counted(&window).expect("a count");
    window.press(&button);
    let fix = if window.has("Fix all") { "Fix all" } else { "Fix it" };
    window.press(fix);
    assert_eq!(counted(&window), None, "{:?}", window.names());
}

#[test]
fn one_icon_can_be_another_drawing() {
    let mut window = Window::editing(ScriptedFiles::new());
    window.press("Crop icon, change it");
    retype(&mut window, "Find an icon", "star");
    let star = window.names().into_iter().find(|name| name == "Star").expect("a star in the grid");
    window.press(&star);
    let view = window.app().studio.view().expect("a view");
    assert_eq!(
        craft_themecraft::model::icons::drawn_as(
            view.pack.as_deref(),
            craft_themecraft::model::icons::set_of(&view.theme, view.pack.as_deref()),
            "crop",
            craft_ui_contract::primitives::icon_names()
        ),
        "star"
    );
    window.press("Undo");
    assert!(window.app().studio.view().expect("a view").pack.is_none());
}

#[test]
fn a_click_in_the_light_half_changes_light() {
    use craft_theme::ColorToken as T;
    let mut window = Window::editing(ScriptedFiles::new());
    window.press("Both, Mode");
    let buttons: Vec<Rect> = window.harness.query_all_by_label("Button, change it").map(|node| node.rect()).collect();
    assert_eq!(buttons.len(), 2, "light and dark each have their parts");
    let dark = window.colour(T::SurfaceControl);
    let light = buttons.into_iter().min_by(|a, b| a.left().total_cmp(&b.left())).expect("a button");
    window.click_at(light.center(), Modifiers::NONE);
    assert!(window.has("In light only"), "{:?}", window.names());
    retype(&mut window, "Hex value", "#1f8a8c");
    assert_eq!(window.colour(T::SurfaceControl), dark);
}

#[test]
fn a_colour_button_opens_its_own_popup_and_takes_typing() {
    let mut window = Window::editing(ScriptedFiles::new());
    let before = window.colour(craft_theme::ColorToken::AccentSolid);
    retype(&mut window, "Accent, hex value", "#c2562d");
    assert_ne!(window.colour(craft_theme::ColorToken::AccentSolid), before);
    window.press("Accent, choose a colour");
    assert!(window.has("Shade, arrow keys change it"), "{:?}", window.names());
    let shown = window.colour(craft_theme::ColorToken::AccentSolid);
    window.press("Hue");
    assert_ne!(window.colour(craft_theme::ColorToken::AccentSolid), shown);
    // A click beside everything closes it.
    window.click_at(Pos2::new(700.0, 895.0), Modifiers::NONE);
    assert!(!window.has("Shade, arrow keys change it"));
}

#[test]
fn keep_differences_moves_each_colour_and_same_colour_makes_them_one() {
    use craft_theme::ColorToken as T;
    let mut window = Window::editing(ScriptedFiles::new());
    let pair = |window: &mut Window| (window.colour(T::SurfaceControl), window.colour(T::SurfaceChrome));
    let before = pair(&mut window);
    assert_ne!(before.0, before.1);
    window.press("Button");
    let header = window.at("Header").center();
    window.click_at(header, Modifiers::COMMAND);
    window.press(KEEP);
    window.press("Shade, arrow keys change it");
    let apart = pair(&mut window);
    assert!(apart.0 != before.0 && apart.1 != before.1 && apart.0 != apart.1, "{before:?} {apart:?}");
    window.press("Same colour, How the colours change");
    // The middle of the square is chosen already, so another place in it is the change.
    let square = window.at("Shade, arrow keys change it");
    window.click_at(square.lerp_inside(vec2(0.25, 0.25)), Modifiers::NONE);
    let same = pair(&mut window);
    assert_eq!(same.0, same.1);
}

#[test]
fn settings_turn_the_window_light() {
    let mut window = Window::new();
    window.press("Settings");
    window.press("Light, ThemeCraft looks");
    assert!(window.app().studio.settings.get().light);
    window.key(Modifiers::NONE, Key::Escape);
    assert!(!window.has("ThemeCraft looks"));
}

#[test]
fn a_new_name_is_kept_when_the_editor_is_left() {
    let mut window = Window::editing(ScriptedFiles::new());
    retype(&mut window, "Theme name", "Harbour");
    window.press("Themes");
    window.until("the name is in the list", |window| window.app().studio.themes().iter().any(|theme| theme.name == "Harbour"));
}
