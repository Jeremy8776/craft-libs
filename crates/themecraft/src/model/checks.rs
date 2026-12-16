//! Text the person's changes made hard to read, in words, and the fix for it. A pair of colours the look itself draws
//! too close is the look's design and is never listed.

use craft_theme::edit::{Scope, apply_all};
use craft_theme::report::{IssueGroup, fix_edits, fixes, issue_groups};
use craft_theme::{ColorToken, Contrast, Explained, Lab, Mode, Rgba, Srgba, ThemeDef, explain, resolve};

use super::choices::{Choices, MODES, STATUSES, build, modes_of};
use super::keys::ColorKey;
use crate::docket::appearance;

/// How often the fix looks again: moving one colour can make another pair fall short.
const ROUNDS: usize = 8;
/// How closely the fix looks for the least a chosen colour has to move, in halvings of the whole way.
const HALVINGS: usize = 5;

/// One pair that is hard to read in one mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Issue {
    /// The mode it shows in.
    pub mode: Mode,
    /// The text or mark.
    pub text: ColorToken,
    /// What it is on.
    pub on: ColorToken,
}

impl Issue {
    /// The issue as listed: "Text on buttons, dark". The text of messages is on every surface, so it is one line.
    pub fn words(&self) -> String {
        let on = ColorKey::Token(self.on).name().to_lowercase();
        let mode = if self.mode == Mode::Dark { "dark" } else { "light" };
        if self.text.path().starts_with("status.") {
            return format!("Success, warning and error messages, {mode}");
        }
        format!("{} on {on}, {mode}", ColorKey::Token(self.text).name())
    }
}

/// What a person is told about `issues`, each thing once.
pub fn lines(issues: &[Issue]) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for line in issues.iter().map(Issue::words) {
        if !lines.contains(&line) {
            lines.push(line);
        }
    }
    lines
}

fn explained(theme: &ThemeDef) -> Vec<(Mode, Explained)> {
    modes_of(theme).into_iter().map(|mode| (mode, explain(theme, appearance(mode), None))).collect()
}

fn groups(modes: &[(Mode, Explained)]) -> Vec<IssueGroup> {
    issue_groups(&modes.iter().map(|(mode, explained)| (*mode, explained)).collect::<Vec<_>>())
}

fn pairs(groups: &[IssueGroup]) -> Vec<Issue> {
    groups.iter().flat_map(|group| group.checks.iter().map(|(mode, _)| Issue { mode: *mode, text: group.fg, on: group.bg })).collect()
}

/// The pairs the look itself draws too close.
pub fn accepted(look: &ThemeDef) -> Vec<Issue> {
    pairs(&groups(&explained(look)))
}

/// What is hard to read in `theme` and is not in `accepted`.
pub fn issues(theme: &ThemeDef, accepted: &[Issue]) -> Vec<Issue> {
    pairs(&groups(&explained(theme))).into_iter().filter(|issue| !accepted.contains(issue)).collect()
}

/// `theme` with its text moved, as little as it needs, until nothing outside `accepted` is hard to read. What no text
/// colour can fix is left as it is.
pub fn fixed(theme: &ThemeDef, accepted: &[Issue]) -> ThemeDef {
    let mut theme = theme.clone();
    let mut left = usize::MAX;
    for _ in 0..ROUNDS {
        let modes = explained(&theme);
        let mut open = groups(&modes);
        for group in &mut open {
            let (fg, bg) = (group.fg, group.bg);
            group.checks.retain(|(mode, _)| !accepted.contains(&Issue { mode: *mode, text: fg, on: bg }));
        }
        open.retain(|group| !group.checks.is_empty());
        let count = pairs(&open).len();
        if count == 0 || count >= left {
            break;
        }
        left = count;
        let by_mode: Vec<(Mode, &Explained)> = modes.iter().map(|(mode, explained)| (*mode, explained)).collect();
        let edits = fix_edits(&theme, &Scope::new(None, Contrast::Standard), &fixes(&by_mode, &open));
        match apply_all(&theme, &edits) {
            Ok(next) => theme = next,
            Err(_) => break,
        }
    }
    theme
}

/// `choices` with the colours that make text hard to read moved towards the look's own, no further than they need. It
/// is for what no text colour can fix: one text colour is on dark panels and on a button the person made light.
pub fn eased(look: &ThemeDef, choices: &Choices, accepted: &[Issue]) -> Choices {
    let count = |choices: &Choices| issues(&build(look, choices), accepted).len();
    let without = |keys: &[(ColorKey, Mode)]| {
        let mut next = choices.clone();
        keys.iter().for_each(|(key, mode)| key.set(&mut next, *mode, None));
        next
    };
    let all = count(choices);
    let own = own_colors(choices);
    let mut causes: Vec<(ColorKey, Mode)> = own.iter().copied().filter(|key| count(&without(&[*key])) < all).collect();
    if count(&without(&causes)) > 0 {
        causes = own;
    }
    let mut best = without(&causes);
    let ends: Vec<(ColorKey, Mode, Rgba, Rgba)> = causes
        .into_iter()
        .map(|(key, mode)| {
            let value = |choices: &Choices| key.value(&resolve(&build(look, choices), appearance(mode), None).tokens, choices, mode);
            (key, mode, value(choices), value(&best))
        })
        .collect();
    let (mut near, mut far) = (0.0_f32, 1.0_f32);
    for _ in 0..HALVINGS {
        let share = f32::midpoint(near, far);
        let mut next = choices.clone();
        ends.iter().for_each(|(key, mode, from, to)| key.set(&mut next, *mode, Some(between(*from, *to, share))));
        if count(&next) == 0 {
            (best, far) = (next, share);
        } else {
            near = share;
        }
    }
    best
}

/// The colours the person chose, with a mode each shows in.
fn own_colors(choices: &Choices) -> Vec<(ColorKey, Mode)> {
    let shared = [ColorKey::Accent].into_iter().chain(STATUSES.iter().map(|(kind, _)| ColorKey::Status(*kind)));
    let shared = shared.map(|key| (key, Mode::Dark));
    let pins = MODES.into_iter().zip(&choices.pins).flat_map(|(mode, pins)| pins.keys().map(move |token| (ColorKey::Token(*token), mode)));
    let keys = shared.chain(MODES.map(|mode| (ColorKey::Base, mode))).chain(pins);
    keys.filter(|(key, mode)| key.is_own(choices, *mode)).collect()
}

fn between(from: Rgba, to: Rgba, share: f32) -> Rgba {
    let [from, to] = [from, to].map(|color| Srgba::from(color).to_lab());
    let mix = |a: f32, b: f32| a + (b - a) * share;
    Srgba::from_lab(Lab { l: mix(from.l, to.l), a: mix(from.a, to.a), b: mix(from.b, to.b) }).to_rgba()
}
