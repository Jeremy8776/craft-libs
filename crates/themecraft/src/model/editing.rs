//! Changing the open theme: every edit reads the person's choices, changes them and makes the theme again
//! ([`super::choices`]), as one undo step. A drag shows its value at once and becomes one step when it ends.

use std::sync::Arc;
use std::time::Duration;

use craft_behavior::edit_history::Step;
use craft_theme::app_icons::AppIconSetDef;
use craft_theme::edit::{Edit, Meta, diff};
use craft_theme::icon_pack::IconPackDef;
use craft_theme::{ThemeDef, ThemeId, builtins};
use craft_theme_editor::{SessionEdit, ThemeSession};
use web_time::Instant;

use super::choices::{Choices, build, identified_as, look_of};
use super::studio::Studio;
use super::{checks, icons};

/// How long after its last move a change that has not ended becomes an undo step: arrow keys and typing have no end.
const SETTLE: Duration = Duration::from_millis(600);

/// The open theme as the editor shows it.
#[derive(Clone, Debug)]
pub struct View {
    /// The theme, a running drag included.
    pub theme: Arc<ThemeDef>,
    /// The built-in look it is made on.
    pub look: Arc<ThemeDef>,
    /// What the person chose over the look.
    pub choices: Choices,
    /// The icons it replaces, when it has any.
    pub pack: Option<Arc<IconPackDef>>,
    /// The app pictures it has.
    pub app_icons: Option<Arc<AppIconSetDef>>,
    /// What is hard to read because of the person's changes.
    pub issues: Arc<Vec<checks::Issue>>,
    /// Counts up with each change of what is shown.
    pub revision: u64,
}

/// A change that has not become an undo step yet.
#[derive(Debug)]
pub(super) struct Live {
    theme: Arc<ThemeDef>,
    choices: Choices,
    label: &'static str,
    at: Instant,
}

/// Everything an undo step can change, to find the ends of a change that took several steps.
#[derive(Clone, Debug)]
struct Doc(Arc<ThemeDef>, Option<Arc<IconPackDef>>, Option<Arc<AppIconSetDef>>);

impl Doc {
    fn of(session: &ThemeSession) -> Doc {
        Doc(Arc::clone(session.draft()), (**session.pack()).clone(), (**session.app_icons()).clone())
    }

    /// Whether both look the same; a save in between moves versions and may give a new pack its id.
    fn same(&self, other: &Doc) -> bool {
        let plain = |theme: &ThemeDef| ThemeDef { icon_pack: None, app_icons: None, ..identified_as(theme.clone(), &self.0) };
        let pack = |pack: &Option<Arc<IconPackDef>>| pack.as_ref().map(|pack| (pack.base.clone(), pack.stroke_width, pack.icons.clone()));
        let apps = |set: &Option<Arc<AppIconSetDef>>| set.as_ref().map(|set| set.apps.clone());
        plain(&self.0) == plain(&other.0) && pack(&self.1) == pack(&other.1) && apps(&self.2) == apps(&other.2)
    }
}

/// A change that took several undo steps: undo and redo take them together.
#[derive(Debug)]
pub(super) struct Joined {
    theme: ThemeId,
    before: Doc,
    after: Doc,
    steps: usize,
}

/// The built-in look called `id`.
pub fn look(id: &str) -> Option<&'static ThemeDef> {
    builtins().iter().find(|look| look.id.as_str() == id)
}

