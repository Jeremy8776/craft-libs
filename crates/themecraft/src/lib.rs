//! ThemeCraft: the Craft suite's theme editor.
//!
//! Home lists the themes on this PC. A theme is designed on a template, a sample screen of one Craft app drawn from
//! the theme's own tokens ([`templates`]): a click on a part of it, or on its row in the Layers panel, opens a popup
//! with the controls that part has ([`model::parts`]). The theme engine, sessions, undo and the library are the
//! suite's (`craft-theme`, `craft-theme-editor`, `craft-theme-store`); this crate is the window over them. The window
//! draws its own widgets ([`docket`]), so a theme never changes ThemeCraft itself.

pub mod app;
pub mod docket;
pub mod model;
mod pages;
pub mod templates;
