//! The templates of the apps that make documents: WordCraft, GridCraft, DeckCraft and DesignCraft.

use craft_theme::ColorToken as T;
use egui::{Align2, Color32, Rect, pos2, vec2};

use super::frame::{Bars, Section, Side, bars, canvas, fit, hex, options, side, text_lines, tools};
use super::pen::{Flow, Pen, cut_bottom, cut_right, cut_top};
use crate::model::parts::Kind;

/// The colour of text on white paper.
const PAPER_INK: Color32 = Color32::from_rgb(0x1A, 0x1A, 0x1A);

pub(super) fn word(pen: &mut Pen<'_>) {
    let menus = &["Home", "Insert", "Layout", "Review"];
    let mut area = bars(pen, &Bars { id: "wordcraft", menus, act: "Share", foot: "Page 1 of 4 · 1,204 words" });
    let mut flow = options(pen, &mut area);
    pen.field(&mut flow, "Figtree", 110.0);
    pen.field(&mut flow, "12", 42.0);
    for (i, name) in ["text_bold", "text_italic", "text_underline", "align_left", "list"].into_iter().enumerate() {
        pen.tool(&mut flow, name, i == 0);
    }
    pen.button(&mut flow, "Heading 1");
    pen.button(&mut flow, "Body");
    let column = side(pen, &mut area, Side::Left);
    let mut outline = Section::new(pen, column, "Outline");
    outline.list(pen, &["Introduction", "The brief", "Approach", "Next steps"], 1, None);
    outline.end(pen, column);
    let middle = canvas(pen, area, 0.0);
    let half = (middle.width() - 44.0).min(500.0) / 2.0;
    let x = middle.center().x;
    let page = Rect::from_min_max(pos2(x - half, middle.top() + 24.0), pos2(x + half, middle.bottom()));
    pen.paper(page, Color32::WHITE);
    let old = pen.clip(page);
    let mut text = page.shrink2(vec2(44.0, 40.0));
    let heading = cut_top(&mut text, 44.0);
    pen.ink(heading.min, Align2::LEFT_TOP, "The brief", 22.0, true, PAPER_INK);
    text_lines(pen, &mut text, 4);
    cut_top(&mut text, 16.0);
    text_lines(pen, &mut text, 8);
    pen.unclip(old);
}

pub(super) fn grid(pen: &mut Pen<'_>) {
    let menus = &["Home", "Insert", "Formulas", "Data"];
    let mut area = bars(pen, &Bars { id: "gridcraft", menus, act: "Share", foot: "Sheet 1 · Total 18,420" });
    let mut flow = options(pen, &mut area);
    pen.field(&mut flow, "C4", 48.0);
    let end = pen.button_size("Currency").x + 2.0 * 36.0 + 10.0;
    let wide = (flow.rest.width() - end).max(80.0);
    pen.field(&mut flow, "=SUM(C2:C3)", wide);
    pen.tool(&mut flow, "text_bold", false);
    pen.tool(&mut flow, "align_right", false);
    pen.button(&mut flow, "Currency");
    pen.fill(area, T::SurfaceBackground);
    pen.part(Kind::Back, area);
    let old = pen.clip(area);
    let wide = (area.width() - 36.0) / 6.0;
    let rows = (area.height() / 28.0).ceil().clamp(0.0, 80.0) as usize;
    for row in 0..rows {
        for column in 0..7_usize {
            let (left, width) = if column == 0 { (0.0, 36.0) } else { (36.0 + (column - 1) as f32 * wide, wide) };
            let cell = Rect::from_min_size(area.min + vec2(left, row as f32 * 28.0), vec2(width, 28.0));
            let head = row == 0 || column == 0;
            let on = row == 4 && column == 3;
            if head {
                pen.fill(cell, T::SurfacePanel);
            }
            if on {
                pen.chosen(cell);
            } else {
                pen.rules(cell, [false, true, false, true]);
            }
            let ink = match (on, head) {
                (true, _) => T::TextOnSelected,
                (_, true) => T::TextMuted,
                _ => T::TextNormal,
            };
            pen.words(cell.shrink2(vec2(8.0, 4.0)), &cell_text(row, column), ink, false);
        }
    }
    pen.unclip(old);
}

