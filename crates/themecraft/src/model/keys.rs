//! The colours a person can change, in plain words.

use craft_theme::edit::Seed;
use craft_theme::{ColorToken, Mode, Rgba, StatusKind, Tokens};

use super::choices::{Choices, Pin, STATUSES, at};

/// One colour of a theme a person can change.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ColorKey {
    /// The accent, the same in light and dark.
    Accent,
    /// The colour every grey comes from.
    Base,
    /// A status colour, the same in light and dark.
    Status(StatusKind),
    /// One colour by its token.
    Token(ColorToken),
}

/// The plain names of the colours people change; every other colour goes by the words of its token.
const NAMED: [(ColorToken, &str, &str); 10] = [
    (ColorToken::SurfaceChrome, "Header", "Menu and title bars"),
    (ColorToken::SurfacePanel, "Panels", "Side panels and cards"),
    (ColorToken::SurfaceControl, "Buttons", "Standard buttons"),
    (ColorToken::SurfaceSunken, "Fields", "Text boxes"),
    (ColorToken::SurfaceBackground, "Background", "Behind the panels"),
    (ColorToken::SurfaceCanvas, "Canvas", "Around the document"),
    (ColorToken::StateSelected, "Selection", "Chosen rows"),
    (ColorToken::TextNormal, "Text", "Main text"),
    (ColorToken::TextMuted, "Quiet text", "Labels and hints"),
    (ColorToken::LineDivider, "Dividers", "Lines between areas"),
];

/// `words` with a capital first letter.
pub(crate) fn capital(words: &str) -> String {
    let mut chars = words.chars();
    chars.next().map(|first| first.to_uppercase().chain(chars).collect()).unwrap_or_default()
}

impl ColorKey {
    /// The colours All colours lists first, in order.
    pub fn main() -> Vec<ColorKey> {
        NAMED.iter().map(|(token, ..)| ColorKey::Token(*token)).chain(STATUSES.iter().map(|(kind, _)| ColorKey::Status(*kind))).collect()
    }

    /// The rest of the colours a person may want, by token: text, surfaces, lines, accents, states and data. The inside
    /// colours of window buttons, overlays and bevels stay out of the list.
    pub fn rest() -> Vec<ColorKey> {
        let listed = ["surface.", "text.", "line.", "accent.", "state.", "data."];
        ColorToken::ALL
            .iter()
            .filter(|token| listed.iter().any(|group| token.path().starts_with(group)))
            .filter(|token| **token != ColorToken::AccentSolid && !NAMED.iter().any(|(named, ..)| named == *token))
            .map(|token| ColorKey::Token(*token))
            .collect()
    }

    /// The name shown.
    pub fn name(self) -> String {
        match self {
            ColorKey::Accent => "Accent".to_owned(),
            ColorKey::Base => "Base".to_owned(),
            ColorKey::Status(StatusKind::Good) => "Success".to_owned(),
            ColorKey::Status(StatusKind::Warn) => "Warning".to_owned(),
            ColorKey::Status(StatusKind::Bad) => "Error".to_owned(),
            ColorKey::Status(StatusKind::Info) => "Info".to_owned(),
            ColorKey::Token(token) => match NAMED.iter().find(|(named, ..)| *named == token) {
                Some((_, name, _)) => (*name).to_owned(),
                None => {
                    // `data.series.3` and `accent.hover` say little without their group; `text.faint` reads "Faint text".
                    let mut parts = token.path().split('.');
                    let group = parts.next().unwrap_or_default();
                    let rest = parts.collect::<Vec<_>>().join(" ").replace('_', " ");
                    capital(&match group {
                        "text" | "line" => format!("{rest} {group}"),
                        "accent" | "data" => format!("{group} {rest}"),
                        _ => rest,
                    })
                }
            },
        }
    }

    /// What the colour is on, in a few words; empty when its name says it.
    pub fn hint(self) -> &'static str {
        match self {
            ColorKey::Base => "Every grey, from one colour",
            ColorKey::Accent => "Main buttons, sliders and links",
            ColorKey::Status(_) => "",
            ColorKey::Token(token) => NAMED.iter().find(|(named, ..)| *named == token).map_or("", |(.., hint)| hint),
        }
    }

    /// Whether light and dark each have their own.
    pub fn by_mode(self) -> bool {
        matches!(self, ColorKey::Base | ColorKey::Token(_))
    }

    /// The colour as `mode` shows it, over a panel where it lets one through.
    pub fn value(self, tokens: &Tokens, choices: &Choices, mode: Mode) -> Rgba {
        let panel = tokens.color(ColorToken::SurfacePanel);
        match self {
            // The engine moves a chosen accent a little where a mode needs it; a person sees the colour they chose.
            ColorKey::Accent => choices.accent.unwrap_or_else(|| tokens.color(ColorToken::AccentSolid)),
            ColorKey::Base => choices.base[at(mode)].unwrap_or(panel),
            ColorKey::Status(kind) => choices.status[status_at(kind)].unwrap_or(tokens.color.status.get(kind).solid),
            ColorKey::Token(token) => over(tokens.color(token), panel),
        }
    }

    /// Whether the person chose it.
    pub fn is_own(self, choices: &Choices, mode: Mode) -> bool {
        match self {
            ColorKey::Accent => choices.accent.is_some(),
            ColorKey::Base => choices.base[at(mode)].is_some(),
            ColorKey::Status(kind) => choices.status[status_at(kind)].is_some(),
            ColorKey::Token(token) => choices.pins[at(mode)].contains_key(&token),
        }
    }

    /// Chooses `color`, or puts the look's colour back with `None`.
    pub fn set(self, choices: &mut Choices, mode: Mode, color: Option<Rgba>) {
        match self {
            ColorKey::Accent => choices.accent = color,
            ColorKey::Base => choices.base[at(mode)] = color,
            ColorKey::Status(kind) => choices.status[status_at(kind)] = color,
            ColorKey::Token(token) => {
                let pins = &mut choices.pins[at(mode)];
                match color {
                    Some(color) => drop(pins.insert(token, Pin::Color(color))),
                    None => drop(pins.remove(&token)),
                }
            }
        }
    }
}

fn status_at(kind: StatusKind) -> usize {
    STATUSES.iter().position(|(known, _): &(StatusKind, Seed)| *known == kind).unwrap_or(0)
}

/// `color` drawn over the opaque `under`.
pub fn over(color: Rgba, under: Rgba) -> Rgba {
    let share = f32::from(color.a()) / 255.0;
    let mix = |i: usize| (f32::from(color.0[i]) * share + f32::from(under.0[i]) * (1.0 - share)).round() as u8;
    Rgba::rgb(mix(0), mix(1), mix(2))
}
