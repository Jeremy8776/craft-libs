//! The themes on this PC, without a window.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

use craft_behavior::edit_history::Step;
use craft_host::{Picked, ScriptedFiles};
use craft_settings::Location;
use craft_theme::{ColorToken, Mode, Rgba, ThemeId, builtins};
use craft_theme_store::SuiteClient;
use craft_themecraft::model::keys::ColorKey;
use craft_themecraft::model::studio::{News, Saved, Studio};
use craft_themecraft::model::{APPS, icons, users_of};
use craft_ui_contract::primitives::IconSet;

const TEAL: Rgba = Rgba::rgb(0x1F, 0x8A, 0x8C);
const FILL: ColorKey = ColorKey::Token(ColorToken::SurfaceControl);

fn studio(files: ScriptedFiles) -> (Studio, Arc<ScriptedFiles>) {
    let files = Arc::new(files);
    let mut studio = Studio::new(SuiteClient::memory(), files.clone(), Location::Memory);
    studio.sync();
    (studio, files)
}

/// Runs frames until `done`, and fails when it never is.
fn until(studio: &mut Studio, what: &str, mut done: impl FnMut(&mut Studio) -> bool) {
    let end = Instant::now() + Duration::from_secs(10);
    while !done(studio) {
        assert!(Instant::now() < end, "never: {what}; {:?}", studio.take_news());
        studio.sync();
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// A studio with one new theme open.
fn opened() -> (Studio, ThemeId) {
    let (mut studio, _) = studio(ScriptedFiles::new());
    studio.create(&builtins()[0], "photocraft");
    until(&mut studio, "the new theme opens", |studio| studio.is_ready());
    let id = studio.open_id().expect("an open theme").clone();
    (studio, id)
}

fn fill(studio: &mut Studio) -> String {
    let view = studio.view().expect("an open theme");
    let tokens = craft_theme::resolve(&view.theme, craft_themecraft::docket::appearance(Mode::Dark), None).tokens;
    tokens.color(ColorToken::SurfaceControl).to_hex()
}

#[test]
fn a_new_theme_is_in_the_list_and_saves_its_changes_by_itself() {
    let (mut studio, id) = opened();
    assert_eq!(studio.themes().iter().map(|theme| &theme.id).collect::<Vec<_>>(), [&id]);
    assert_eq!(studio.settings.get().note(&id).template, "photocraft");
    studio.change("Fill", false, |choices| FILL.set(choices, Mode::Dark, Some(TEAL)));
    assert_eq!(studio.saved(), Saved::Soon);
    until(&mut studio, "the change is saved", |studio| studio.saved() == Saved::Yes);
    studio.close();
    studio.open(&id);
    until(&mut studio, "the theme opens again", |studio| studio.is_ready());
    assert_eq!(fill(&mut studio), TEAL.to_hex());
}

#[test]
fn a_drag_shows_at_once_and_is_one_undo_step() {
    let (mut studio, _) = opened();
    let before = fill(&mut studio);
    for shade in 10..20 {
        studio.change("Fill", true, |choices| FILL.set(choices, Mode::Dark, Some(Rgba::rgb(shade, 80, 90))));
        assert_eq!(fill(&mut studio), Rgba::rgb(shade, 80, 90).to_hex());
    }
    studio.settle(true);
    assert!(!studio.is_live());
    studio.step(Step::Undo);
    assert_eq!(fill(&mut studio), before);
    assert!(!studio.can_step(Step::Undo));
    studio.step(Step::Redo);
    assert_eq!(fill(&mut studio), Rgba::rgb(19, 80, 90).to_hex());
}

#[test]
fn another_look_keeps_the_choices_and_undo_brings_the_first_look_back() {
    let (mut studio, _) = opened();
    studio.change("Fill", false, |choices| FILL.set(choices, Mode::Dark, Some(TEAL)));
    let first = studio.view().expect("a view").theme.clone();
    let other = builtins().iter().skip(1).find(|look| look.variants == builtins()[0].variants).expect("a second look");
    studio.set_look(other.id.as_str());
    assert_eq!(studio.view().expect("a view").look.id, other.id);
    assert_eq!(fill(&mut studio), TEAL.to_hex());
    studio.step(Step::Undo);
    assert_eq!(*studio.view().expect("a view").theme, *first);
}

#[test]
fn replacing_an_icon_is_one_undo_step_and_survives_another_icon_set() {
    let (mut studio, _) = opened();
    let names = craft_ui_contract::primitives::icon_names();
    let shown = |studio: &mut Studio| {
        let view = studio.view().expect("a view");
        let set = icons::set_of(&view.theme, view.pack.as_deref());
        (set, icons::drawn_as(view.pack.as_deref(), set, "eye", names).to_owned())
    };
    let start = shown(&mut studio);
    studio.set_icon("eye", "folder");
    assert_eq!(shown(&mut studio).1, "folder");
    studio.set_icon_set(IconSet::Phosphor);
    assert_eq!(shown(&mut studio), (IconSet::Phosphor, "folder".to_owned()));
    studio.step(Step::Undo);
    assert_eq!(shown(&mut studio), (start.0, "folder".to_owned()));
    studio.step(Step::Undo);
    assert_eq!(shown(&mut studio), start);
    assert!(!studio.can_step(Step::Undo));
    studio.step(Step::Redo);
    assert_eq!(shown(&mut studio).1, "folder");
    until(&mut studio, "the icons are saved", |studio| studio.saved() == Saved::Yes);
    studio.set_icon("eye", "eye");
    assert_eq!(shown(&mut studio), start);
}

#[test]
fn an_icon_replaced_in_a_copy_leaves_the_first_theme_alone() {
    let (mut studio, first) = opened();
    studio.set_icon("eye", "folder");
    until(&mut studio, "the icon is saved", |studio| studio.saved() == Saved::Yes);
    studio.copy(&first);
    until(&mut studio, "the copy is listed", |studio| studio.themes().len() == 2);
    let copy = studio.themes().iter().map(|theme| theme.id.clone()).find(|id| *id != first).expect("a copy");
    studio.open(&copy);
    until(&mut studio, "the copy opens with its icons", |studio| studio.is_ready() && studio.view().is_some_and(|view| view.pack.is_some()));
    studio.set_icon("folder", "eye");
    until(&mut studio, "the copy is saved", |studio| studio.saved() == Saved::Yes);
    let packs = studio.themes().iter().map(|theme| theme.theme.icon_pack.clone()).collect::<Vec<_>>();
    assert!(packs.iter().all(Option::is_some) && packs[0] != packs[1], "{packs:?}");
}

#[test]
fn a_theme_in_use_can_be_deleted_and_its_apps_go_back_to_the_standard_theme() {
    for all in [false, true] {
        let (mut studio, id) = opened();
        let apps: BTreeSet<&str> = APPS.iter().map(|(app, _)| *app).take(if all { APPS.len() } else { 3 }).collect();
        studio.use_in(&id, &apps);
        until(&mut studio, "the apps take the theme", |studio| !studio.client.is_pending());
        assert_eq!(users_of(&studio.client, &id).into_iter().collect::<BTreeSet<_>>(), apps);
        studio.take_news();
        studio.delete(&id);
        assert!(studio.themes().is_empty() && studio.open_id().is_none());
        let mut said = Vec::new();
        until(&mut studio, "the theme is deleted", |studio| {
            said.extend(studio.take_news());
            said.iter().any(|news| matches!(news, News::Say(text) if text.ends_with("is deleted")))
        });
        assert!(users_of(&studio.client, &id).is_empty());
    }
}

#[test]
fn an_app_keeps_its_place_when_another_is_taken_off() {
    let (mut studio, id) = opened();
    studio.use_in(&id, &APPS.iter().map(|(app, _)| *app).collect());
    let some = BTreeSet::from(["wordcraft", "figcraft"]);
    studio.use_in(&id, &some);
    until(&mut studio, "the apps follow", |studio| !studio.client.is_pending());
    assert_eq!(users_of(&studio.client, &id).into_iter().collect::<BTreeSet<_>>(), some);
}

#[test]
fn an_exported_theme_opens_again_with_its_replaced_icon() {
    let path = std::path::PathBuf::from("my.crafttheme");
    let (mut studio, files) = studio(ScriptedFiles::answering([Picked::Saved { path: path.clone(), file_type: None }]));
    studio.create(&builtins()[0], "photocraft");
    until(&mut studio, "the new theme opens", |studio| studio.is_ready());
    studio.set_icon("eye", "folder");
    studio.change("Fill", false, |choices| FILL.set(choices, Mode::Dark, Some(TEAL)));
    until(&mut studio, "the theme is saved", |studio| studio.saved() == Saved::Yes);
    let id = studio.open_id().expect("an open theme").clone();
    studio.close();
    studio.export(&id);
    until(&mut studio, "the file is written", |_| files.file(&path).is_some());
    let bytes = files.file(&path).expect("a file");

    let (mut other, _) = self::studio(ScriptedFiles::new());
    other.add_file(&bytes);
    until(&mut other, "the file opens", |studio| studio.is_ready() && studio.view().is_some_and(|view| view.pack.is_some()));
    assert_eq!(fill(&mut other), TEAL.to_hex());
}

#[test]
fn a_file_that_is_no_theme_is_refused_in_words() {
    let (mut studio, _) = studio(ScriptedFiles::new());
    for bytes in [&b""[..], b"{}", b"\xff\xfe", b"[1,2"] {
        studio.add_file(bytes);
        let mut said = false;
        until(&mut studio, "the refusal", |studio| {
            said |= studio.take_news().iter().any(|news| matches!(news, News::Say(text) if text.starts_with("The theme was not added")));
            said
        });
    }
    assert!(studio.themes().is_empty());
}

#[test]
fn closing_the_window_saves_a_change_that_was_just_made() {
    let (mut studio, id) = opened();
    studio.change("Fill", true, |choices| FILL.set(choices, Mode::Dark, Some(TEAL)));
    studio.finish(Duration::from_secs(5));
    assert!(!studio.is_unsaved());
    let saved = studio.themes().into_iter().find(|theme| theme.id == id).expect("the theme").theme.clone();
    assert!(saved.pins.dark.colors.values().any(|color| *color == TEAL));
}

#[test]
fn a_picture_chosen_in_a_copy_leaves_the_first_theme_alone() {
    let drawing =
        |color: &str| format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\"><path d=\"M0 0h24v24H0z\" fill=\"{color}\"/></svg>");
    let (mut studio, first) = opened();
    studio.set_app_picture("photocraft", Some(drawing("#1f8a8c").as_bytes()));
    until(&mut studio, "the picture is saved", |studio| studio.saved() == Saved::Yes);
    studio.copy(&first);
    until(&mut studio, "the copy is listed", |studio| studio.themes().len() == 2);
    let copy = studio.themes().iter().map(|theme| theme.id.clone()).find(|id| *id != first).expect("a copy");
    studio.open(&copy);
    until(&mut studio, "the copy opens with its pictures", |studio| studio.is_ready() && studio.view().is_some_and(|view| view.app_icons.is_some()));
    studio.set_app_picture("wordcraft", Some(drawing("#c2562d").as_bytes()));
    assert_eq!(studio.view().expect("a view").app_icons.as_ref().expect("app pictures").apps.len(), 2, "the copy keeps the first picture");
    until(&mut studio, "the copy is saved", |studio| studio.saved() == Saved::Yes);
    let sets = studio.themes().iter().map(|theme| theme.theme.app_icons.clone()).collect::<Vec<_>>();
    assert!(sets.iter().all(Option::is_some) && sets[0] != sets[1], "{sets:?}");
}

#[test]
fn a_theme_no_look_makes_is_kept_whole_when_undo_goes_past_its_opening() {
    let (mut studio, _) = studio(ScriptedFiles::new());
    let mut theme = craft_theme::edit::copy_of(&builtins()[0], "From elsewhere").expect("a copy");
    theme.mode_seeds.dark.accent = Some(TEAL);
    let file = craft_theme::format::to_file(&theme).and_then(|file| craft_theme::format::write(&file)).expect("a file");
    studio.add_file(file.as_bytes());
    until(&mut studio, "the file opens", |studio| studio.is_ready());
    let id = studio.open_id().expect("an open theme").clone();
    let before = fill(&mut studio);
    studio.change("Fill", false, |choices| FILL.set(choices, Mode::Dark, Some(TEAL)));
    studio.close();
    studio.open(&id);
    until(&mut studio, "the theme opens again", |studio| studio.is_ready());
    assert_eq!(fill(&mut studio), TEAL.to_hex());
    studio.step(Step::Undo);
    assert_eq!(fill(&mut studio), before);
    studio.change("Text", false, |choices| ColorKey::Token(ColorToken::TextMuted).set(choices, Mode::Dark, Some(TEAL)));
    assert_eq!(fill(&mut studio), before, "another change does not bring the undone one back");
    assert_eq!(studio.view().expect("a view").theme.mode_seeds.dark.accent, Some(TEAL));
}
