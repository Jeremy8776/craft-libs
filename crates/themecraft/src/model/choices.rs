//! A theme as the person made it: one built-in look, and their own choices over it.
//!
//! A theme file holds seeds, pins and shape, with nothing that says which of them the person chose. [`Choices::of`]
//! reads their choices back by comparing the theme with the look, and [`build`] makes the theme again from the look and
//! the choices. Every edit is: read the choices, change one, build. So putting a colour back, or moving every choice to
//! another look, is the same step as setting one.
//!
//! Invariant: `Choices::of(&build(look, c), look)` gives choices that build the same theme. [`Choices::of`] answers
//! `None` for a theme it cannot rebuild exactly, so an edit never drops what it does not understand.

use std::collections::BTreeMap;

use craft_theme::edit::Seed;
use craft_theme::graph::DependencyGraph;
use craft_theme::{AppIconSetId, ColorToken, IconPackId, Mode, ModePins, Pins, Rgba, SeedOverrides, ShapeSeed, StatusKind, ThemeDef, explain};

use crate::docket::appearance;

/// Both modes, light first.
pub const MODES: [Mode; 2] = [Mode::Light, Mode::Dark];

/// Every status colour, with the seed it is.
pub const STATUSES: [(StatusKind, Seed); 4] =
    [(StatusKind::Good, Seed::Good), (StatusKind::Warn, Seed::Warn), (StatusKind::Bad, Seed::Bad), (StatusKind::Info, Seed::Info)];

/// A fill and the text on it. Choosing the fill lets the text follow it, unless the person chose the text too.
const FILL_AND_TEXT: [(ColorToken, ColorToken); 2] =
    [(ColorToken::StateSelected, ColorToken::TextOnSelected), (ColorToken::AccentStrong, ColorToken::TextOnStrong)];

/// No corner, edge, handle or well chosen.
const NO_SHAPE: ShapeSeed = ShapeSeed { radius: None, radius_offset: None, button_radius: None, edge: None, knob: None, wells: None };

/// The modes `theme` has, light first.
pub fn modes_of(theme: &ThemeDef) -> Vec<Mode> {
    MODES.into_iter().filter(|mode| theme.variants.mode_for(*mode) == *mode).collect()
}

/// The place of `mode` in a pair of values.
pub fn at(mode: Mode) -> usize {
    usize::from(mode == Mode::Dark)
}

/// A colour set by hand: the colour, or the token it copies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pin {
    /// This colour.
    Color(Rgba),
    /// What this token shows.
    Same(ColorToken),
}

/// What the person chose over a look. Everything left out follows the look.
#[derive(Clone, Debug, PartialEq)]
pub struct Choices {
    /// The accent, for light and dark alike.
    pub accent: Option<Rgba>,
    /// The colour every grey comes from, light then dark.
    pub base: [Option<Rgba>; 2],
    /// The status colours, in the order of [`STATUSES`].
    pub status: [Option<Rgba>; 4],
    /// Single colours, light then dark.
    pub pins: [BTreeMap<ColorToken, Pin>; 2],
    /// Corners, edges, handles and wells.
    pub shape: ShapeSeed,
    /// The icon pack.
    pub icon_pack: Option<IconPackId>,
    /// The app icons.
    pub app_icons: Option<AppIconSetId>,
}

impl Default for Choices {
    fn default() -> Self {
        let pins = [BTreeMap::new(), BTreeMap::new()];
        Choices { accent: None, base: [None; 2], status: [None; 4], pins, shape: NO_SHAPE, icon_pack: None, app_icons: None }
    }
}

impl Choices {
    /// How many choices there are: the fewer, the nearer the theme is to the look.
    pub fn count(&self) -> usize {
        let shape = [
            self.shape.radius.is_some(),
            self.shape.button_radius.is_some(),
            self.shape.edge.is_some(),
            self.shape.knob.is_some(),
            self.shape.wells.is_some(),
        ];
        let single = usize::from(self.accent.is_some()) + self.base.iter().chain(&self.status).flatten().count();
        single + shape.into_iter().filter(|own| *own).count() + self.pins.iter().map(BTreeMap::len).sum::<usize>()
    }

