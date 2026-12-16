//! The templates of the apps that work on pictures and time: PhotoCraft, LightCraft, FilmCraft and EffectCraft.

use craft_theme::ColorToken as T;
use egui::{Align2, Color32, Rect, Vec2, pos2, vec2};

use super::frame::{Bars, Section, Side, bars, canvas, fit, hex, options, side, tools};
use super::pen::{Flow, Pen, cut_bottom, cut_left, cut_top};
use crate::model::parts::Kind;

/// The colour of text on row `i` when row `on` is chosen.
fn row_ink(i: usize, on: usize) -> T {
    if i == on { T::TextOnSelected } else { T::TextNormal }
}

pub(super) fn photo(pen: &mut Pen<'_>) {
    let menus = &["File", "Edit", "Image", "Layer", "View"];
    let mut area = bars(pen, &Bars { id: "photocraft", menus, act: "Export", foot: "4000 × 2600 px" });
    let mut flow = options(pen, &mut area);
    pen.quiet_in(&mut flow, "Brush");
    pen.field(&mut flow, "42 px", 60.0);
    pen.quiet_in(&mut flow, "Opacity");
    let slider = flow.take(vec2(90.0, 14.0));
    pen.slider(slider, 70.0);
    pen.button(&mut flow, "Soft round");
    tools(pen, &mut area, &["move", "brush", "eraser", "crop", "eyedropper", "pen_tool", "text", "zoom_in"]);
    let column = side(pen, &mut area, Side::Right);
    let mut layers = Section::new(pen, column, "Layers");
    for (i, name) in ["Grade", "Sun glow", "Foreground", "Background"].into_iter().enumerate() {
        let row = cut_top(&mut layers.rest, 30.0);
        if i == 1 {
            pen.chosen(row);
        }
        let mut flow = Flow::new(row.shrink2(vec2(6.0, 0.0)), 8.0);
        let thumb = flow.take(vec2(28.0, 20.0));
        pen.picture(thumb, 0);
        let eye = flow.take_end(vec2(14.0, 14.0));
        pen.words(flow.rest, name, row_ink(i, 1), false);
        pen.small(&mut Flow::new(eye, 0.0), "eye", row_ink(i, 1));
    }
    layers.rest.min.y += 9.0;
    let rest = layers.end(pen, column);
    let mut adjust = Section::new(pen, rest, "Adjust");
    for (name, value) in [("Light", 62.0), ("Warmth", 38.0), ("Depth", 80.0)] {
        adjust.line(pen, name, value);
    }
    let mut flow = Flow::new(adjust.row(26.0), 8.0);
    pen.swatch(&mut flow, hex(0xE9_C9A0));
    pen.swatch(&mut flow, hex(0x25_293F));
    pen.button_end(&mut flow, "Reset", false);
    adjust.end(pen, rest);
    let middle = canvas(pen, area, 22.0);
    pen.picture(fit(middle, 400.0 / 260.0, 560.0), 0);
}

pub(super) fn light(pen: &mut Pen<'_>) {
    let menus = &["Library", "Develop", "Map"];
    let mut area = bars(pen, &Bars { id: "lightcraft", menus, act: "Export", foot: "248 photos, 1 chosen" });
    let mut flow = options(pen, &mut area);
    pen.search(&mut flow, "Search photos", 180.0);
    pen.button(&mut flow, "Newest first");
    let column = side(pen, &mut area, Side::Left);
    let mut albums = Section::new(pen, column, "Albums");
    albums.list(pen, &["All photos", "Coast", "Family", "Picked"], 1, Some("folder"));
    albums.end(pen, column);
    let column = side(pen, &mut area, Side::Right);
    let mut light = Section::new(pen, column, "Light");
    for (name, value) in [("Light", 58.0), ("Contrast", 44.0), ("Shadows", 70.0)] {
        light.line(pen, name, value);
    }
    let rest = light.end(pen, column);
    let mut colour = Section::new(pen, rest, "Colour");
    colour.line(pen, "Warmth", 52.0);
    colour.line(pen, "Tint", 48.0);
    let row = colour.row(26.0);
    pen.button_at(row, "Copy settings", false);
    colour.end(pen, rest);
    let middle = canvas(pen, area, 14.0);
    let old = pen.clip(middle);
    let columns = ((middle.width() + 10.0) / 140.0).floor().max(1.0);
    let width = (middle.width() + 10.0) / columns - 10.0;
    for i in 0..20_usize {
        let (row, column) = ((i as f32 / columns).floor(), i as f32 % columns);
        let cell = Rect::from_min_size(middle.min + vec2(column * (width + 10.0), row * 104.0), vec2(width, 94.0));
        if i == 1 {
            pen.chosen(cell);
        }
        pen.picture(cell.shrink(5.0), i);
    }
    pen.unclip(old);
}

/// One track of a timeline: its name and its clips, each from a percentage of the track and as many wide.
struct Track(&'static str, &'static [(f32, f32)], Kind);

