//! What the window works on, without a window: the person's choices over a built-in look ([`choices`]), the colours and
//! parts they can change ([`keys`], [`parts`]), hard-to-read text ([`checks`]), the themes on this PC ([`studio`]) and
//! ThemeCraft's own settings ([`settings`]).

pub mod checks;
pub mod choices;
pub mod editing;
pub mod icons;
pub mod keys;
pub mod parts;
pub mod settings;
pub mod studio;
mod usage;

pub use usage::{APPS, app_name, free, spread, theme_of, users_of};
