//! The docket look: the square, hairline widgets ThemeCraft's own window is made of, in plain egui, as the launcher
//! draws its own. Every widget reports its role, name and state to assistive technology and shows a focus outline.

mod chrome;
mod fields;
mod fonts;
mod icons;
mod overlay;
mod tokens;
mod widgets;

pub use chrome::{BAR_HEIGHT, title_bar_drag, window_buttons, window_edges};
pub(crate) use fields::hold_arrows;
pub use fields::{Slider, color_well, hex_field, parse_hex, search_field, text_field, title_field};
pub use fonts::{bold, install as install_fonts, medium, regular, semibold};
pub use icons::{FULL, THEMECRAFT, app_texture, appearance, paint as paint_icon, paint_app};
pub use overlay::{Dialog, Toast, announce, dialog, menu, menu_rows};
pub use tokens::{Palette, apply};
pub use widgets::{Btn, Weight, drop_button, focus_ring, frame, icon_button, label, link, outline, rich, row_rule, segments, space_x, text_at};