/// Draws a timeline under the canvas, headed by playback controls, `time`, and the buttons `cut` and `act`.
fn timeline(pen: &mut Pen<'_>, area: &mut Rect, tracks: &[Track], time: &str, act: &str, cut: bool) {
    let mut low = cut_bottom(area, 38.0 + (pen.area.height() * 0.24).max(72.0));
    let head = cut_top(&mut low, 38.0);
    pen.fill(head, T::SurfacePanel);
    pen.rules(head, [true, true, false, false]);
    pen.part(Kind::Panel, head);
    let width = if cut { 4.0 } else { 3.0 } * 36.0 + pen.measure(time, false) + 11.0 + pen.button_size(act).x;
    let mut flow = Flow::new(Rect::from_center_size(head.center(), vec2(width, head.height())), 10.0);
    for name in ["step_back", "play", "step_forward"] {
        pen.tool(&mut flow, name, false);
    }
    pen.quiet_in(&mut flow, time);
    if cut {
        pen.tool(&mut flow, "scissors", false);
    }
    pen.button(&mut flow, act);
    pen.fill(low, T::SurfaceBackground);
    pen.part(Kind::Back, low);
    let whole = low;
    for Track(name, clips, kind) in tracks {
        let mut lane = cut_top(&mut low, 36.0);
        pen.rules(lane, [false, true, false, false]);
        let label = cut_left(&mut lane, 70.0);
        pen.fill(label, T::SurfacePanel);
        pen.rules(label, [false, true, false, true]);
        pen.part(Kind::Panel, label);
        pen.quiet(label.shrink2(vec2(10.0, 8.0)), name);
        for (from, wide) in *clips {
            let left = lane.left() + lane.width() * from / 100.0;
            let right = left + lane.width() * wide / 100.0;
            pen.clip_bar(Rect::from_min_max(pos2(left, lane.top() + 4.0), pos2(right, lane.bottom() - 4.0)), *kind);
        }
    }
    let x = whole.left() + whole.width() * 0.46;
    pen.marker(Rect::from_min_max(pos2(x, whole.top()), pos2(x + 3.0, whole.bottom())));
}

pub(super) fn film(pen: &mut Pen<'_>) {
    let menus = &["Edit", "Colour", "Sound"];
    let mut area = bars(pen, &Bars { id: "filmcraft", menus, act: "Render", foot: "24 frames a second" });
    let tracks = [
        Track("Video", &[(2.0, 30.0), (33.0, 24.0), (58.0, 36.0)], Kind::Picture),
        Track("Voice", &[(12.0, 40.0), (56.0, 20.0)], Kind::Voice),
        Track("Music", &[(2.0, 60.0), (64.0, 30.0)], Kind::Music),
    ];
    timeline(pen, &mut area, &tracks, "00:00:14:08", "Split", true);
    let column = side(pen, &mut area, Side::Left);
    let mut clips = Section::new(pen, column, "Clips");
    let width = (clips.rest.width() - 6.0) / 2.0;
    for i in 0..4_usize {
        let at = clips.rest.min + vec2((i % 2) as f32 * (width + 6.0), (i / 2) as f32 * 74.0);
        let cell = Rect::from_min_size(at, vec2(width, 68.0));
        if i == 1 {
            pen.chosen(cell);
        }
        let mut inner = cell.shrink(4.0);
        let picture = cut_top(&mut inner, 42.0);
        pen.picture(picture, i);
        pen.words(inner, &format!("Clip {}", i + 1), row_ink(i, 1), false);
    }
    clips.rest.min.y += 154.0;
    clips.end(pen, column);
    let column = side(pen, &mut area, Side::Right);
    let mut clip = Section::new(pen, column, "Clip");
    for (name, value) in [("Size", 50.0), ("Speed", 40.0), ("Volume", 75.0)] {
        clip.line(pen, name, value);
    }
    clip.end(pen, column);
    let middle = canvas(pen, area, 14.0);
    pen.picture(fit(middle, 16.0 / 9.0, 470.0), 1);
}

pub(super) fn effect(pen: &mut Pen<'_>) {
    let menus = &["File", "Edit", "Composition", "Effect"];
    let mut area = bars(pen, &Bars { id: "effectcraft", menus, act: "Render", foot: "00:02:10" });
    let tracks =
        [Track("Title", &[(6.0, 40.0)], Kind::Picture), Track("Sun", &[(20.0, 62.0)], Kind::Voice), Track("Hills", &[(0.0, 88.0)], Kind::Music)];
    timeline(pen, &mut area, &tracks, "00:00:02:10", "Add keyframe", false);
    tools(pen, &mut area, &["mouse_pointer_2", "hand", "rotate_cw", "pen_tool", "text", "spline"]);
    let column = side(pen, &mut area, Side::Right);
    let mut effects = Section::new(pen, column, "Effects");
    effects.list(pen, &["Glow", "Blur", "Grain"], 0, Some("sparkles"));
    effects.line(pen, "Amount", 66.0);
    effects.line(pen, "Radius", 34.0);
    effects.end(pen, column);
    let middle = canvas(pen, area, 14.0);
    let picture = fit(middle, 16.0 / 9.0, 470.0);
    pen.picture(picture, 3);
    for corner in [picture.left_top(), picture.right_top(), picture.left_bottom(), picture.right_bottom()] {
        pen.paper(Rect::from_center_size(corner, Vec2::splat(8.0)), Color32::WHITE);
    }
    pen.ink(picture.center(), Align2::CENTER_CENTER, "Golden hour", 24.0, true, Color32::WHITE);
}
