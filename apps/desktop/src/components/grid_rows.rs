//! Grid layout helper shared by card-based screens.

use rune::{El, el, row};

pub fn grid_rows<T>(
    items: &[T],
    columns: usize,
    gap: f32,
    mut cell: impl FnMut(usize, &T) -> El,
) -> Vec<El> {
    let mut rows = Vec::new();
    for (row_idx, chunk) in items.chunks(columns).enumerate() {
        let mut r = row()
            .key(format!("grid-row-{row_idx}"))
            .w_full()
            .gap(gap)
            .items_start();
        for (i, item) in chunk.iter().enumerate() {
            let idx = row_idx * columns + i;
            r = r.child(cell(idx, item).grow(1.0).min_w(0.0));
        }
        for _ in chunk.len()..columns {
            r = r.child(el().grow(1.0).min_w(0.0));
        }
        rows.push(r);
    }
    rows
}
