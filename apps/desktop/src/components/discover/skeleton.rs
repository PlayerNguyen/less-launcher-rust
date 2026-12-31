//! Shimmering skeleton placeholders shown while Discovery fetches results.

mod parts;

pub(super) use parts::shimmer_overlay;
use parts::{bar, bar_full, block};

use less_ui::{Palette, card, radius, spacing};
use rune::{El, col, el, row};

pub(super) fn grid_card(p: &Palette, index: usize) -> El {
    let key = format!("discover-skeleton-card-{index}");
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
        .key(key.clone())
        .w_full()
        .min_h(304.0)
        .clip_rounded(radius::R2XL)
        .child(el().w_full().h(104.0).fill(p.raised))
        .child(content)
        .child(shimmer_overlay(p, key, radius::R2XL))
}

pub(super) fn list_row(p: &Palette, index: usize) -> El {
    let key = format!("discover-skeleton-row-{index}");
    card(p)
        .key(key.clone())
        .w_full()
        .clip_rounded(radius::R2XL)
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
        .child(shimmer_overlay(p, key, radius::R2XL))
}
