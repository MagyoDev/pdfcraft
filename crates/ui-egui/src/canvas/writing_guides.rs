//! Screen-only writing guides for handwritten annotations.

use egui::{Color32, Painter, Stroke};

use super::PageXform;

const MAX_LINES: usize = 2048;

pub(super) fn paint(
    painter: &Painter,
    xf: &PageXform,
    spacing_pt: f32,
    opacity: f32,
) {
    if !xf.rect.is_finite()
        || !xf.rect.is_positive()
        || !xf.ph.is_finite()
        || !spacing_pt.is_finite()
        || !opacity.is_finite()
        || spacing_pt <= 0.0
    {
        return;
    }

    let alpha = (opacity.clamp(0.0, 1.0) * 255.0) as u8;

    let color = Color32::from_rgba_unmultiplied(
        82, 137, 199, alpha,
    );

    let stroke = Stroke::new(0.8, color);

    let painter = painter.with_clip_rect(
        painter.clip_rect().intersect(xf.rect),
    );

    for index in 1..=MAX_LINES {
        let y = index as f32 * spacing_pt;

        if y >= xf.ph {
            break;
        }

        let v = y / xf.ph;

        let start = xf.norm_to_screen(0.0, v);
        let end = xf.norm_to_screen(1.0, v);

        painter.line_segment([start, end], stroke);
    }
}