    /// The choices that make `theme` out of `look`; `None` when no choices do.
    pub fn of(theme: &ThemeDef, look: &ThemeDef) -> Option<Choices> {
        let mut choices = Choices::default();
        let accents = |def: &ThemeDef| (def.seeds.accent, def.mode_seeds.light.accent, def.mode_seeds.dark.accent);
        if accents(theme) != accents(look) {
            choices.accent = Some(theme.seeds.accent);
        }
        for (i, (kind, _)) in STATUSES.into_iter().enumerate() {
            let seeds = |def: &ThemeDef| (*def.seeds.status.get(kind), *def.mode_seeds.light.status.get(kind), *def.mode_seeds.dark.status.get(kind));
            if seeds(theme) != seeds(look) {
                choices.status[i] = Some(*theme.seeds.status.get(kind));
            }
        }
        for mode in MODES {
            let neutral = theme.mode_seeds.get(mode).neutral;
            if neutral != look.mode_seeds.get(mode).neutral {
                choices.base[at(mode)] = Some(neutral?);
            }
        }
        let (own, from) = (theme.shape.unwrap_or(NO_SHAPE), look.shape.unwrap_or(NO_SHAPE));
        choices.shape = ShapeSeed {
            radius: own.radius.filter(|_| own.radius != from.radius || own.radius_offset != from.radius_offset),
            radius_offset: None,
            button_radius: own.button_radius.filter(|_| own.button_radius != from.button_radius),
            edge: own.edge.filter(|_| own.edge != from.edge),
            knob: own.knob.filter(|_| own.knob != from.knob),
            wells: own.wells.filter(|_| own.wells != from.wells),
        };
        choices.icon_pack = theme.icon_pack.clone().filter(|_| theme.icon_pack != look.icon_pack);
        choices.app_icons = theme.app_icons.clone().filter(|_| theme.app_icons != look.app_icons);
        // What is left over is single colours: the ones the theme holds and the look with the choices so far does not.
        let plain = build(look, &choices);
        for mode in MODES {
            let (held, base) = (theme.pins.get(mode), plain.pins.get(mode));
            choices.pins[at(mode)] = pins(held).filter(|(token, pin)| pin_of(base, *token) != Some(*pin)).collect();
        }
        same_look(theme, &build(look, &choices)).then_some(choices)
    }
}

fn pins(pins: &Pins) -> impl Iterator<Item = (ColorToken, Pin)> + '_ {
    let colors = pins.colors.iter().filter(|(token, _)| !pins.refs.contains_key(token)).map(|(token, color)| (*token, Pin::Color(*color)));
    colors.chain(pins.refs.iter().map(|(token, to)| (*token, Pin::Same(*to))))
}

fn pin_of(pins: &Pins, token: ColorToken) -> Option<Pin> {
    pins.refs.get(&token).map(|to| Pin::Same(*to)).or_else(|| pins.colors.get(&token).map(|color| Pin::Color(*color)))
}

/// Whether `a` and `b` look the same: everything but who they are.
fn same_look(a: &ThemeDef, b: &ThemeDef) -> bool {
    identified_as(b.clone(), a) == *a
}

/// `theme` under the identity of `whose`: its id, name, version, author, description and origin.
pub fn identified_as(mut theme: ThemeDef, whose: &ThemeDef) -> ThemeDef {
    theme.id.clone_from(&whose.id);
    theme.name.clone_from(&whose.name);
    theme.version = whose.version;
    theme.based_on.clone_from(&whose.based_on);
    theme.author.clone_from(&whose.author);
    theme.description.clone_from(&whose.description);
    theme
}

fn pins_mut(pins: &mut ModePins, mode: Mode) -> &mut Pins {
    match mode {
        Mode::Light => &mut pins.light,
        Mode::Dark => &mut pins.dark,
    }
}

fn seeds_mut(theme: &mut ThemeDef, mode: Mode) -> &mut SeedOverrides {
    match mode {
        Mode::Light => &mut theme.mode_seeds.light,
        Mode::Dark => &mut theme.mode_seeds.dark,
    }
}

fn status_mut<T>(status: &mut craft_theme::Status<T>, kind: StatusKind) -> &mut T {
    match kind {
        StatusKind::Good => &mut status.good,
        StatusKind::Warn => &mut status.warn,
        StatusKind::Bad => &mut status.bad,
        StatusKind::Info => &mut status.info,
    }
}

