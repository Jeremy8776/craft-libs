//! The made-up landscapes that stand for a person's pictures. They are our own drawing, in fixed colours: a theme
//! never changes a document.

use egui::{Color32, Mesh, Painter, Pos2, Rect, Vec2, pos2, vec2};

use super::frame::hex;

/// Sky, sun, far hills, near hills and ground.
const SKIES: [[u32; 5]; 4] = [
    [0xE9_C9A0, 0xF6_ECD8, 0x8D_6F78, 0x4D_4A68, 0x25_293F],
    [0xA9_C7D6, 0xF4_EFE2, 0x6D_93A0, 0x3F_6472, 0x1F_3743],
    [0xE7_B3A6, 0xFB_E6CF, 0xB0_707E, 0x6F_4A69, 0x33_284A],
    [0xC9_D3A8, 0xF7_F3D9, 0x8A_9F6B, 0x55_6F4C, 0x2A_3D33],
];

/// The size the hills are drawn on.
const SIZE: Vec2 = vec2(400.0, 260.0);
const FAR: [(f32, f32); 7] = [(0.0, 170.0), (90.0, 92.0), (156.0, 154.0), (214.0, 108.0), (300.0, 182.0), (346.0, 152.0), (400.0, 196.0)];
const NEAR: [(f32, f32); 5] = [(0.0, 206.0), (104.0, 152.0), (196.0, 196.0), (280.0, 166.0), (400.0, 212.0)];
const GROUND: [(f32, f32); 4] = [(0.0, 236.0), (130.0, 210.0), (250.0, 228.0), (400.0, 206.0)];

/// Draws landscape `n` across `rect`, cropped to fill it.
pub(super) fn landscape(painter: &Painter, rect: Rect, n: usize) {
    let Some([sky, sun, far, near, ground]) = SKIES.get(n % SKIES.len()).map(|colors| colors.map(hex)) else { return };
    let painter = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
    painter.rect_filled(rect, 0.0, sky);
    let scale = (rect.width() / SIZE.x).max(rect.height() / SIZE.y);
    let at = |x: f32, y: f32| rect.center() + (vec2(x, y) - SIZE / 2.0) * scale;
    painter.circle_filled(at(286.0 - ((n * 37) % 190) as f32, 78.0), 34.0 * scale, sun);
    for (hills, color) in [(&FAR[..], far), (&NEAR[..], near), (&GROUND[..], ground)] {
        painter.add(below(hills.iter().map(|(x, y)| at(*x, *y)), at(0.0, SIZE.y).y, color));
    }
}

/// The area under the line through `points`, down to `bottom`.
fn below(points: impl Iterator<Item = Pos2>, bottom: f32, color: Color32) -> Mesh {
    let mut mesh = Mesh::default();
    for (i, point) in points.enumerate() {
        mesh.colored_vertex(point, color);
        mesh.colored_vertex(pos2(point.x, bottom), color);
        if let Some(from) = (i as u32).checked_sub(1) {
            mesh.add_triangle(2 * from, 2 * from + 1, 2 * from + 2);
            mesh.add_triangle(2 * from + 1, 2 * from + 2, 2 * from + 3);
        }
    }
    mesh
}
