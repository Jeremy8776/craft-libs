//! The window: which page shows, and what the studio has to say. It needs no native window, so a test can run it.

use std::sync::Arc;
use std::time::Duration;

use craft_theme::{AppDefaults, AppSizes, ComponentSet, Mode, ModeChoice, Size, ThemeDef, ThemeId, ThemePair, theme_for};
use egui::{Context, Ui};

use crate::docket::{Toast, apply, window_edges};
use crate::model::studio::{News, Saved, Studio};
use crate::pages::{Dialog, Editor, Home};
use crate::templates::Skins;

/// ThemeCraft.
pub struct App {
    /// The themes and the open one.
    pub studio: Studio,
    pub(crate) skins: Skins,
    pub(crate) toast: Toast,
    pub(crate) home: Home,
    pub(crate) editor: Editor,
    pub(crate) dialog: Option<Dialog>,
    /// The look a new theme starts from.
    pub(crate) new_look: Arc<ThemeDef>,
    /// Whether the template gallery shows for a theme that does not exist yet.
    pub(crate) creating: bool,
    /// The area of the window.
    pub(crate) window: egui::Rect,
    /// Whether a new theme is on its way into the library.
    pub(crate) making: bool,
}

impl App {
    /// The app over `studio`.
    pub fn new(studio: Studio) -> App {
        let defaults = AppDefaults {
            theme: ThemePair::same(ThemeId::suite_default()),
            mode: ModeChoice::Dark,
            size: Size::Compact,
            sizes: AppSizes::default(),
            set: ComponentSet::Creative,
        };
        // With nothing to look ids up in, this is the built-in standard theme, which always exists.
        let (standard, _) = theme_for(&defaults.theme, Mode::Dark, &defaults, &mut |_| None);
        App {
            studio,
            skins: Skins::default(),
            toast: Toast::default(),
            home: Home::default(),
            editor: Editor::default(),
            dialog: None,
            new_look: Arc::new(standard),
            creating: false,
            window: egui::Rect::ZERO,
            making: false,
        }
    }

    /// Takes in what happened since the last frame. It runs without drawing, also while the window is hidden.
    pub fn logic(&mut self, ctx: &Context) {
        self.studio.sync();
        for news in self.studio.take_news() {
            match news {
                News::Say(text) => {
                    self.making = false;
                    self.toast.say(text);
                }
                News::Opened(_) => {
                    (self.creating, self.making) = (false, false);
                    self.editor.start_again();
                }
                News::Closed => self.editor.start_again(),
            }
        }
        // A rest after the last change is what saves the theme and ends a typed change, so a frame must come for it.
        if self.studio.is_live() || self.studio.saved() != Saved::Yes || self.studio.is_unsaved() {
            ctx.request_repaint_after(Duration::from_millis(200));
        }
    }

    /// Draws the window.
    pub fn show(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        apply(&ctx, !self.studio.settings.get().light);
        self.skins.next_frame();
        let canvas = crate::docket::Palette::get(&ctx).canvas;
        ui.painter().rect_filled(ui.max_rect(), 0.0, canvas);
        if self.creating || self.studio.open_id().is_some() {
            self.editor_page(ui);
        } else {
            self.home_page(ui);
        }
        self.dialogs(&ctx);
        self.toast.show(&ctx);
        window_edges(&ctx);
    }

    /// Saves everything before the window closes, for at most `limit`.
    pub fn finish(&mut self, limit: Duration) {
        self.take_name();
        self.studio.finish(limit);
    }
}
