//! The templates of the apps that draw shapes, FigCraft and CADCraft, and of the launcher.

use craft_theme::ColorToken as T;
use egui::{Color32, Rect, pos2, vec2};

use super::frame::{Bars, Section, Side, bars, canvas, fit, hex, side, text_lines, tools};
use super::pen::{Flow, Pen, cut_top};
use crate::model::app_name;
use crate::model::parts::Kind;

pub(super) fn fig(pen: &mut Pen<'_>) {
    let menus = &["File", "Edit", "Arrange", "Prototype"];
    let mut area = bars(pen, &Bars { id: "figcraft", menus, act: "Share", foot: "2 frames" });
    tools(pen, &mut area, &["mouse_pointer_2", "frame_placeholder", "square", "circle", "pen_tool", "text", "hand"]);
    let column = side(pen, &mut area, Side::Left);
    let mut layers = Section::new(pen, column, "Layers");
    layers.list(pen, &["Sign in", "Welcome", "Button", "Photo"], 1, Some("frame_placeholder"));
    layers.end(pen, column);
    let column = side(pen, &mut area, Side::Right);
    let mut place = Section::new(pen, column, "Position");
    for pair in [["X 120", "Y 64"], ["W 390", "H 844"]] {
        let row = place.row(26.0);
        let wide = (row.width() - 8.0) / 2.0;
        let mut flow = Flow::new(row, 8.0);
        for text in pair {
            pen.field(&mut flow, text, wide);
        }
    }
    let rest = place.end(pen, column);
    let mut fill = Section::new(pen, rest, "Fill");
    let mut flow = Flow::new(fill.row(26.0), 8.0);
    pen.swatch(&mut flow, hex(0x25_293F));
    pen.field(&mut flow, "#25293F", 92.0);
    let rest = fill.end(pen, rest);
    let mut corners = Section::new(pen, rest, "Corners");
    let row = corners.row(16.0);
    pen.slider(row, 30.0);
    corners.end(pen, rest);
    let middle = canvas(pen, area, 22.0);
    let both = fit(middle, 1.22, 420.0);
    let wide = (both.width() - 26.0) / 2.0;
    for (left, art) in [(0.0, 0_usize), (wide + 26.0, 2)] {
        let mut page = Rect::from_min_size(both.min + vec2(left, 0.0), vec2(wide, both.height()));
        pen.paper(page, Color32::WHITE);
        let old = pen.clip(page);
        let high = page.height() * 0.46;
        let picture = cut_top(&mut page, high);
        pen.picture(picture, art);
        let mut text = page.shrink(wide * 0.09);
        text_lines(pen, &mut text, 3);
        cut_top(&mut text, 14.0);
        let button = cut_top(&mut text, 24.0);
        pen.paper(button, hex(0x25_293F));
        pen.unclip(old);
    }
}

/// The walls of the made-up plan, each a line through points on 400 by 260.
const WALLS: [&[(f32, f32)]; 5] = [
    &[(30.0, 40.0), (250.0, 40.0), (250.0, 100.0), (360.0, 100.0), (360.0, 230.0), (30.0, 230.0), (30.0, 40.0)],
    &[(150.0, 40.0), (150.0, 120.0)],
    &[(150.0, 160.0), (150.0, 230.0)],
    &[(250.0, 100.0), (250.0, 150.0)],
    &[(250.0, 190.0), (250.0, 230.0)],
];

