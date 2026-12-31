//! Grid layout helper shared by card-based screens.

use rune::{El, el, row};

/// Lays out items into fixed-column grid rows with equal-width cells.
///
/// # Arguments
///
/// * `items` - Items to arrange in row-major order.
/// * `columns` - Number of cells per row.
/// * `gap` - Spacing between cells in each row.
/// * `cell` - Callback receiving the flat item index and item reference, returning a cell element.
///
/// # Returns
///
/// A vector of row elements, one per chunk of items, padded with spacers to fill each row.
///
/// # Examples
///
/// ```rust,ignore
/// let rows = grid_rows(&instances, 4, 16.0, |index, instance| {
///     card_for(index, instance)
/// });
/// ```
pub fn grid_rows<T>(
    items: &[T],
    columns: usize,
    gap: f32,
    cell: impl FnMut(usize, &T) -> El,
) -> Vec<El> {
    grid_rows_with(items, columns, gap, false, cell)
}

/// Lays out items into fixed-column rows whose cells stretch to equal height.
/// # Arguments
/// * `items` - Items to render.
/// * `columns` - Number of grid columns.
/// * `gap` - Gap between cells in points.
/// * `cell` - Callback that builds one cell element.
/// # Returns
/// A vector of row elements, one per chunk of items.
/// # Examples
/// ```rust,ignore
/// let _ = grid_rows_stretch(items, columns, gap, cell);
/// ```
pub fn grid_rows_stretch<T>(
    items: &[T],
    columns: usize,
    gap: f32,
    cell: impl FnMut(usize, &T) -> El,
) -> Vec<El> {
    grid_rows_with(items, columns, gap, true, cell)
}

/// Internal grid row builder supporting optional equal-height stretching.
/// # Arguments
/// * `items` - Items to render.
/// * `columns` - Number of grid columns.
/// * `gap` - Gap between cells in points.
/// * `stretch` - Whether cells stretch to equal row height.
/// * `cell` - Callback that builds one cell element.
/// # Returns
/// A vector of row elements with spacers for incomplete rows.
/// # Examples
/// ```rust,ignore
/// let _ = grid_rows_with(items, columns, gap, stretch, cell);
/// ```
fn grid_rows_with<T>(
    items: &[T],
    columns: usize,
    gap: f32,
    stretch: bool,
    mut cell: impl FnMut(usize, &T) -> El,
) -> Vec<El> {
    let mut rows = Vec::new();
    for (row_idx, chunk) in items.chunks(columns).enumerate() {
        let mut r = row()
            .key(format!("grid-row-{row_idx}"))
            .w_full()
            .gap(gap);
        r = if stretch {
            r.items_stretch()
        } else {
            r.items_start()
        };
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
