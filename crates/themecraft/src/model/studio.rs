//! ThemeCraft without its window: the themes on this PC, the one that is open, saving it by itself, and the work that
//! goes through the suite folder (creating, opening a file, exporting, deleting).
//!
//! The window calls [`Studio::sync`] once a frame and shows what [`Studio::take_news`] says. Nothing here waits: a
//! request is answered by a later sync. Changing the open theme is in [`super::editing`].

use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Duration;

use craft_host::{Files, PickId, PickRequest, Picked};
use craft_settings::{Location, SettingsStore};
use craft_theme::edit::copy_of;
use craft_theme::{ThemeDef, ThemeId, format};
use craft_theme_editor::{
    ConflictChoice, DocumentCx, DocumentDialog, DocumentsOutput, Held, ListedTheme, Sessions, THEME_EXTENSIONS, ThemeCommands, ThemeDocuments,
    ThemeLibrary, ThemeList, ThemeOrigin, ThemeSession,
};
use craft_theme_store::{Op, OpOutput, SessionKey, ShownSets, StoreError, SuiteClient};
use craft_tracked::Tracked;
use craft_ui_contract::style::{AppIconSets, IconPacks};
use web_time::Instant;

use super::editing::{Joined, Live, View};
use super::settings::AppSettings;
use super::usage;

/// How long the open theme rests after a change before it is saved.
const SAVE_AFTER: Duration = Duration::from_secs(1);
/// The largest file opened as a theme: the format's own limit for a shared theme is below it.
const MAX_FILE: u64 = 64 * 1024 * 1024;

/// Something the window must act on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum News {
    /// Say this at the bottom of the window.
    Say(String),
    /// This theme is open: show the editor.
    Opened(ThemeId),
    /// The open theme is gone: show Home.
    Closed,
}

/// Whether the open theme is in its file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Saved {
    /// It is.
    Yes,
    /// It soon will be.
    Soon,
    /// The last save failed; the next change tries again.
    Failed,
}

/// Which file of the open theme was changed elsewhere while it was being edited here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clash {
    /// The theme's own file.
    Theme,
    /// The file of its icons or app pictures. Its edits share the theme's undo history, so it has no other version to
    /// take: it is written over, or left unsaved.
    Drawings,
}

/// A theme on its way into the library.
struct Arriving {
    request: u64,
    template: String,
    look: String,
    then: Then,
}

/// What happens when a new theme is in the library.
enum Then {
    /// It opens.
    Open,
    /// The window says that the theme of this name is there.
    Say(String),
}

/// What a file that was picked is for.
enum PickFor {
    Theme,
    /// A picture of `app` in `theme`, the one that was open when the file was asked for.
    Picture {
        theme: ThemeId,
        app: String,
    },
}

/// A theme being deleted: first its apps let go of it, then its file goes.
struct Deleting {
    id: ThemeId,
    name: String,
    request: Option<u64>,
}

/// The themes and the open one.
pub struct Studio {
    /// The suite folder.
    pub client: SuiteClient,
    /// ThemeCraft's own settings.
    pub settings: SettingsStore<AppSettings>,
    /// The icon packs the listed themes draw from.
    pub packs: Arc<IconPacks>,
    /// The app-icon sets of the listed themes.
    pub app_sets: Arc<AppIconSets>,
    pub(super) list: Tracked<ThemeList>,
    pub(super) sessions: Sessions,
    pub(super) view: Option<Arc<View>>,
    pub(super) live: Option<Live>,
    pub(super) joined: Vec<Joined>,
    /// The open theme as it was opened: its own look, when no built-in gives it.
    pub(super) own: Option<Arc<ThemeDef>>,
    files: Arc<dyn Files>,
    library: ThemeLibrary,
    documents: ThemeDocuments,
    wanted: Option<ThemeId>,
    open: Option<ThemeId>,
    changed: Option<Instant>,
    failed: bool,
    conflict: Option<Clash>,
    news: Vec<News>,
    arriving: Vec<Arriving>,
    waiting: Option<ThemeId>,
    picks: Vec<(PickId, PickFor)>,
    exporting: Option<ThemeId>,
    deleting: Vec<Deleting>,
    shown_sets: Option<ShownSets>,
}