pub(super) fn cad(pen: &mut Pen<'_>) {
    let menus = &["Draw", "Modify", "Measure", "View"];
    let mut area = bars(pen, &Bars { id: "cadcraft", menus, act: "Plot", foot: "X 1240  Y 860" });
    tools(pen, &mut area, &["mouse_pointer_2", "slash", "circle", "square", "ruler", "move", "target"]);
    let column = side(pen, &mut area, Side::Right);
    let mut layers = Section::new(pen, column, "Layers");
    layers.list(pen, &["Walls", "Doors", "Sizes"], 0, Some("layers"));
    let rest = layers.end(pen, column);
    let mut line = Section::new(pen, rest, "Line");
    let mut flow = Flow::new(line.row(26.0), 8.0);
    let label = flow.take(vec2(52.0, 16.0));
    pen.quiet(label, "Width");
    pen.field(&mut flow, "0.35", 70.0);
    let row = line.row(26.0);
    pen.button_at(row, "Match style", false);
    line.end(pen, rest);
    let middle = canvas(pen, area, 22.0);
    let plan = fit(middle, 400.0 / 260.0, 620.0);
    let at = |(x, y): (f32, f32)| plan.min + vec2(x, y) * plan.width() / 400.0;
    for wall in WALLS {
        pen.path(&wall.iter().map(|point| at(*point)).collect::<Vec<_>>(), T::TextNormal, 2.0);
    }
    for ((x, y), from) in [((150.0, 160.0), -90.0_f32), ((250.0, 190.0), 180.0)] {
        let swing = (0..=12).map(|i| {
            let angle = (from + 7.5 * i as f32).to_radians();
            at((x + 40.0 * angle.cos(), y + 40.0 * angle.sin()))
        });
        pen.path(&swing.collect::<Vec<_>>(), T::TextMuted, 1.0);
    }
    for size in [[(30.0, 22.0), (250.0, 22.0)], [(30.0, 16.0), (30.0, 28.0)], [(250.0, 16.0), (250.0, 28.0)]] {
        pen.path(&size.map(at), T::AccentSolid, 2.0);
    }
}

/// The launcher's cards: each app and what it is for.
const TILES: [(&str, &str); 9] = [
    ("photocraft", "Image editing"),
    ("lightcraft", "Photo library"),
    ("figcraft", "Interface design"),
    ("wordcraft", "Writing"),
    ("gridcraft", "Spreadsheets"),
    ("effectcraft", "Motion graphics"),
    ("filmcraft", "Video editing"),
    ("deckcraft", "Presentations"),
    ("cadcraft", "Technical drawing"),
];

pub(super) fn launcher(pen: &mut Pen<'_>) {
    let mut area = pen.area;
    let head = cut_top(&mut area, 44.0);
    pen.fill(head, T::SurfaceChrome);
    pen.rules(head, [false, true, false, false]);
    pen.part(Kind::Header, head);
    let mut flow = Flow::new(head.shrink2(vec2(12.0, 0.0)), 14.0);
    let name = flow.take(vec2(pen.measure("ArtCraft Launcher", true) + 1.0, 16.0));
    pen.words(name, "ArtCraft Launcher", T::TextNormal, true);
    let tab = flow.take(vec2(pen.measure("Apps", false) + 24.0, 26.0));
    pen.chosen(tab);
    pen.words_in(tab, "Apps", T::TextOnSelected);
    pen.quiet_in(&mut flow, "Fonts");
    pen.quiet_in(&mut flow, "Extensions");
    let search = flow.take_end(vec2(170.0, 26.0));
    pen.search(&mut Flow::new(search, 0.0), "Search", 170.0);
    pen.fill(area, T::SurfaceBackground);
    pen.part(Kind::Back, area);
    let mut inner = area.shrink(18.0);
    let title = cut_top(&mut inner, 16.0);
    pen.title(title, "Installed");
    cut_top(&mut inner, 10.0);
    let columns = ((inner.width() + 12.0) / 212.0).floor().max(1.0);
    let wide = (inner.width() + 12.0) / columns - 12.0;
    for (i, (app, about)) in TILES.into_iter().enumerate() {
        let (row, column) = ((i as f32 / columns).floor(), i as f32 % columns);
        let card = Rect::from_min_size(inner.min + vec2(column * (wide + 12.0), row * 108.0), vec2(wide, 96.0));
        pen.card(card);
        let body = card.shrink(12.0);
        pen.app(Rect::from_min_size(body.min, vec2(34.0, 34.0)), app);
        let text = Rect::from_min_max(body.min + vec2(44.0, 1.0), pos2(body.right(), body.top() + 17.0));
        pen.title(text, app_name(app));
        pen.quiet(text.translate(vec2(0.0, 16.0)), about);
        let buttons = body.with_min_y(body.bottom() - 26.0);
        if i % 3 == 0 {
            let half = (buttons.width() - 8.0) / 2.0;
            pen.button_at(buttons.with_max_x(buttons.left() + half), "Open", false);
            pen.button_at(buttons.with_min_x(buttons.right() - half), "Update", true);
        } else {
            pen.button_at(buttons, "Open", false);
        }
    }
}
