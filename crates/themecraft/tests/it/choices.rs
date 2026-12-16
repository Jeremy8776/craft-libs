//! Reading the person's choices back from a theme, for every built-in look.

use craft_theme::{ColorToken, EdgeSeed, KnobShape, Mode, RadiusSet, Rgba, StatusKind, ThemeDef, builtins};
use craft_themecraft::docket::appearance;
use craft_themecraft::model::checks;
use craft_themecraft::model::choices::{Choices, MODES, build, look_of, modes_of};
use craft_themecraft::model::keys::ColorKey;

const TEAL: Rgba = Rgba::rgb(0x1F, 0x8A, 0x8C);
const PLUM: Rgba = Rgba::rgb(0x4A, 0x2E, 0x52);

/// One choice of every sort, and all of them together.
fn samples(look: &ThemeDef) -> Vec<Choices> {
    let mode = modes_of(look).first().copied().unwrap_or(Mode::Dark);
    let keys = [
        ColorKey::Accent,
        ColorKey::Base,
        ColorKey::Status(StatusKind::Bad),
        ColorKey::Token(ColorToken::SurfaceControl),
        ColorKey::Token(ColorToken::StateSelected),
        ColorKey::Token(ColorToken::SurfacePanel),
        ColorKey::Token(ColorToken::AccentStrong),
    ];
    let mut samples = vec![Choices::default()];
    let mut all = Choices::default();
    for key in keys {
        let mut one = Choices::default();
        key.set(&mut one, mode, Some(TEAL));
        key.set(&mut all, mode, Some(PLUM));
        samples.push(one);
    }
    all.shape.radius = Some(RadiusSet { sm: 1.0, control: 7.0, surface: 11.0, window: 12.0, panel: 3.0, button: 5.0, pill: 999.0 });
    all.shape.button_radius = Some(13.0);
    all.shape.knob = Some(KnobShape::Tab);
    all.shape.edge = Some(EdgeSeed::Flat);
    samples.push(all);
    samples
}

#[test]
fn every_choice_over_every_look_reads_back_to_the_same_theme() {
    for look in builtins() {
        for made in samples(look) {
            let theme = build(look, &made);
            let read = Choices::of(&theme, look).unwrap_or_else(|| panic!("{}: {made:?} does not read back", look.id));
            assert_eq!(build(look, &read), theme, "{}", look.id);
        }
    }
}

#[test]
fn a_chosen_colour_shows_and_putting_it_back_gives_the_look_again() {
    for look in builtins() {
        for mode in modes_of(look) {
            for key in ColorKey::main().into_iter().chain([ColorKey::Accent, ColorKey::Base]) {
                let mut choices = Choices::default();
                key.set(&mut choices, mode, Some(TEAL));
                let theme = build(look, &choices);
                let tokens = craft_theme::resolve(&theme, appearance(mode), None).tokens;
                assert_eq!(key.value(&tokens, &choices, mode).to_hex(), TEAL.to_hex(), "{} {key:?} {mode:?}", look.id);
                let mut read = Choices::of(&theme, look).expect("a theme made of choices");
                assert!(key.is_own(&read, mode), "{} {key:?} {mode:?}", look.id);
                key.set(&mut read, mode, None);
                assert_eq!(build(look, &read), *look, "{} {key:?} {mode:?}", look.id);
            }
        }
    }
}

#[test]
fn a_new_accent_keeps_the_colours_the_person_chose() {
    let look = &builtins()[0];
    let mut choices = Choices::default();
    ColorKey::Token(ColorToken::AccentStrong).set(&mut choices, Mode::Dark, Some(PLUM));
    ColorKey::Accent.set(&mut choices, Mode::Dark, Some(TEAL));
    let tokens = craft_theme::resolve(&build(look, &choices), appearance(Mode::Dark), None).tokens;
    assert_eq!(tokens.color(ColorToken::AccentStrong).to_hex(), PLUM.to_hex());
    let before = craft_theme::resolve(look, appearance(Mode::Dark), None).tokens;
    assert_ne!(tokens.color(ColorToken::AccentSolid), before.color(ColorToken::AccentSolid));
}

#[test]
fn the_look_is_found_again_without_being_remembered() {
    let looks = builtins();
    for look in looks {
        let mut choices = Choices::default();
        ColorKey::Token(ColorToken::SurfaceControl).set(&mut choices, modes_of(look)[0], Some(TEAL));
        let theme = build(look, &choices);
        let (found, read) = look_of(&theme, None, looks, &theme).expect("a look");
        assert_eq!(build(found, &read), craft_themecraft::model::choices::identified_as(theme.clone(), found), "{}", look.id);
        // A theme moved to another look by undo drops the look it no longer fits.
        let (found, _) = look_of(&theme, looks.iter().find(|other| other.id != look.id), looks, &theme).expect("a look");
        assert!(Choices::of(&theme, found).is_some(), "{}", look.id);
    }
}

#[test]
fn a_fill_no_text_can_be_read_on_moves_no_further_than_it_must() {
    for look in builtins() {
        let accepted = checks::accepted(look);
        let mode = modes_of(look)[0];
        let fill = ColorKey::Token(ColorToken::SurfaceControl);
        let value = |choices: &Choices| fill.value(&craft_theme::resolve(&build(look, choices), appearance(mode), None).tokens, choices, mode);
        let before = value(&Choices::default());
        let mut choices = Choices::default();
        let far = if before.0[0] > 128 { Rgba::BLACK } else { Rgba::WHITE };
        fill.set(&mut choices, mode, Some(far));
        ColorKey::Token(ColorToken::DataSeries1).set(&mut choices, mode, Some(TEAL));
        let eased = checks::eased(look, &choices, &accepted);
        assert_eq!(checks::issues(&build(look, &eased), &accepted), [], "{}", look.id);
        assert!(fill.is_own(&eased, mode) && value(&eased) != before, "{}: the fill keeps some of its change", look.id);
        assert!(ColorKey::Token(ColorToken::DataSeries1).is_own(&eased, mode), "{}: other choices stay", look.id);
    }
}

#[test]
fn only_text_the_person_made_hard_to_read_is_listed_and_the_fix_clears_it() {
    for look in builtins() {
        let accepted = checks::accepted(look);
        assert_eq!(checks::issues(look, &accepted), [], "{}", look.id);
        for mode in MODES.into_iter().filter(|mode| modes_of(look).contains(mode)) {
            let mut choices = Choices::default();
            let faint = craft_theme::resolve(look, appearance(mode), None).tokens.color(ColorToken::SurfacePanel);
            ColorKey::Token(ColorToken::TextNormal).set(&mut choices, mode, Some(Rgba::rgb(faint.0[0], faint.0[1], faint.0[2])));
            let theme = build(look, &choices);
            assert!(!checks::issues(&theme, &accepted).is_empty(), "{} {mode:?}", look.id);
            assert_eq!(checks::issues(&checks::fixed(&theme, &accepted), &accepted), [], "{} {mode:?}", look.id);
        }
    }
}
