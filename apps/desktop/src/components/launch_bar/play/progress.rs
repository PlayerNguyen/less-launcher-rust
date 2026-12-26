//! Segmented XP-style progress bar inside the launch button while busy.

use less_ui::{Palette, control, radius, spacing};
use rune::{Color, El, Shape, el, row};

pub(super) fn launch_progress(p: &Palette, percent: u8) -> El {
    let frac = f32::from(percent.min(100)) / 100.0;
    let fill_color = p.accent_bright;
    let fill = el()
        .key("play-progress-fill")
        .h_full()
        .grow(frac.max(0.0001))
        .shape_with(move |[w, h], _| segmented_shape(w, h, fill_color));
    let spacer = el().h_full().grow((1.0 - frac).max(0.0001));
    row()
        .key("play-progress")
        .pin(
            Some(spacing::S2_5),
            None,
            Some(spacing::S2_5),
            Some(spacing::S1_5),
        )
        .h(spacing::S1)
        .radius(radius::SM)
        .clip_rounded(radius::SM)
        .fill(p.bg_deep.alpha(0.72))
        .border(control::BORDER, p.accent_line.alpha(0.6))
        .a11y_hidden()
        .child(fill)
        .child(spacer)
}

fn segmented_shape(w: f32, h: f32, color: Color) -> Shape {
    let mut shape = Shape::new();
    let mut x = 0.0;
    while x < w {
        let seg = (w - x).min(7.0);
        shape = shape.rect([x, 0.0, seg, h], color);
        x += 9.0;
    }
    shape
}
