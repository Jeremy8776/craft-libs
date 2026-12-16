//! Which of this PC's apps use a theme, and giving a theme to apps or taking it away.

use std::collections::BTreeSet;

use craft_theme::{AppId, ModeChoice, ThemeDef, ThemeId, ThemePair, suite_apps};
use craft_theme_store::{Scope, SelectionChange, SuiteClient};

/// The apps a theme can be used in, with their names.
///
/// Today's apps read the suite's choice, so a theme reaches them when it is used in all of them. A choice for one app is
/// kept for the version of that app that reads its own ([`Scope::App`]).
pub const APPS: [(&str, &str); 12] = [
    ("photocraft", "PhotoCraft"),
    ("lightcraft", "LightCraft"),
    ("filmcraft", "FilmCraft"),
    ("wordcraft", "WordCraft"),
    ("figcraft", "FigCraft"),
    ("gridcraft", "GridCraft"),
    ("deckcraft", "DeckCraft"),
    ("designcraft", "DesignCraft"),
    ("effectcraft", "EffectCraft"),
    ("cadcraft", "CADCraft"),
    ("vectorcraft", "VectorCraft"),
    ("pdfcraft", "PDFCraft"),
];

/// The name of app `id`; the launcher for any other.
pub fn app_name(id: &str) -> &'static str {
    APPS.iter().find(|(app, _)| *app == id).map_or("Launcher", |(_, name)| name)
}

fn scope(app: &str) -> Option<Scope> {
    AppId::parse(app).ok().map(Scope::App)
}

/// The theme app `app` shows, as far as anyone chose one: the one for the mode it is in.
pub fn theme_of(client: &SuiteClient, app: &str) -> Option<ThemeId> {
    let choice = client.shown(&scope(app)?);
    match choice.mode {
        Some(ModeChoice::Light) => choice.theme_light,
        _ => choice.theme_dark.or(choice.theme_light),
    }
}

/// The apps that use theme `id`, changes on their way included.
pub fn users_of(client: &SuiteClient, id: &ThemeId) -> Vec<&'static str> {
    let uses = |app: &str| {
        let choice = scope(app).map(|scope| client.shown(&scope)).unwrap_or_default();
        [choice.theme_light, choice.theme_dark].iter().flatten().any(|theme| theme == id)
    };
    APPS.iter().filter(|(app, _)| uses(app)).map(|(app, _)| *app).collect()
}

/// The slots of the choice `held` that name `id`, changed to what `pair` has there; `None` when neither does.
fn instead(held: (Option<&ThemeId>, Option<&ThemeId>), id: &ThemeId, pair: &ThemePair) -> Option<SelectionChange> {
    let light = (held.0 == Some(id)).then(|| SelectionChange::theme_light(pair.light.clone()));
    let dark = (held.1 == Some(id)).then(|| SelectionChange::theme_dark(pair.dark.clone()));
    match (light, dark) {
        (Some(light), Some(dark)) => Some(light.then(dark)),
        (light, dark) => light.or(dark),
    }
}

/// What every app without a choice of its own shows: the suite's themes, the standard theme where none was chosen.
fn suite_pair(client: &SuiteClient) -> ThemePair {
    let suite = client.shown(&Scope::Suite);
    let standard = ThemeId::suite_default;
    ThemePair { light: suite.theme_light.unwrap_or_else(standard), dark: suite.theme_dark.unwrap_or_else(standard) }
}

/// Takes theme `id` away from every app but `keep`: the suite goes back to the standard theme, and an app to what the
/// suite shows. An app's other choices stay.
fn take_away(client: &mut SuiteClient, id: &ThemeId, keep: &BTreeSet<&str>) {
    let standard = ThemePair { light: ThemeId::suite_default(), dark: ThemeId::suite_default() };
    let suite = client.shown(&Scope::Suite);
    if let Some(change) = instead((suite.theme_light.as_ref(), suite.theme_dark.as_ref()), id, &standard) {
        client.change(Scope::Suite, change);
    }
    let pair = suite_pair(client);
    for (app, _) in suite_apps() {
        if keep.contains(app.as_str()) {
            continue;
        }
        let own = client.app_view(&app).own;
        if let Some(change) = instead((own.theme_light.as_ref(), own.theme_dark.as_ref()), id, &pair) {
            client.change(Scope::App(app), change);
        }
    }
}

/// Makes `apps` the apps that use `theme`: each of them takes it, and any other that used it goes back to what the
/// suite shows. All of [`APPS`] makes it the suite's theme, which apps installed later follow too.
pub fn spread(client: &mut SuiteClient, theme: &ThemeDef, apps: &BTreeSet<&str>) {
    let all = APPS.iter().all(|(app, _)| apps.contains(app));
    let pick = |client: &SuiteClient, scope: &Scope| {
        let change = SelectionChange::use_theme(theme.id.clone(), theme.variants);
        match client.shown(scope).mode {
            Some(mode) => change.showing(mode),
            None => change,
        }
    };
    if all {
        let change = pick(client, &Scope::Suite);
        client.change(Scope::Suite, change);
    } else {
        take_away(client, &theme.id, apps);
    }
    for app in apps {
        if users_of(client, &theme.id).contains(app) {
            continue;
        }
        if let Some(scope) = scope(app) {
            let change = pick(client, &scope);
            client.change(scope, change);
        }
    }
}

/// Takes theme `id` away from every app, so that it can be deleted.
pub fn free(client: &mut SuiteClient, id: &ThemeId) {
    take_away(client, id, &BTreeSet::new());
}