impl Studio {
    /// The open theme; `None` on Home.
    pub fn view(&mut self) -> Option<Arc<View>> {
        let id = self.open_id()?.clone();
        let session = self.sessions.get(&id)?;
        let (draft, pack, app_icons) = (Arc::clone(session.draft()), (**session.pack()).clone(), (**session.app_icons()).clone());
        let shown = self.live.as_ref().map_or(&draft, |live| &live.theme);
        if let Some(view) = &self.view
            && Arc::ptr_eq(&view.theme, shown)
            && same(view.pack.as_ref(), pack.as_ref())
            && same(view.app_icons.as_ref(), app_icons.as_ref())
        {
            return Some(Arc::clone(view));
        }
        let held = self.settings.get().note(&id).look;
        let (found, choices) = match &self.live {
            Some(live) => (self.view.as_ref().map_or_else(|| Arc::clone(&draft), |view| Arc::clone(&view.look)), live.choices.clone()),
            None => {
                let start = session.saved().based_on.as_ref().map(|base| base.id.as_str().to_owned()).unwrap_or_default();
                let remembered = look(&held).or_else(|| look(&start));
                let own = self.own.get_or_insert_with(|| Arc::clone(&draft));
                let found = look_of(&draft, remembered, builtins(), own).map(|(look, choices)| (Arc::new(look.clone()), choices));
                // Undo, or another version of the file, can lead to a theme the opened one no longer makes.
                found.unwrap_or_else(|| {
                    self.own = Some(Arc::clone(&draft));
                    (Arc::clone(&draft), Choices::default())
                })
            }
        };
        // While a colour is dragged the list of issues waits, so that it does not flicker.
        let issues = match (&self.live, &self.view) {
            (Some(_), Some(view)) => Arc::clone(&view.issues),
            _ => Arc::new(checks::issues(shown, &checks::accepted(&found))),
        };
        let revision = self.view.as_ref().map_or(0, |view| view.revision) + 1;
        let view = Arc::new(View { theme: Arc::clone(shown), look: found, choices, pack, app_icons, issues, revision });
        self.view = Some(Arc::clone(&view));
        Some(view)
    }

    /// Changes the person's choices. While `live`, the change is shown and later calls with the same `label` replace
    /// it; otherwise it is one undo step.
    pub fn change(&mut self, label: &'static str, live: bool, change: impl FnOnce(&mut Choices)) {
        if self.live.as_ref().is_some_and(|held| held.label != label) {
            self.flush();
        }
        let Some(view) = self.view() else { return };
        if !self.is_ready() {
            return;
        }
        let mut choices = view.choices.clone();
        change(&mut choices);
        let theme = Arc::new(identified_as(build(&view.look, &choices), &view.theme));
        self.live = Some(Live { theme, choices, label, at: Instant::now() });
        if !live {
            self.flush();
        }
    }

    /// Makes a change still shown live its undo step.
    pub fn flush(&mut self) {
        if let Some(live) = self.live.take() {
            self.commit(&live.theme, live.label);
        }
    }

    /// Ends a live change: at once when `released` says the pointer let go, else when it has rested.
    pub fn settle(&mut self, released: bool) {
        if self.live.as_ref().is_some_and(|live| released || live.at.elapsed() >= SETTLE) {
            self.flush();
        }
    }

    /// Whether a change is shown that is not an undo step yet.
    pub fn is_live(&self) -> bool {
        self.live.is_some()
    }

    fn commit(&mut self, target: &ThemeDef, label: &str) {
        let Some(session) = self.open_id().cloned().and_then(|id| self.sessions.get_mut(&id)) else { return };
        let changes = diff(target, session.draft());
        if !changes.is_empty() {
            self.run(vec![SessionEdit::revert_changes(changes, label)]);
        }
    }

    /// Runs `edits` on the open theme; undo takes them together.
    fn run(&mut self, edits: Vec<SessionEdit>) {
        self.live = None;
        let Some(id) = self.open_id().cloned() else { return };
        let Some(session) = self.sessions.get_mut(&id).filter(|session| !session.is_read_only()) else { return };
        let before = Doc::of(session);
        let mut steps = 0;
        let mut refused = false;
        for edit in edits {
            match session.edit(edit) {
                Ok(()) => steps += 1,
                Err(error) => {
                    log::warn!("an edit of {id} was refused: {error:?}");
                    refused = true;
                    break;
                }
            }
        }
        let after = Doc::of(session);
        if refused {
            self.say("That change could not be made");
        }
        // A new edit ends the redo that led on from here.
        self.joined.retain(|joined| joined.theme != id || !joined.before.same(&before));
        if steps > 1 {
            self.joined.push(Joined { theme: id, before, after, steps });
        }
        self.touched();
    }