fn unpin(pins: &mut Pins, tokens: &[ColorToken]) {
    pins.colors.retain(|token, _| !tokens.contains(token));
    pins.refs.retain(|token, _| !tokens.contains(token));
}

/// `look` with `choices` made, under the look's own identity.
pub fn build(look: &ThemeDef, choices: &Choices) -> ThemeDef {
    let mut theme = match choices.accent.filter(|accent| *accent != look.seeds.accent) {
        Some(accent) => look.with_accent(accent),
        None => look.clone(),
    };
    let status: Vec<(StatusKind, Seed, Rgba)> = STATUSES
        .into_iter()
        .zip(choices.status)
        .filter_map(|((kind, seed), color)| Some((kind, seed, color.filter(|color| color != look.seeds.status.get(kind))?)))
        .collect();
    for &(kind, _, color) in &status {
        *status_mut(&mut theme.seeds.status, kind) = color;
        *status_mut(&mut theme.mode_seeds.light.status, kind) = None;
        *status_mut(&mut theme.mode_seeds.dark.status, kind) = None;
    }
    for mode in modes_of(look) {
        let base = choices.base[at(mode)];
        if base.is_some() || !status.is_empty() {
            // The look's own pins under a chosen seed give way to it.
            let graph = DependencyGraph::from_explained(&explain(look, appearance(mode), None));
            for &(_, seed, _) in &status {
                unpin(pins_mut(&mut theme.pins, mode), &graph.hand_set_under(seed));
            }
            if let Some(base) = base {
                unpin(pins_mut(&mut theme.pins, mode), &graph.hand_set_under(Seed::Neutral));
                // The panel is the colour itself; the seed gives every other grey its tint.
                pins_mut(&mut theme.pins, mode).colors.insert(ColorToken::SurfacePanel, base);
                seeds_mut(&mut theme, mode).neutral = Some(base);
            }
        }
        let own = &choices.pins[at(mode)];
        for (fill, text) in FILL_AND_TEXT {
            if own.contains_key(&fill) && !own.contains_key(&text) {
                unpin(pins_mut(&mut theme.pins, mode), &[text]);
            }
        }
        for (token, pin) in own {
            let held = pins_mut(&mut theme.pins, mode);
            unpin(held, &[*token]);
            match pin {
                Pin::Color(color) => drop(held.colors.insert(*token, *color)),
                Pin::Same(to) => drop(held.refs.insert(*token, *to)),
            }
        }
    }
    if choices.shape != NO_SHAPE {
        let from = look.shape.unwrap_or(NO_SHAPE);
        let mut shape = choices.shape.over(from);
        if choices.shape.radius.is_some() {
            shape.radius_offset = None;
        }
        theme.shape = Some(shape);
    }
    if choices.icon_pack.is_some() {
        theme.icon_pack.clone_from(&choices.icon_pack);
    }
    if choices.app_icons.is_some() {
        theme.app_icons.clone_from(&choices.app_icons);
    }
    theme
}

/// How many more choices a remembered look may need than the nearest one before the nearest is taken instead. Undo can
/// return to a theme made on another look, which then needs a pin for almost every colour.
const LOOK_SLACK: usize = 6;

/// The look `theme` was made on and the choices over it: `remembered` where it fits, else the one of `looks` that needs
/// the fewest choices, else `own`, the theme as it was opened. `None` when not even that makes `theme`: the theme is
/// then a look of its own, so that one made elsewhere is kept whole.
pub fn look_of<'a>(theme: &ThemeDef, remembered: Option<&'a ThemeDef>, looks: &'a [ThemeDef], own: &'a ThemeDef) -> Option<(&'a ThemeDef, Choices)> {
    let held = remembered.and_then(|look| Some((look, Choices::of(theme, look)?)));
    if let Some((look, choices)) = &held
        && choices.count() <= LOOK_SLACK
    {
        return Some((look, choices.clone()));
    }
    let nearest = looks.iter().filter_map(|look| Some((look, Choices::of(theme, look)?))).min_by_key(|(_, choices)| choices.count());
    match (held, nearest) {
        (Some(held), Some(nearest)) if held.1.count() > nearest.1.count() + LOOK_SLACK => Some(nearest),
        (Some(held), _) => Some(held),
        (None, Some(nearest)) => Some(nearest),
        (None, None) => Some((own, Choices::of(theme, own)?)),
    }
}
