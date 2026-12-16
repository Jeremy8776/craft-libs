//! A theme resolved for one mode, ready to paint a template with; and the ones in use, kept between frames.

use std::sync::Arc;

use craft_behavior::IconId;
use craft_i18n::Direction;
use craft_theme::{AppIconSetId, AppSizes, ColorToken, Mode, ThemeDef};
use craft_ui_contract::primitives::{IconSpec, paint_icon};
use craft_ui_contract::style::{AppIconArt, AppIconSets, DataColor, IconPacks, UiTokens, rgba_color};
use egui::{Color32, Context, Id, Painter, Rect, TextureHandle, TextureOptions};

use crate::docket::{app_texture, appearance};

/// The side app pictures of a theme are drawn at, in pixels.
const PICTURE_SIDE: u32 = 128;
/// How many frames a skin nothing draws is kept.
const KEPT: u64 = 120;

/// One theme in one mode.
pub struct Skin {
    /// The theme's tokens, with its icons.
    pub tokens: UiTokens,
    sets: Arc<AppIconSets>,
    app_icons: Option<AppIconSetId>,
}

impl Skin {
    /// `theme` in `mode`, with its icons from `packs` and its app pictures from `sets`.
    pub fn new(theme: &ThemeDef, mode: Mode, packs: &IconPacks, sets: &Arc<AppIconSets>) -> Skin {
        let tokens = UiTokens::of_theme(theme, appearance(mode), None, &AppSizes::default(), packs, sets);
        Skin { tokens, sets: Arc::clone(sets), app_icons: theme.app_icons.clone() }
    }

    /// The colour of `token`.
    pub fn color(&self, token: ColorToken) -> Color32 {
        rgba_color(self.tokens.color(token))
    }

    /// Draws the catalog icon `name` as the theme has it, in the square inside `rect`, in `color`.
    pub fn icon(&self, painter: &Painter, name: &'static str, rect: Rect, color: Color32) {
        paint_icon(painter, &self.tokens, Direction::Ltr, rect, &IconSpec::svg(IconId::new(name)).data_color(DataColor::new(color)));
    }

    /// The theme's own picture for app `app`, if it has one.
    fn art(&self, app: &str) -> Option<&Arc<AppIconArt>> {
        self.sets.get(self.app_icons.as_ref()?)?.get(app)
    }

    /// The texture of app `app`'s picture: the theme's, else the one the app ships.
    pub fn picture(&self, ctx: &Context, app: &str) -> Option<TextureHandle> {
        let Some(art) = self.art(app) else { return app_texture(ctx, app) };
        let key = Id::unique(("themecraft-theme-picture", art.key()));
        if let Some(texture) = ctx.data(|data| data.get_temp::<TextureHandle>(key)) {
            return Some(texture);
        }
        let image = art.rasterise(art.drawing_at(PICTURE_SIDE as f32), PICTURE_SIDE)?;
        let options = TextureOptions { mipmap_mode: Some(egui::TextureFilter::Linear), ..TextureOptions::LINEAR };
        let texture = ctx.load_texture(format!("theme-picture-{app}"), image, options);
        ctx.data_mut(|data| data.insert_temp(key, texture.clone()));
        Some(texture)
    }
}

/// A skin and what it was made of. It holds the theme, so that another one cannot take its address.
struct Made {
    theme: Arc<ThemeDef>,
    mode: Mode,
    packs: Arc<IconPacks>,
    sets: Arc<AppIconSets>,
    skin: Arc<Skin>,
    used: u64,
}

/// The skins drawn lately.
#[derive(Default)]
pub struct Skins {
    made: Vec<Made>,
    frame: u64,
}

impl Skins {
    /// Starts a frame, and forgets the skins no frame has drawn for a while.
    pub fn next_frame(&mut self) {
        self.frame += 1;
        let frame = self.frame;
        self.made.retain(|made| made.used + KEPT > frame);
    }

    /// The skin of `theme` in `mode`.
    pub fn of(&mut self, theme: &Arc<ThemeDef>, mode: Mode, packs: &Arc<IconPacks>, sets: &Arc<AppIconSets>) -> Arc<Skin> {
        let same = |made: &&mut Made| {
            made.mode == mode && Arc::ptr_eq(&made.theme, theme) && Arc::ptr_eq(&made.packs, packs) && Arc::ptr_eq(&made.sets, sets)
        };
        if let Some(made) = self.made.iter_mut().find(same) {
            made.used = self.frame;
            return Arc::clone(&made.skin);
        }
        let skin = Arc::new(Skin::new(theme, mode, packs, sets));
        let (theme, packs, sets) = (Arc::clone(theme), Arc::clone(packs), Arc::clone(sets));
        self.made.push(Made { theme, mode, packs, sets, skin: Arc::clone(&skin), used: self.frame });
        skin
    }
}
