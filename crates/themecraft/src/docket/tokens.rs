//! The colours ThemeCraft itself is drawn in, dark and light: the ArtCraft Launcher redesign's square, hairline look.
//! These are the app's own colours. The theme being edited never reaches them; it is drawn by [`crate::templates`].

use egui::{Color32, Context, CornerRadius, FontId, Id, Margin, Shadow, Stroke, TextStyle, Visuals, vec2};

use super::fonts;

/// The app's own colours, by what they are for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    /// Whether this is the dark look.
    pub dark: bool,
    /// Behind everything.
    pub canvas: Color32,
    /// The top bars.
    pub top: Color32,
    /// Cards, panels and dialogs.
    pub surface: Color32,
    /// Text boxes and the inside of button groups.
    pub well: Color32,
    /// Buttons.
    pub control: Color32,
    /// Menus and popups.
    pub pop: Color32,
    /// The outline of cards and panels.
    pub line: Color32,
    /// The outline of navigation and search.
    pub line_nav: Color32,
    /// The outline of controls.
    pub line_control: Color32,
    /// The outline of menus, popups and dialogs.
    pub line_pop: Color32,
    /// A line between rows.
    pub divider: Color32,
    /// Main text.
    pub ink: Color32,
    /// Second text.
    pub muted: Color32,
    /// Hints and placeholders.
    pub subtle: Color32,
    /// The main action and the mark of a chosen item.
    pub accent: Color32,
    /// Links and the focus outline.
    pub link: Color32,
    /// A control under the pointer.
    pub hover: Color32,
    /// A chosen item.
    pub chosen: Color32,
    /// Errors and deleting.
    pub bad: Color32,
    /// Warnings.
    pub warn: Color32,
    /// Over the page while a dialog is open.
    pub scrim: Color32,
}

const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

impl Palette {
    /// The dark look.
    pub const DARK: Palette = Palette {
        dark: true,
        canvas: rgb(0x0D_0E11),
        top: rgb(0x11_1216),
        surface: rgb(0x14_161B),
        well: rgb(0x16_1920),
        control: rgb(0x1B_1F27),
        pop: rgb(0x15_1820),
        line: rgb(0x2B_3039),
        line_nav: rgb(0x30_3641),
        line_control: rgb(0x40_4957),
        line_pop: rgb(0x36_3E4D),
        divider: rgb(0x22_2630),
        ink: rgb(0xF2_F3F5),
        muted: rgb(0xA0_A3AC),
        subtle: rgb(0x8A_90A0),
        accent: rgb(0x54_68FF),
        link: rgb(0x8E_A2FF),
        hover: rgb(0x22_2733),
        chosen: rgb(0x25_2B37),
        bad: rgb(0xF5_8F99),
        warn: rgb(0xFF_BE4F),
        scrim: Color32::from_rgba_premultiplied(5, 6, 8, 184),
    };
    /// The light look.
    pub const LIGHT: Palette = Palette {
        dark: false,
        canvas: rgb(0xF5_F6F8),
        top: rgb(0xFF_FFFF),
        surface: rgb(0xFF_FFFF),
        well: rgb(0xF7_F8FA),
        control: rgb(0xF7_F8FA),
        pop: rgb(0xFF_FFFF),
        line: rgb(0xD3_D8E2),
        line_nav: rgb(0xD4_D9E2),
        line_control: rgb(0xC9_D0DD),
        line_pop: rgb(0xC2_CAD8),
        divider: rgb(0xE7_EBF1),
        ink: rgb(0x1A_1D24),
        muted: rgb(0x5B_5F69),
        subtle: rgb(0x66_6C79),
        accent: rgb(0x3B_55E6),
        link: rgb(0x2A_44B8),
        hover: rgb(0xEE_F1F6),
        chosen: rgb(0xE9_EDF5),
        bad: rgb(0xB4_2335),
        warn: rgb(0x8A_5800),
        scrim: Color32::from_rgba_premultiplied(8, 9, 13, 107),
    };

    /// The look the window draws in, as [`apply`] set it.
    pub fn get(ctx: &Context) -> Palette {
        ctx.data(|data| data.get_temp(Id::unique("themecraft-palette"))).unwrap_or(Palette::DARK)
    }

    /// The outline of `color`, one point wide.
    pub fn hairline(color: Color32) -> Stroke {
        Stroke::new(1.0, color)
    }
}

/// Draws the window in the dark or the light look from the next widget on.
pub fn apply(ctx: &Context, dark: bool) {
    let palette = if dark { Palette::DARK } else { Palette::LIGHT };
    if ctx.data(|data| data.get_temp::<Palette>(Id::unique("themecraft-palette"))) == Some(palette) {
        return;
    }
    ctx.data_mut(|data| data.insert_temp(Id::unique("themecraft-palette"), palette));
    ctx.set_theme(if dark { egui::Theme::Dark } else { egui::Theme::Light });
    ctx.all_styles_mut(|style| {
        style.visuals = visuals(&palette);
        style.spacing.item_spacing = vec2(0.0, 0.0);
        style.spacing.button_padding = vec2(0.0, 0.0);
        style.spacing.interact_size = vec2(0.0, 0.0);
        style.spacing.menu_margin = Margin::ZERO;
        style.spacing.scroll = egui::style::ScrollStyle { bar_width: 8.0, ..egui::style::ScrollStyle::thin() };
        style.interaction.selectable_labels = false;
        style.interaction.tooltip_delay = 0.5;
        for text in [TextStyle::Body, TextStyle::Button, TextStyle::Small] {
            style.text_styles.insert(text, FontId::new(13.0, fonts::regular()));
        }
        style.text_styles.insert(TextStyle::Heading, FontId::new(17.0, fonts::bold()));
    });
}

fn visuals(p: &Palette) -> Visuals {
    let mut v = if p.dark { Visuals::dark() } else { Visuals::light() };
    v.override_text_color = Some(p.ink);
    v.panel_fill = p.canvas;
    v.window_fill = p.pop;
    v.window_stroke = Palette::hairline(p.line_pop);
    v.window_corner_radius = CornerRadius::ZERO;
    v.menu_corner_radius = CornerRadius::ZERO;
    v.window_shadow = Shadow::NONE;
    v.popup_shadow = Shadow::NONE;
    v.extreme_bg_color = p.well;
    v.selection.bg_fill = p.accent.gamma_multiply(0.45);
    v.selection.stroke = Stroke::new(1.0, p.ink);
    v.text_cursor.stroke = Stroke::new(1.5, p.ink);
    let widgets = &mut v.widgets;
    for state in [&mut widgets.noninteractive, &mut widgets.inactive, &mut widgets.hovered, &mut widgets.active, &mut widgets.open] {
        state.corner_radius = CornerRadius::ZERO;
        state.expansion = 0.0;
        state.bg_stroke = Palette::hairline(p.line_control);
        state.bg_fill = p.line_control;
        state.weak_bg_fill = p.control;
        state.fg_stroke = Stroke::new(1.0, p.ink);
    }
    v
}