    /// Whether there is a change to undo or redo.
    pub fn can_step(&self, step: Step) -> bool {
        let session = self.open_id().and_then(|id| self.sessions.get(id));
        match step {
            Step::Undo => self.live.is_some() || session.is_some_and(ThemeSession::can_undo),
            _ => self.live.is_none() && session.is_some_and(ThemeSession::can_redo),
        }
    }

    /// Undoes or redoes one change.
    pub fn step(&mut self, step: Step) {
        self.flush();
        let Some(id) = self.open_id().cloned() else { return };
        let Some(session) = self.sessions.get_mut(&id) else { return };
        let now = Doc::of(session);
        let joined = self.joined.iter().find(|joined| {
            let from = if step == Step::Undo { &joined.after } else { &joined.before };
            joined.theme == id && from.same(&now)
        });
        for _ in 0..joined.map_or(1, |joined| joined.steps) {
            session.step(step);
        }
        self.touched();
    }

    /// Puts every choice on the built-in look `id`.
    pub fn set_look(&mut self, id: &str) {
        self.flush();
        let (Some(view), Some(look), Some(open)) = (self.view(), look(id), self.open_id().cloned()) else { return };
        let target = identified_as(build(look, &view.choices), &view.theme);
        self.commit(&target, "Look");
        self.settings.update(|settings| id.clone_into(&mut settings.note_mut(&open).look));
        self.view = None;
    }

    /// Names the open theme.
    pub fn rename(&mut self, name: &str) {
        let name = name.trim();
        let same = self.open_id().and_then(|id| self.sessions.get(id)).is_none_or(|session| session.draft().name == name);
        if !same && !name.is_empty() {
            self.flush();
            self.run(vec![SessionEdit::set(Edit::SetMeta(Meta::Name(name.to_owned())), "Name")]);
        }
    }

    /// Moves text colours, or when that cannot do it the colours the person chose, until the person's changes leave nothing hard to read, as one undo step.
    pub fn fix_issues(&mut self) {
        self.flush();
        let Some(view) = self.view() else { return };
        let accepted = checks::accepted(&view.look);
        let mut fixed = checks::fixed(&view.theme, &accepted);
        if !checks::issues(&fixed, &accepted).is_empty() {
            let eased = checks::eased(&view.look, &view.choices, &accepted);
            fixed = identified_as(build(&view.look, &eased), &view.theme);
        }
        self.commit(&fixed, "Fix text");
        let left = self.view().map_or(0, |view| view.issues.len());
        self.say(if left == 0 { "The text is easy to read again" } else { "Some text is still hard to read. Try another colour" });
    }

    /// Draws every icon from `set`.
    pub fn set_icon_set(&mut self, set: craft_ui_contract::primitives::IconSet) {
        self.flush();
        let Some(view) = self.view() else { return };
        self.run(icons::set_edits(&view.theme, view.pack.as_deref(), set, craft_ui_contract::primitives::icon_names()));
    }

    /// Draws icon `name` as `shown`; `name` itself puts it back.
    pub fn set_icon(&mut self, name: &str, shown: &str) {
        self.flush();
        let Some(view) = self.view() else { return };
        let shared = self.list.iter().any(|other| other.id != view.theme.id && other.theme.icon_pack == view.theme.icon_pack);
        self.run(icons::replace_edits(&view.theme, view.pack.as_deref(), shared, name, shown));
    }

    /// Gives app `app` the picture in `bytes`, or its own icon back with `None`.
    pub fn set_app_picture(&mut self, app: &str, bytes: Option<&[u8]>) {
        self.flush();
        let Some(view) = self.view() else { return };
        let shared = self.list.iter().any(|other| other.id != view.theme.id && other.theme.app_icons == view.theme.app_icons);
        match bytes.map(icons::picture).transpose() {
            Ok(drawing) => self.run(icons::picture_edits(view.app_icons.as_deref(), shared, app, drawing)),
            Err(reason) => self.say(reason),
        }
    }
}

fn same<T>(a: Option<&Arc<T>>, b: Option<&Arc<T>>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => Arc::ptr_eq(a, b),
        (None, None) => true,
        _ => false,
    }
}
