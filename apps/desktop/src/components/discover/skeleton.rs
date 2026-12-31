//! Shimmering skeleton placeholders shown while Discovery fetches results.

mod parts;

pub(super) use parts::shimmer_sweep;
use parts::{bar, bar_full, block};

use less_ui::{Palette, card, radius, spacing};
use rune::{El, col, el, row};

/// Builds the static base layout for one skeleton grid card.
/// # Arguments
/// * `p` - Palette used to theme the output.
/// * `index` - Zero-based item index.
/// # Returns
/// A card element matching the resource card geometry.
/// # Examples
/// ```rust,ignore
/// let _ = grid_card(p, index);
/// ```
pub(super) fn grid_card(p: &Palette, index: usize) -> El {
    let content = col()
        .w_full()
        .grow(1.0)
        .padding(spacing::S4)
        .gap(spacing::S3)
        .justify_between()
        .child(
            col()
                .w_full()
                .gap(spacing::S3)
                .child(
                    row()
                        .w_full()
                        .center_y()
                        .gap(spacing::S3)
                        .child(block(p, 38.0, 38.0, radius::LG))
                        .child(
                            col()
                                .grow(1.0)
                                .gap(spacing::S2)
                                .child(bar(p, 120.0, 12.0))
                                .child(bar(p, 76.0, 9.0)),
                        ),
                )
                .child(bar_full(p, 11.0))
                .child(bar(p, 150.0, 11.0))
                .child(
                    row()
                        .gap(spacing::S1_5)
                        .child(block(p, 50.0, 18.0, radius::FULL))
                        .child(block(p, 58.0, 18.0, radius::FULL)),
                ),
        )
        .child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .child(bar(p, 84.0, 9.0))
                .child(block(p, 74.0, 30.0, radius::LG)),
        );
    card(p)
        .key(format!("discover-skeleton-card-{index}"))
        .w_full()
        .h_full()
        .min_h(304.0)
        .radius(radius::R2XL)
        .child(el().w_full().h(104.0).fill(p.raised))
        .child(content)
}

/// Builds the static base layout for one skeleton list row.
/// # Arguments
/// * `p` - Palette used to theme the output.
/// * `index` - Zero-based item index.
/// # Returns
/// A card element matching the resource list row geometry.
/// # Examples
/// ```rust,ignore
/// let _ = list_row(p, index);
/// ```
pub(super) fn list_row(p: &Palette, index: usize) -> El {
    card(p)
        .key(format!("discover-skeleton-row-{index}"))
        .w_full()
        .radius(radius::R2XL)
        .padding(spacing::S3)
        .child(
            row()
                .w_full()
                .center_y()
                .gap(spacing::S3)
                .child(block(p, 148.0, 84.0, radius::LG))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(spacing::S2)
                        .child(
                            row()
                                .w_full()
                                .center_y()
                                .gap(spacing::S2)
                                .child(block(p, 28.0, 28.0, radius::MD))
                                .child(bar(p, 140.0, 12.0)),
                        )
                        .child(bar_full(p, 10.0))
                        .child(
                            row()
                                .gap(spacing::S1_5)
                                .child(block(p, 48.0, 18.0, radius::FULL))
                                .child(block(p, 52.0, 18.0, radius::FULL)),
                        ),
                )
                .child(
                    col()
                        .items_end()
                        .gap(spacing::S2)
                        .child(bar(p, 72.0, 9.0))
                        .child(block(p, 74.0, 30.0, radius::LG)),
                ),
        )
}
