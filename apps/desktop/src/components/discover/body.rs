//! Discovery body: states, responsive grid/list layouts and loading skeletons.

use less_i18n::{self as i18n, Key};
use less_ui::{ButtonKind, ButtonSize, Icon, Palette, action_button, placeholder_text, spacing};
use rune::{El, Tx, col, row};

use super::super::grid_rows::grid_rows_stretch;
mod skeletons;

use super::{cards, list, pagination};
use crate::state::{DiscoveryViewMode, LessState};

const WIDE_GRID_BREAKPOINT: f32 = 1030.0;
const MEDIUM_GRID_BREAKPOINT: f32 = 720.0;
const NARROW_GRID_BREAKPOINT: f32 = 470.0;

/// Chooses the responsive grid column count for the available content width.
/// # Arguments
/// * `content_width` - Available content width in points.
/// # Returns
/// One to four columns depending on the available width.
/// # Examples
/// ```rust,ignore
/// let _ = grid_columns(content_width);
/// ```
fn grid_columns(content_width: f32) -> usize {
    if content_width >= WIDE_GRID_BREAKPOINT {
        4
    } else if content_width >= MEDIUM_GRID_BREAKPOINT {
        3
    } else if content_width >= NARROW_GRID_BREAKPOINT {
        2
    } else {
        1
    }
}

/// Renders the Discovery body for the current loading and result state.
/// # Arguments
/// * `s` - Current launcher state.
/// * `p` - Palette used to theme the output.
/// * `content_width` - Available content width in points.
/// # Returns
/// An empty state, skeleton, error panel, or resource grid/list.
/// # Examples
/// ```rust,ignore
/// let _ = body(s, p, content_width);
/// ```
pub(super) fn body(s: &LessState, p: &Palette, content_width: f32) -> El {
    let lang = s.lang;
    if s.selected_instance().is_none() {
        return placeholder_text(p, i18n::tr(lang, Key::DiscoverNoInstance));
    }
    if !s.discovery_provider.is_available() {
        return placeholder_text(p, i18n::tr(lang, Key::DiscoverCurseForgeSoon));
    }
    if let Some(error) = &s.discovery_error {
        let message = i18n::tf(lang, Key::DiscoverError, &[("error", error)]);
        return col()
            .key("discover-error")
            .w_full()
            .min_w(0.0)
            .gap(spacing::S3)
            .child(placeholder_text(p, &message))
            .child(row().justify_center().child(action_button(
                p,
                "discover-retry",
                i18n::tr(lang, Key::DiscoverRetry),
                Some(Icon::RefreshCw),
                ButtonKind::Secondary,
                ButtonSize::Small,
                |s: &mut LessState, tx: &mut Tx| s.retry_discovery(tx),
            )));
    }
    if s.discovery_job.is_some() || !s.discovery_loaded {
        return skeletons::skeleton_body(s, p, content_width);
    }
    if s.discovery_results.is_empty() {
        return placeholder_text(p, i18n::tr(lang, Key::DiscoverEmpty));
    }
    match s.discovery_view {
        DiscoveryViewMode::Grid => grid_results(s, p, content_width),
        DiscoveryViewMode::List => col()
            .key("discover-results")
            .w_full()
            .min_w(0.0)
            .gap(spacing::S4)
            .child(list::list(s, p))
            .child(pagination::pagination(s, p)),
    }
}

/// Renders resource cards in the responsive grid layout with pagination.
/// # Arguments
/// * `s` - Current launcher state.
/// * `p` - Palette used to theme the output.
/// * `content_width` - Available content width in points.
/// # Returns
/// A grid column element containing all rows and pagination.
/// # Examples
/// ```rust,ignore
/// let _ = grid_results(s, p, content_width);
/// ```
fn grid_results(s: &LessState, p: &Palette, content_width: f32) -> El {
    let items: Vec<&less_discovery::ResourceProject> = s.discovery_results.iter().collect();
    let cells = grid_rows_stretch(
        &items,
        grid_columns(content_width),
        spacing::S4,
        |_, project| cards::resource_card(s, p, project),
    );
    col()
        .key("discover-results")
        .w_full()
        .min_w(0.0)
        .gap(spacing::S4)
        .child(col().w_full().min_w(0.0).gap(spacing::S4).children(cells))
        .child(pagination::pagination(s, p))
}
