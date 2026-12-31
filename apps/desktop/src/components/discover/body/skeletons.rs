//! Skeleton layouts shown while Discovery fetches resources.

use less_i18n::{self as i18n, Key};
use less_ui::{Palette, spacing};
use rune::{El, col};

use super::grid_columns;
use crate::components::grid_rows::grid_rows_stretch;
use super::super::skeleton;
use crate::state::{DISCOVERY_PAGE_SIZE, DiscoveryViewMode, LessState};

/// Renders loading skeleton cards or rows with a shared shimmer sweep.
/// # Arguments
/// * `s` - Current launcher state.
/// * `p` - Palette used to theme the output.
/// * `content_width` - Available content width in points.
/// # Returns
/// A skeleton container element for the active view mode.
/// # Examples
/// ```rust,ignore
/// let _ = skeleton_body(s, p, content_width);
/// ```
pub(super) fn skeleton_body(s: &LessState, p: &Palette, content_width: f32) -> El {
    let label = i18n::tr(s.lang, Key::DiscoverLoading);
    match s.discovery_view {
        DiscoveryViewMode::Grid => {
            let indices: Vec<usize> = (0..DISCOVERY_PAGE_SIZE as usize).collect();
            let cells = grid_rows_stretch(
                &indices,
                grid_columns(content_width),
                spacing::S4,
                |_, index| skeleton::grid_card(p, *index),
            );
            col()
                .key("discover-skeleton")
                .role("status")
                .label(label)
                .w_full()
                .min_w(0.0)
                .child(
                    col()
                        .w_full()
                        .gap(spacing::S4)
                        .children(cells),
                )
                .child(skeleton::shimmer_sweep(p))
        }
        DiscoveryViewMode::List => {
            let count = (DISCOVERY_PAGE_SIZE as usize).min(8);
            let rows: Vec<El> = (0..count)
                .map(|index| skeleton::list_row(p, index))
                .collect();
            col()
                .key("discover-skeleton")
                .role("status")
                .label(label)
                .w_full()
                .min_w(0.0)
                .child(
                    col()
                        .w_full()
                        .gap(spacing::S2)
                        .children(rows),
                )
                .child(skeleton::shimmer_sweep(p))
        }
    }
}
