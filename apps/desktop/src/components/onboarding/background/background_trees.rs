//! Voxel tree blocks for the Rune-primitive fallback backdrop.

use rune::{Color, El, el};

use super::BackdropColors;

const BLOCK_W: f32 = 0.036;
const BLOCK_H: f32 = 0.032;
const TRUNK_W: f32 = 0.012;

pub(super) fn trees(
    c: &BackdropColors,
    cols: &[(f32, f32)],
    specs: &[(usize, f32)],
    base: Color,
) -> El {
    let total: f32 = cols.iter().map(|&(w, _)| w).sum();
    let mut layer = el().absolute(0.0, 0.0).w_full().h_full().a11y_hidden();
    let mut start = 0.0;
    for (idx, &(weight, ground_h)) in cols.iter().enumerate() {
        let center = (start + weight * 0.5) / total;
        start += weight;
        for &(col, blocks) in specs {
            if col == idx {
                layer = layer.child(tree(c, center, ground_h, blocks, base));
            }
        }
    }
    layer
}

fn tree(c: &BackdropColors, center: f32, ground_h: f32, blocks: f32, base: Color) -> El {
    let top = 1.0 - ground_h - blocks * BLOCK_H;
    let leaf = base.mix(c.rim, 0.16);
    let leaf_shade = base.mix(Color::BLACK, 0.10).mix(c.rim, 0.06);
    let trunk = base.mix(Color::BLACK, 0.45);
    let trunk_top = top + 2.0 * BLOCK_H;
    let mut el = el()
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .a11y_hidden()
        .child(block(
            center - TRUNK_W * 0.5,
            trunk_top,
            TRUNK_W,
            1.0 - ground_h - trunk_top,
            trunk,
        ));
    let rows: [(f32, usize, Color); 3] = [
        (0.0, 1, leaf),
        (1.0, 3, leaf),
        (2.0, 3, leaf_shade),
    ];
    for (row, count, fill) in rows {
        let width = count as f32;
        let y = top + row * BLOCK_H;
        for i in 0..count {
            let x = center - (width * 0.5 - i as f32) * BLOCK_W;
            let shade = if i == 0 {
                fill.mix(Color::BLACK, 0.08)
            } else if i + 1 == count {
                fill.mix(c.rim, 0.16)
            } else {
                fill
            };
            el = el.child(block(x, y, BLOCK_W, BLOCK_H, shade));
        }
    }
    el
}

fn block(x: f32, y: f32, w: f32, h: f32, fill: Color) -> El {
    el().left_frac(x)
        .top_frac(y)
        .w_frac(w)
        .h_frac(h)
        .fill(fill)
        .a11y_hidden()
}
