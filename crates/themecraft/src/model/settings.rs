//! ThemeCraft's own settings: how its window looks, and what it remembers about each theme that a theme file has no
//! place for. They are in a folder of their own, apart from the component gallery's settings.

use std::collections::BTreeMap;

use chrono::{DateTime, Local, TimeDelta, Utc};
use craft_settings::Settings;
use craft_theme::ThemeId;
use serde::{Deserialize, Serialize};

/// What ThemeCraft remembers about one theme.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ThemeNote {
    /// The template it is designed on; empty until one was chosen.
    pub template: String,
    /// The built-in look its choices are over.
    pub look: String,
    /// When it was last edited here, in seconds since 1970 (UTC); 0 when it was not.
    pub edited: i64,
}

/// The settings file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    /// Whether the window is light.
    pub light: bool,
    /// Whether the editor shows the Layers panel.
    pub layers: bool,
    /// Whether the editor shows the All colours panel.
    pub colours: bool,
    /// What is remembered about each theme, by id.
    pub themes: BTreeMap<String, ThemeNote>,
}

impl Default for AppSettings {
    fn default() -> Self {
        AppSettings { light: false, layers: true, colours: false, themes: BTreeMap::new() }
    }
}

impl Settings for AppSettings {
    const APP_ID: &'static str = "themecraft-app";
    const SCHEMA_VERSION: u32 = 1;
}

impl AppSettings {
    /// What is remembered about theme `id`.
    pub fn note(&self, id: &ThemeId) -> ThemeNote {
        self.themes.get(id.as_str()).cloned().unwrap_or_default()
    }

    /// What is remembered about theme `id`, to change.
    pub fn note_mut(&mut self, id: &ThemeId) -> &mut ThemeNote {
        self.themes.entry(id.as_str().to_owned()).or_default()
    }
}

/// When a theme was last edited, as a card says it.
pub fn edited_words(seconds: i64, now: DateTime<Local>) -> String {
    let Some(at) = DateTime::<Utc>::from_timestamp(seconds, 0).filter(|_| seconds > 0) else { return "Not edited here yet".to_owned() };
    let (day, today) = (at.with_timezone(&Local).date_naive(), now.date_naive());
    if day >= today {
        "Edited today".to_owned()
    } else if today - day == TimeDelta::days(1) {
        "Edited yesterday".to_owned()
    } else {
        format!("Edited {}", day.format("%d/%m/%Y"))
    }
}
