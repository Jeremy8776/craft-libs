//! Icons and app pictures. A theme names one of the suite's icon sets or a pack in the library; a pack holds the
//! icons that were replaced, over one of those sets. The first icon a person replaces makes the theme a pack.

use std::sync::Arc;

use craft_theme::app_icons::{AppIcon, AppIconSetDef, AppIconsEdit, Drawing, Png};
use craft_theme::edit::{Edit, Meta};
use craft_theme::icon_pack::{IconPackDef, PackEdit};
use craft_theme::{AppId, IconPackId, ThemeDef};
use craft_theme_editor::SessionEdit;
use craft_ui_contract::primitives::{AppIconSlot, IconSet, check_app_icon_drawing};

/// The set that draws every icon `theme` does not replace.
pub fn set_of(theme: &ThemeDef, pack: Option<&IconPackDef>) -> IconSet {
    let base = match pack {
        Some(pack) => pack.base.as_ref(),
        None => theme.icon_pack.as_ref(),
    };
    base.and_then(IconSet::of_pack).unwrap_or_default()
}

/// The id a theme file names `set` by; `None` for a set the format has no name for.
pub fn id_of(set: IconSet) -> Option<IconPackId> {
    IconPackId::parse(&format!("craft.{}", set.id())).ok()
}

/// The icon drawn where an app asks for `name`: `name` itself unless it was replaced.
pub fn drawn_as<'a>(pack: Option<&IconPackDef>, set: IconSet, name: &'a str, names: &[&'a str]) -> &'a str {
    let Some(svg) = pack.and_then(|pack| pack.icons.get(name)) else { return name };
    names.iter().find(|other| set.drawing(other).is_some_and(|drawing| drawing.svg == &**svg)).copied().unwrap_or(name)
}

/// The edits that draw every icon from `set`. Replaced icons keep what they show, drawn by the new set.
pub fn set_edits(theme: &ThemeDef, pack: Option<&IconPackDef>, set: IconSet, names: &[&str]) -> Vec<SessionEdit> {
    const LABEL: &str = "Icon set";
    let Some(pack) = pack else { return vec![SessionEdit::set(Edit::SetMeta(Meta::IconPack(id_of(set))), LABEL)] };
    let old = set_of(theme, Some(pack));
    let mut edits = vec![SessionEdit::pack(PackEdit::Base(id_of(set)), LABEL)];
    for name in pack.icons.keys() {
        let shown = drawn_as(Some(pack), old, name, names);
        if shown != name
            && let Some(drawing) = set.drawing(shown)
        {
            edits.push(SessionEdit::pack(PackEdit::SetIcon { name: name.clone(), svg: Arc::from(drawing.svg) }, LABEL));
        }
    }
    edits
}

/// The edits that give the theme a pack of its own when it has none, or when `shared` says another theme draws from
/// the one it has, so that an icon replaced here never changes another theme.
fn own_pack(theme: &ThemeDef, pack: Option<&IconPackDef>, shared: bool, label: &str) -> Vec<SessionEdit> {
    match pack {
        Some(_) if !shared => Vec::new(),
        None => vec![SessionEdit::new_pack(label)],
        Some(held) => {
            let base = SessionEdit::set(Edit::SetMeta(Meta::IconPack(id_of(set_of(theme, Some(held))))), label);
            let width = SessionEdit::pack(PackEdit::StrokeWidth(held.stroke_width), label);
            let icons = held.icons.iter().map(|(name, svg)| SessionEdit::pack(PackEdit::SetIcon { name: name.clone(), svg: Arc::clone(svg) }, label));
            [base, SessionEdit::new_pack(label), width].into_iter().chain(icons).collect()
        }
    }
}

/// The edits that draw icon `name` as `shown`; `name` itself puts it back.
pub fn replace_edits(theme: &ThemeDef, pack: Option<&IconPackDef>, shared: bool, name: &str, shown: &str) -> Vec<SessionEdit> {
    const LABEL: &str = "Icon";
    let replaced = pack.is_some_and(|pack| pack.icons.contains_key(name));
    if shown == name && !replaced {
        return Vec::new();
    }
    let mut edits = own_pack(theme, pack, shared, LABEL);
    if shown == name {
        edits.push(SessionEdit::pack(PackEdit::RemoveIcon { name: name.to_owned() }, LABEL));
    } else if let Some(drawing) = set_of(theme, pack).drawing(shown) {
        if pack.and_then(|pack| pack.stroke_width).is_none() && drawing.stroke_width.is_some() {
            // Line icons keep the theme's line weight when the pack knows the width they were drawn with.
            edits.push(SessionEdit::pack(PackEdit::StrokeWidth(drawing.stroke_width), LABEL));
        }
        edits.push(SessionEdit::pack(PackEdit::SetIcon { name: name.to_owned(), svg: Arc::from(drawing.svg) }, LABEL));
    }
    edits
}

/// The picture in `bytes`, a PNG or an SVG file, checked as the apps will check it; or what is wrong, in words.
pub fn picture(bytes: &[u8]) -> Result<Drawing, String> {
    let drawing = match Png::read(Arc::from(bytes)) {
        Some(png) if png.width() != png.height() => return Err("The picture must be square.".to_owned()),
        Some(png) if png.width() < craft_theme::app_icons::MIN_PNG_MASTER_SIDE => {
            return Err(format!("The picture must be at least {0} by {0} pixels.", craft_theme::app_icons::MIN_PNG_MASTER_SIDE));
        }
        Some(png) => Drawing::Png(png),
        None => Drawing::Svg(Arc::from(std::str::from_utf8(bytes).map_err(|_| "Choose a PNG or SVG picture.".to_owned())?)),
    };
    check_app_icon_drawing(AppIconSlot::Master, bytes).map_err(|reason| format!("That picture cannot be used: {reason}"))?;
    Ok(drawing)
}

/// The edits that give app `app` the picture `drawing`, or its own icon back with `None`. `held` is the set the theme
/// has, and `shared` says that another theme draws from it: this theme then gets a copy, so that a picture chosen here
/// never changes another theme.
pub fn picture_edits(held: Option<&AppIconSetDef>, shared: bool, app: &str, drawing: Option<Drawing>) -> Vec<SessionEdit> {
    const LABEL: &str = "App icon";
    let Ok(app) = AppId::parse(app) else { return Vec::new() };
    let mut edits = match held {
        Some(_) if !shared => Vec::new(),
        None if drawing.is_none() => return Vec::new(),
        None => vec![SessionEdit::new_app_icons(LABEL)],
        Some(held) => {
            let start = [SessionEdit::set(Edit::SetMeta(Meta::AppIcons(None)), LABEL), SessionEdit::new_app_icons(LABEL)];
            let set = |(app, icon): (&AppId, &AppIcon)| SessionEdit::app_icons(AppIconsEdit::SetApp { app: app.clone(), icon: icon.clone() }, LABEL);
            start.into_iter().chain(held.apps.iter().map(set)).collect()
        }
    };
    let edit = match drawing {
        Some(drawing) => AppIconsEdit::SetMaster { app, drawing },
        None => AppIconsEdit::RemoveApp { app },
    };
    edits.push(SessionEdit::app_icons(edit, LABEL));
    edits
}