/// What a cell of the made-up sheet says.
fn cell_text(row: usize, column: usize) -> String {
    let word = |words: [&str; 6], at: usize| words.get(at % 6).copied().unwrap_or_default().to_owned();
    match (row, column) {
        (0, 0) => String::new(),
        (0, column) => word(["A", "B", "C", "D", "E", "F"], column - 1),
        (row, 0) => row.to_string(),
        (13.., _) => String::new(),
        (row, 1) => word(["Item", "Paper", "Ink", "Total", "Frames", "Glass"], row - 1),
        (row, column) => (row * column * 137 % 900 + 100).to_string(),
    }
}

pub(super) fn deck(pen: &mut Pen<'_>) {
    let menus = &["Home", "Insert", "Design", "View"];
    let mut area = bars(pen, &Bars { id: "deckcraft", menus, act: "Present", foot: "Slide 2 of 9" });
    let mut flow = options(pen, &mut area);
    for name in ["text", "image", "square"] {
        pen.tool(&mut flow, name, false);
    }
    pen.button(&mut flow, "New slide");
    pen.button(&mut flow, "Layout");
    let column = side(pen, &mut area, Side::Left);
    let old = pen.clip(column);
    let mut slides = column.shrink(10.0);
    let high = (slides.width() - 10.0) * 9.0 / 16.0 + 10.0;
    for i in 0..4_usize {
        let slide = Rect::from_min_size(slides.min, vec2(slides.width(), high));
        slides.min.y += high + 8.0;
        if i == 1 {
            pen.chosen(slide);
        }
        pen.picture(slide.shrink(5.0), i);
    }
    pen.unclip(old);
    let column = side(pen, &mut area, Side::Right);
    let mut slide = Section::new(pen, column, "Slide");
    let row = slide.row(26.0);
    pen.button_at(row, "Background", false);
    slide.line(pen, "Zoom", 60.0);
    let rest = slide.end(pen, column);
    let mut colours = Section::new(pen, rest, "Colours");
    colours.swatches(pen, &[0xA9_C7D6, 0x3F_6472, 0x1F_3743, 0xF4_EFE2]);
    colours.end(pen, rest);
    let middle = canvas(pen, area, 22.0);
    let mut page = fit(middle, 16.0 / 9.0, 560.0);
    let wide = page.width();
    pen.paper(page, Color32::WHITE);
    let old = pen.clip(page);
    let picture = cut_right(&mut page, wide * 0.44);
    pen.picture(picture, 1);
    let mut text = page.shrink(wide * 0.05);
    let heading = cut_top(&mut text, 44.0);
    pen.ink(heading.min, Align2::LEFT_TOP, "Autumn plan", 22.0, true, PAPER_INK);
    text_lines(pen, &mut text, 4);
    pen.unclip(old);
}

pub(super) fn design(pen: &mut Pen<'_>) {
    let menus = &["File", "Edit", "Page", "Type"];
    let mut area = bars(pen, &Bars { id: "designcraft", menus, act: "Export", foot: "A3 poster" });
    tools(pen, &mut area, &["mouse_pointer_2", "text", "image", "square", "ruler", "eyedropper"]);
    let column = side(pen, &mut area, Side::Right);
    let mut pages = Section::new(pen, column, "Pages");
    pages.list(pen, &["Front", "Back"], 0, Some("file"));
    let rest = pages.end(pen, column);
    let mut text = Section::new(pen, rest, "Text");
    let row = text.row(26.0);
    pen.field(&mut Flow::new(row, 0.0), "Figtree", row.width().min(150.0));
    text.line(pen, "Size", 64.0);
    text.line(pen, "Spacing", 35.0);
    let rest = text.end(pen, rest);
    let mut swatches = Section::new(pen, rest, "Swatches");
    swatches.swatches(pen, &[0xE7_B3A6, 0x6F_4A69, 0x33_284A, 0xF6_ECD8]);
    swatches.end(pen, rest);
    let middle = canvas(pen, area, 22.0);
    let mut page = fit(middle, 297.0 / 420.0, 332.0);
    pen.paper(page, hex(0xF6_ECD8));
    let words = cut_bottom(&mut page, 88.0);
    pen.picture(page, 2);
    let ink = hex(0x33_284A);
    pen.ink(words.min + vec2(20.0, 16.0), Align2::LEFT_TOP, "Summer market", 26.0, true, ink);
    pen.ink(words.min + vec2(20.0, 52.0), Align2::LEFT_TOP, "Every Sunday, 10 to 4", 12.0, false, ink);
}