impl Studio {
    /// The themes of `client`, with files from `files` and settings at `location`.
    pub fn new(client: SuiteClient, files: Arc<dyn Files>, location: Location) -> Self {
        let (settings, report) = SettingsStore::open(location);
        log::debug!("settings: {report:?}");
        Studio {
            client,
            settings,
            packs: Arc::default(),
            app_sets: Arc::default(),
            list: Tracked::new(ThemeList::default()),
            sessions: Sessions::default(),
            view: None,
            live: None,
            joined: Vec::new(),
            own: None,
            files,
            library: ThemeLibrary::new(),
            documents: ThemeDocuments::new(),
            wanted: None,
            open: None,
            changed: None,
            failed: false,
            conflict: None,
            news: Vec::new(),
            arriving: Vec::new(),
            waiting: None,
            picks: Vec::new(),
            exporting: None,
            deleting: Vec::new(),
            shown_sets: None,
        }
    }

    /// The person's own themes, the last edited first.
    pub fn themes(&self) -> Vec<&ListedTheme> {
        let mut themes: Vec<&ListedTheme> = self.list.iter().filter(|theme| matches!(theme.origin, ThemeOrigin::Library(_))).collect();
        themes.retain(|theme| !self.deleting.iter().any(|deleting| deleting.id == theme.id));
        themes.sort_by_key(|theme| (std::cmp::Reverse(self.settings.get().note(&theme.id).edited), theme.name.to_lowercase()));
        themes
    }

    /// Whether the library has been read, so that "no themes" is true and not early.
    pub fn is_listed(&self) -> bool {
        self.client.snapshot().listed
    }

    /// The definition of theme `id` as it is now: the open draft over the saved file.
    pub fn theme(&self, id: &ThemeId) -> Option<Arc<ThemeDef>> {
        let draft = self.sessions.get(id).filter(|session| session.is_dirty()).map(|session| Arc::clone(session.draft()));
        draft.or_else(|| self.list.get(id).map(|listed| Arc::clone(&listed.theme)))
    }

    /// The open theme's id; `None` on Home.
    pub fn open_id(&self) -> Option<&ThemeId> {
        self.open.as_ref()
    }

    /// Whether the open theme can be changed: its file has been read.
    pub fn is_ready(&self) -> bool {
        self.open.as_ref().and_then(|id| self.sessions.get(id)).is_some_and(|session| !session.is_read_only())
    }

    /// Whether the open theme is saved.
    pub fn saved(&self) -> Saved {
        let dirty = self.live.is_some() || self.open.as_ref().and_then(|id| self.sessions.get(id)).is_some_and(ThemeSession::is_dirty);
        match (dirty, self.failed) {
            (false, _) => Saved::Yes,
            (true, true) => Saved::Failed,
            (true, false) => Saved::Soon,
        }
    }

    /// What happened since the last call.
    pub fn take_news(&mut self) -> Vec<News> {
        std::mem::take(&mut self.news)
    }

    /// Shows `text` at the bottom of the window.
    pub fn say(&mut self, text: impl Into<String>) {
        self.news.push(News::Say(text.into()));
    }

    /// Notes that the open theme changed just now.
    pub(super) fn touched(&mut self) {
        self.changed = Some(Instant::now());
        self.failed = false;
        if let Some(id) = self.open.clone() {
            self.settings.update(|settings| settings.note_mut(&id).edited = chrono::Utc::now().timestamp());
        }
    }

    /// The document the engine works on: the open theme, else the standard theme, which is always there.
    fn shown_key(&self) -> SessionKey {
        SessionKey::Theme(self.open.clone().unwrap_or_else(ThemeId::suite_default))
    }

