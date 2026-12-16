//! The parts of a template a person can change, and the controls each one has.
//!
//! A part is a kind of thing (every standard button), never one single button, because that is what a theme can hold.
//! Icons and app icons are the exception: each icon is a part of its own.

use craft_theme::ColorToken as T;

use super::keys::{ColorKey, capital};
use super::usage::app_name;

/// A kind of thing on a template.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind {
    /// Menu and title bars.
    Header,
    /// Side panels and option bars.
    Panel,
    /// Panels that stand alone.
    Card,
    /// Behind the panels.
    Back,
    /// Around the document.
    Canvas,
    /// Standard buttons.
    Button,
    /// The main button.
    Primary,
    /// Sliders.
    Slider,
    /// Text boxes.
    Field,
    /// Chosen rows.
    Selected,
    /// The tool in use.
    Tool,
    /// Colour swatches.
    Swatch,
    /// Main text.
    Text,
    /// Labels and hints.
    Quiet,
    /// Picture clips on a timeline.
    Picture,
    /// Voice clips.
    Voice,
    /// Music clips.
    Music,
    /// One icon, by its name.
    Icon,
    /// One app's picture, by the app's id.
    AppIcon,
}

/// Which corners a part has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Corner {
    /// Buttons, up to fully round.
    Button,
    /// Text boxes, chosen rows and other small parts.
    Small,
    /// Cards.
    Card,
}

impl Corner {
    /// The roundest the slider goes, in points. For a button that is fully round.
    pub fn most(self) -> f32 {
        if self == Corner::Small { 14.0 } else { 20.0 }
    }
}

/// A choice between two shapes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    /// Flat or raised buttons.
    Edges,
    /// The handle of a slider.
    Handle,
    /// The shape of a colour swatch.
    Wells,
}

/// The controls of one kind of part.
struct About {
    name: &'static str,
    who: &'static str,
    colours: &'static [(T, &'static str)],
    accent: bool,
    corner: Option<Corner>,
    pick: Option<Pick>,
}

const fn about(name: &'static str, who: &'static str, colours: &'static [(T, &'static str)]) -> About {
    About { name, who, colours, accent: false, corner: None, pick: None }
}

impl Kind {
    fn about(self) -> About {
        match self {
            Kind::Header => about("Header", "Menu and title bars", &[(T::SurfaceChrome, "Fill"), (T::LineDivider, "Lines")]),
            Kind::Panel => about("Panel", "Side panels and option bars", &[(T::SurfacePanel, "Fill"), (T::LineDivider, "Lines")]),
            Kind::Card => About {
                corner: Some(Corner::Card),
                ..about("Card", "Panels that stand alone", &[(T::SurfacePanel, "Fill"), (T::LineBorder, "Outline")])
            },
            Kind::Back => about("Background", "Behind the panels", &[(T::SurfaceBackground, "Fill")]),
            Kind::Canvas => about("Canvas", "The space around your document", &[(T::SurfaceCanvas, "Fill")]),
            Kind::Button => About {
                corner: Some(Corner::Button),
                pick: Some(Pick::Edges),
                ..about("Button", "Every standard button", &[(T::SurfaceControl, "Fill"), (T::LineControlEdge, "Outline")])
            },
            Kind::Primary => About {
                accent: true,
                corner: Some(Corner::Button),
                pick: Some(Pick::Edges),
                ..about("Main button", "The main action on each screen", &[(T::AccentStrong, "Fill")])
            },
            Kind::Slider => About {
                accent: true,
                pick: Some(Pick::Handle),
                ..about("Slider", "Every slider", &[(T::SurfaceKnob, "Handle"), (T::SurfaceSunken, "Track")])
            },
            Kind::Field => About {
                corner: Some(Corner::Small),
                ..about("Text box", "Every box you type in", &[(T::SurfaceSunken, "Fill"), (T::LineControlEdge, "Outline")])
            },
            Kind::Selected => About {
                corner: Some(Corner::Small),
                ..about("Chosen row", "Whatever is selected", &[(T::StateSelected, "Fill"), (T::TextOnSelected, "Text")])
            },
            Kind::Tool => About {
                corner: Some(Corner::Small),
                ..about("Chosen tool", "The tool in use", &[(T::StateSelected, "Fill"), (T::TextOnSelected, "Icon")])
            },
            Kind::Swatch => About { pick: Some(Pick::Wells), ..about("Colour swatch", "Every colour swatch", &[]) },
            Kind::Text => about("Text", "Main text and icons", &[(T::TextNormal, "Text")]),
            Kind::Quiet => about("Quiet text", "Labels and hints", &[(T::TextMuted, "Text")]),
            Kind::Picture => About { corner: Some(Corner::Small), ..about("Picture clip", "Every picture clip", &[(T::DataSeries5, "Fill")]) },
            Kind::Voice => About { corner: Some(Corner::Small), ..about("Voice clip", "Every voice clip", &[(T::DataSeries3, "Fill")]) },
            Kind::Music => About { corner: Some(Corner::Small), ..about("Music clip", "Every music clip", &[(T::DataSeries6, "Fill")]) },
            Kind::Icon => about("Icon", "This icon wherever it appears", &[(T::TextNormal, "Icons and text")]),
            Kind::AppIcon => about("App icon", "This app, in the launcher and its window", &[]),
        }
    }

    /// The colours of the part with their names, as its popup lists them.
    fn colours(self) -> Vec<(ColorKey, &'static str)> {
        let about = self.about();
        let mut out: Vec<_> = about.colours.iter().map(|(token, name)| (ColorKey::Token(*token), *name)).collect();
        if about.accent {
            // A slider is its accent first; a main button is its fill first.
            out.insert(if self == Kind::Slider { 0 } else { out.len() }, (ColorKey::Accent, "Accent"));
        }
        out
    }

    /// The colour that stands for the part in a list.
    pub fn mark(self) -> Option<ColorKey> {
        self.colours().first().map(|(key, _)| *key)
    }
}

/// One part of a template: its kind and, for an icon, the icon's name or the app's id.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Part {
    /// What it is.
    pub kind: Kind,
    /// Which icon or app; empty for every other kind.
    pub tail: &'static str,
}

impl From<Kind> for Part {
    fn from(kind: Kind) -> Self {
        Part { kind, tail: "" }
    }
}

/// An icon's name in words.
pub fn icon_words(name: &str) -> String {
    capital(&name.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end_matches('_').replace(['_', '-'], " "))
}

impl Part {
    /// The part's name.
    pub fn name(self) -> String {
        match self.kind {
            Kind::Icon => format!("{} icon", icon_words(self.tail)),
            Kind::AppIcon => format!("{} icon", app_name(self.tail)),
            kind => kind.about().name.to_owned(),
        }
    }
}

/// The groups of the Layers panel.
const GROUPS: [(&str, &[Kind]); 7] = [
    ("Bars and panels", &[Kind::Header, Kind::Panel, Kind::Card, Kind::Back, Kind::Canvas]),
    ("Buttons", &[Kind::Button, Kind::Primary]),
    ("Controls", &[Kind::Slider, Kind::Field, Kind::Selected, Kind::Tool, Kind::Swatch]),
    ("Text", &[Kind::Text, Kind::Quiet]),
    ("Clips", &[Kind::Picture, Kind::Voice, Kind::Music]),
    ("Icons", &[Kind::Icon]),
    ("App icons", &[Kind::AppIcon]),
];

/// One group of the Layers panel and the parts of it a template shows.
#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    /// The group's name.
    pub name: &'static str,
    /// Its parts, each once.
    pub parts: Vec<Part>,
}

/// The parts `shown` on a template, by group; a group with none is left out.
pub fn groups(shown: &[Part]) -> Vec<Group> {
    let of = |kinds: &[Kind]| {
        let mut parts: Vec<Part> = Vec::new();
        for part in kinds.iter().flat_map(|kind| shown.iter().filter(move |part| part.kind == *kind)) {
            if !parts.contains(part) {
                parts.push(*part);
            }
        }
        parts
    };
    GROUPS.iter().map(|(name, kinds)| Group { name, parts: of(kinds) }).filter(|group| !group.parts.is_empty()).collect()
}