    fn document_step(&mut self, shown: &SessionKey, step: impl FnOnce(&mut ThemeDocuments, DocumentCx<'_>) -> DocumentsOutput) {
        let cx = DocumentCx::new(&mut self.client, &*self.files, &mut self.library, &self.list, &mut self.sessions, shown);
        let out = step(&mut self.documents, cx);
        self.take_output(out);
    }

    fn take_output(&mut self, out: DocumentsOutput) {
        for note in out.notes {
            self.say(note);
        }
        for (key, result) in out.saved {
            if let Err(error) = result {
                log::warn!("{key:?} was not saved: {error}");
                self.failed = true;
                self.say(format!("Not saved: {error}"));
            }
        }
        for (request, result) in out.imported {
            let Some(at) = self.arriving.iter().position(|arriving| arriving.request == request) else { continue };
            let arriving = self.arriving.remove(at);
            self.arrived(arriving, result);
        }
        for (path, result) in out.exported {
            match result {
                Ok(()) => self.say(format!("Saved to {}", path.display())),
                Err(error) => self.say(format!("The file was not saved: {error}")),
            }
        }
    }

    /// A new theme is in the library, or was refused.
    fn arrived(&mut self, arriving: Arriving, result: Result<ThemeId, StoreError>) {
        match result {
            Ok(id) => {
                self.settings.update(|settings| {
                    let note = settings.note_mut(&id);
                    if !arriving.template.is_empty() {
                        note.template = arriving.template;
                    }
                    if !arriving.look.is_empty() {
                        note.look = arriving.look;
                    }
                    note.edited = chrono::Utc::now().timestamp();
                });
                match arriving.then {
                    Then::Open => self.waiting = Some(id),
                    Then::Say(name) => self.say(format!("{name} is saved on this PC")),
                }
            }
            Err(error) => self.say(format!("The theme was not added: {error}")),
        }
    }

    /// Takes in what came since the last frame and sends what is due.
    pub fn sync(&mut self) {
        self.client.sync();
        let shown = self.shown_key();
        let synced = self.library.sync(&mut self.client, Held::new(&mut self.list, &mut self.sessions, &mut self.wanted, &shown));
        if let Some(note) = synced.note {
            self.say(note);
        }
        if synced.synced {
            let snapshot = Arc::clone(self.client.snapshot());
            self.packs = IconPacks::follow(&self.packs, snapshot.active_packs.iter().map(|record| &record.pack));
            self.app_sets = AppIconSets::follow(&self.app_sets, snapshot.active_app_icons.iter().map(|record| &record.set));
        }
        self.ask_for_sets();
        if let Some(session) = self.open.as_ref().and_then(|id| self.sessions.get_mut(id)) {
            session.take_library_sets(self.client.snapshot());
        }
        self.document_step(&shown, |documents, cx| documents.poll(cx));
        for dialog in self.documents.take_dialogs() {
            if let DocumentDialog::Conflict(dialog) = dialog {
                self.conflict = Some(if dialog.companion().is_some() { Clash::Drawings } else { Clash::Theme });
            }
        }
        self.sync_files();
        self.sync_imports();
        self.sync_deletes();
        if let Some(id) = self.waiting.take_if(|id| self.list.get(id).is_some()) {
            self.open(&id);
        }
        if let Some(id) = self.exporting.take_if(|id| self.sessions.get(&*id).is_some_and(|session| !session.is_read_only())) {
            self.document_step(&SessionKey::Theme(id), |documents, cx| documents.run(ThemeCommands::ExportTheme, cx));
        }
        if self.open.as_ref().is_some_and(|id| self.is_listed() && self.list.get(id).is_none()) {
            self.close();
            self.news.push(News::Closed);
        }
        if self.live.is_none() && !self.failed && self.changed.is_none_or(|at| at.elapsed() >= SAVE_AFTER) {
            self.save();
        }
        self.settings.tick(std::time::Instant::now());
    }

    /// Asks the suite for the packs and app pictures of every theme, so that each card draws its own.
    fn ask_for_sets(&mut self) {
        let drafts = self.sessions.iter().map(|session| &***session.draft());
        let themes: Vec<&ThemeDef> = self.list.iter().map(|listed| &*listed.theme).chain(drafts).collect();
        let packs: BTreeSet<_> = themes.iter().filter_map(|theme| theme.icon_pack.as_ref()).collect();
        let sets: BTreeSet<_> = themes.iter().filter_map(|theme| theme.app_icons.as_ref()).collect();
        let wanted = ShownSets::new(packs, sets);
        if self.shown_sets.as_ref() != Some(&wanted) {
            self.client.set_shown(wanted.clone());
            self.shown_sets = Some(wanted);
        }
    }

    /// Saves one changed theme now, unless a save is on its way or a question about one is open.
    fn save(&mut self) {
        if self.conflict.is_some() {
            return;
        }
        let due =
            self.sessions.iter().map(ThemeSession::key).find(|key| self.documents.is_enabled(ThemeCommands::Save, &self.sessions, key, &*self.files));
        if let Some(key) = due {
            self.document_step(&key, |documents, cx| documents.run(ThemeCommands::Save, cx));
        }
    }

    /// Whether a change is not in its file yet.
    pub fn is_unsaved(&self) -> bool {
        self.live.is_some() || self.sessions.iter().any(|session| !session.is_read_only() && session.is_dirty()) || self.client.is_saving()
    }

    /// Saves everything before the window closes, for at most `limit`.
    pub fn finish(&mut self, limit: Duration) {
        self.flush();
        // A save that failed before gets one more try: there is no later one.
        (self.changed, self.failed) = (None, false);
        let end = Instant::now() + limit;
        while self.is_unsaved() && self.conflict.is_none() && !self.failed && Instant::now() < end {
            self.sync();
            std::thread::sleep(Duration::from_millis(5));
        }
        if let Err(error) = self.settings.flush() {
            log::warn!("the settings were not saved: {error}");
        }
    }

    /// What was changed elsewhere, when the person must say which version stays.
    pub fn clash(&self) -> Option<Clash> {
        self.conflict
    }

    /// Answers that question: keeps this version, or takes the one in the file. Drawings have no other version to take,
    /// so they stay unsaved until the next change.
    pub fn resolve(&mut self, keep_mine: bool) {
        let choice = match (self.conflict.take(), keep_mine) {
            (_, true) => Some(ConflictChoice::Overwrite),
            (Some(Clash::Drawings), false) => None,
            (_, false) => Some(ConflictChoice::Reload),
        };
        self.failed |= choice.is_none();
        let shown = self.shown_key();
        self.document_step(&shown, |documents, cx| documents.resolved(choice, cx));
    }

    /// Opens theme `id` in the editor.
    pub fn open(&mut self, id: &ThemeId) {
        self.close();
        if self.library.open(&self.client, id, &self.list, &mut self.sessions) {
            self.open = Some(id.clone());
            self.news.push(News::Opened(id.clone()));
        } else {
            self.say("That theme is no longer on this PC");
        }
    }

    /// Goes back to Home. The theme is saved on the way.
    pub fn close(&mut self) {
        self.flush();
        self.changed = None;
        (self.view, self.own, self.open) = (None, None, None);
    }

    /// A name no theme has: `name`, or `name 2` and so on.
    fn free_name(&self, name: &str) -> String {
        let taken = |name: &str| {
            let id = ThemeId::slug(name);
            self.list.iter().any(|listed| listed.name.eq_ignore_ascii_case(name) || Some(&listed.id) == id.as_ref())
        };
        let mut free = name.to_owned();
        let mut n = 2;
        while taken(&free) {
            free = format!("{name} {n}");
            n += 1;
        }
        free
    }

    fn add(&mut self, theme: ThemeDef, template: &str, look: &str, then: Then) {
        let shown = self.shown_key();
        let cx = DocumentCx::new(&mut self.client, &*self.files, &mut self.library, &self.list, &mut self.sessions, &shown);
        let (out, request) = self.documents.create(theme, cx);
        self.arriving.extend(request.map(|request| Arriving { request, template: template.to_owned(), look: look.to_owned(), then }));
        self.take_output(out);
    }

    /// Makes a new theme from the built-in `look`, designed on `template`, and opens it.
    pub fn create(&mut self, look: &ThemeDef, template: &str) {
        let name = self.free_name("My theme");
        if let Some(theme) = copy_of(look, &name) {
            self.add(theme, template, look.id.as_str(), Then::Open);
        }
    }

    /// Makes a copy of theme `id`.
    pub fn copy(&mut self, id: &ThemeId) {
        let Some(theme) = self.theme(id) else { return };
        let (note, name) = (self.settings.get().note(id), self.free_name(&format!("{} copy", theme.name)));
        if let Some(copy) = copy_of(&theme, &name) {
            self.add(copy, &note.template, &note.look, Then::Say(name));
        }
    }

    /// Chooses the template the open theme is designed on.
    pub fn set_template(&mut self, template: &str) {
        if let Some(id) = self.open.clone() {
            self.settings.update(|settings| template.clone_into(&mut settings.note_mut(&id).template));
        }
    }

    /// Asks for a theme file to add.
    pub fn ask_for_file(&mut self) {
        let request = PickRequest::open("theme").title("Open a theme").filter("Themes", &THEME_EXTENSIONS);
        self.picks.push((self.files.pick(request), PickFor::Theme));
    }

    /// Asks for a picture for app `app` in the open theme.
    pub fn ask_for_picture(&mut self, app: &str) {
        let Some(theme) = self.open.clone() else { return };
        let request = PickRequest::open("app-picture").title("Choose a picture").filter("Pictures", &["png", "svg"]);
        self.picks.push((self.files.pick(request), PickFor::Picture { theme, app: app.to_owned() }));
    }

    fn sync_files(&mut self) {
        let mut answers = Vec::new();
        let files = &self.files;
        self.picks.retain_mut(|(id, purpose)| match files.take_answer(*id) {
            Some(picked) => {
                answers.push((picked, std::mem::replace(purpose, PickFor::Theme)));
                false
            }
            None => true,
        });
        for (picked, purpose) in answers {
            let path = match &picked {
                Picked::Failed(error) | Picked::Unavailable(error) => {
                    self.say(format!("The file could not be opened: {error}"));
                    continue;
                }
                picked => picked.first_path(),
            };
            let Some(path) = path else { continue };
            let read = match self.files.read_metadata(&path) {
                Ok((_, size)) if size > MAX_FILE => Err("it is too large".to_owned()),
                _ => self.files.read(&path).map_err(|error| error.to_string()),
            };
            match (read, purpose) {
                (Ok(bytes), PickFor::Theme) => self.add_file(&bytes),
                (Ok(bytes), PickFor::Picture { theme, app }) if self.open.as_ref() == Some(&theme) => self.set_app_picture(&app, Some(&bytes)),
                (Ok(_), PickFor::Picture { .. }) => self.say("The picture was not used: its theme is no longer open"),
                (Err(error), _) => self.say(format!("The file could not be opened: {error}")),
            }
        }
    }

    /// Adds the theme file `bytes` to the library and opens it.
    pub fn add_file(&mut self, bytes: &[u8]) {
        match format::builtin_copy(bytes) {
            Some(Some(mut theme)) => {
                let name = self.free_name(&theme.name);
                if let Some(id) = ThemeId::slug(&name) {
                    (theme.id, theme.name) = (id, name);
                }
                self.add(theme, "", "", Then::Open);
            }
            Some(None) => self.say("That theme's name cannot be used"),
            None => {
                let request = self.client.watch().request(Op::Import { bytes: Arc::from(bytes), as_copy: true, show_in_apps: true });
                self.arriving.push(Arriving { request, template: String::new(), look: String::new(), then: Then::Open });
            }
        }
    }

    /// The answers to the files sent straight to the store.
    fn sync_imports(&mut self) {
        let snapshot = Arc::clone(self.client.snapshot());
        let mut at = 0;
        while let Some(arriving) = self.arriving.get(at) {
            let result = match snapshot.result(arriving.request) {
                Some(Ok(OpOutput::Imported { id, .. })) => Ok(id.clone()),
                Some(Err(error)) => Err(error.clone()),
                _ => {
                    at += 1;
                    continue;
                }
            };
            let arriving = self.arriving.remove(at);
            self.arrived(arriving, result);
        }
    }

    /// Writes theme `id` to a file the person chooses, with its icons and app pictures in it.
    pub fn export(&mut self, id: &ThemeId) {
        if self.library.open(&self.client, id, &self.list, &mut self.sessions) {
            self.exporting = Some(id.clone());
        }
    }

    /// Makes `apps` the apps that use theme `id`.
    pub fn use_in(&mut self, id: &ThemeId, apps: &BTreeSet<&str>) {
        let Some(theme) = self.theme(id) else { return };
        usage::spread(&mut self.client, &theme, apps);
        let where_to = match apps.len() {
            0 => "is not used in any app".to_owned(),
            n if n == usage::APPS.len() => "is used in all apps".to_owned(),
            1 => "is saved for 1 app, which cannot show it yet".to_owned(),
            n => format!("is saved for {n} apps, which cannot show it yet"),
        };
        self.say(format!("{} {where_to}", theme.name));
    }

    /// Deletes theme `id`. The apps that use it go back to the standard theme first.
    pub fn delete(&mut self, id: &ThemeId) {
        let Some(theme) = self.theme(id) else { return };
        if self.open.as_ref() == Some(id) {
            self.close();
            self.news.push(News::Closed);
        }
        // shortcut: an icon pack or app pictures only this theme used stay in the library folder; remove them here
        // once the store can say that no other theme names them.
        self.client.dismiss();
        usage::free(&mut self.client, id);
        self.deleting.push(Deleting { id: id.clone(), name: theme.name.clone(), request: None });
    }

    fn sync_deletes(&mut self) {
        let mut said = Vec::new();
        let (client, settings, sessions) = (&self.client, &mut self.settings, &mut self.sessions);
        self.deleting.retain_mut(|deleting| match deleting.request {
            None if client.is_pending() => true,
            None => {
                if let Some((_, error)) = client.failure() {
                    said.push(format!("{} was not deleted: {error}", deleting.name));
                    return false;
                }
                deleting.request = Some(client.watch().request(Op::Delete(deleting.id.clone())));
                true
            }
            Some(request) => match client.snapshot().result(request) {
                None => true,
                Some(Ok(_)) => {
                    settings.update(|settings| drop(settings.themes.remove(deleting.id.as_str())));
                    sessions.remove(&deleting.id);
                    said.push(format!("{} is deleted", deleting.name));
                    false
                }
                Some(Err(error)) => {
                    said.push(format!("{} was not deleted: {error}", deleting.name));
                    false
                }
            },
        });
        for text in said {
            self.say(text);
        }
    }
}