/// One colour control of the popup: what the colour does, and every colour it changes with the parts each one is on.
#[derive(Clone, Debug, PartialEq)]
pub struct Role {
    /// Fill, Outline, Text and so on.
    pub label: &'static str,
    /// The colours, each with the names of the parts it is on.
    pub keys: Vec<(ColorKey, String)>,
}

/// What the popup shows for the chosen parts.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Controls {
    /// The title.
    pub name: String,
    /// What the change reaches.
    pub who: String,
    /// The colours.
    pub colours: Vec<Role>,
    /// The corners, as one slider.
    pub corners: Vec<Corner>,
    /// The shapes to choose between.
    pub picks: Vec<Pick>,
    /// The one icon to choose a drawing for.
    pub icon: Option<&'static str>,
    /// Whether icons are among several parts, which then share the choice of icon set.
    pub icon_set: bool,
    /// The one app to choose a picture for.
    pub app: Option<&'static str>,
    /// Whether the parts are app icons only, which have nothing to change together.
    pub only_apps: bool,
}

/// `names` as one line, the rest counted.
pub fn listed(names: &[String]) -> String {
    match names.len() {
        0..=3 => names.join(", "),
        more => format!("{} and {} more", names.iter().take(3).map(String::as_str).collect::<Vec<_>>().join(", "), more - 3),
    }
}

const ROLES: [&str; 7] = ["Fill", "Outline", "Text", "Lines", "Accent", "Handle", "Track"];

/// The controls of `parts`: one part's own, or every control any of them has, joined by what it does. `all` is the
/// template's parts by group, and `tool` the icon of its chosen tool.
pub fn controls(parts: &[Part], all: &[Group], tool: Option<&'static str>) -> Controls {
    let Some(first) = parts.first() else { return Controls::default() };
    let one = parts.len() == 1;
    let mut out = Controls::default();
    for part in parts {
        let about = part.kind.about();
        for (key, name) in part.kind.colours() {
            // An icon is drawn in the text colour, so among several parts it counts as text.
            let label = if !one && matches!(part.kind, Kind::Icon | Kind::Tool) && name != "Fill" { "Text" } else { name };
            let place = if part.kind == Kind::Icon { "Icons".to_owned() } else { part.name() };
            let at = out.colours.iter().position(|role| role.label == label).unwrap_or_else(|| {
                out.colours.push(Role { label, keys: Vec::new() });
                out.colours.len() - 1
            });
            let Some(role) = out.colours.get_mut(at) else { continue };
            match role.keys.iter_mut().find(|(known, _)| *known == key) {
                Some((_, places)) if places.split(", ").any(|known| known == place) => {}
                Some((_, places)) => *places = format!("{places}, {place}"),
                None => role.keys.push((key, place)),
            }
        }
        out.corners.extend(about.corner.filter(|corner| !out.corners.contains(corner)));
        out.picks.extend(about.pick.filter(|pick| !out.picks.contains(pick)));
    }
    if one {
        let about = first.kind.about();
        out.name = if first.kind == Kind::AppIcon { first.name() } else { about.name.to_owned() };
        out.who = about.who.to_owned();
        out.icon = match first.kind {
            Kind::Icon => Some(first.tail),
            Kind::Tool => tool,
            _ => None,
        };
        out.app = (first.kind == Kind::AppIcon).then_some(first.tail);
    } else {
        out.colours.sort_by_key(|role| ROLES.iter().position(|label| *label == role.label));
        let whole = all.iter().find(|group| group.parts.len() == parts.len() && group.parts.iter().all(|part| parts.contains(part)));
        out.name = whole.map_or_else(|| format!("{} parts", parts.len()), |group| group.name.to_owned());
        out.who = listed(&parts.iter().map(|part| part.name()).collect::<Vec<_>>());
        out.icon_set = parts.iter().any(|part| part.kind == Kind::Icon);
        out.only_apps = parts.iter().all(|part| part.kind == Kind::AppIcon);
    }
    out
}
