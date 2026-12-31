//! Discovery body: states, responsive grid/list layouts and loading skeletons.

use less_i18n::{self as i18n, Key};
use less_ui::{ButtonKind, ButtonSize, Icon, Palette, action_button, placeholder_text, spacing};
use rune::{El, Tx, col, row};

use super::super::grid_rows::grid_rows_stretch;
use super::{cards, list, pagination, skeleton};
use crate::state::{DISCOVERY_PAGE_SIZE, DiscoveryViewMode, LessState};

const WIDE_GRID_BREAKPOINT: f32 = 1320.0;

fn grid_columns(window_width: f32) -> usize {
    if window_width < WIDE_GRID_BREAKPOINT {
        3
    } else {
        4
    }
}

pub(super) fn body(s: &LessState, p: &Palette, window_width: f32) -> El {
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
        return skeleton_body(s, p, window_width);
    }
    if s.discovery_results.is_empty() {
        return placeholder_text(p, i18n::tr(lang, Key::DiscoverEmpty));
    }
    match s.discovery_view {
        DiscoveryViewMode::Grid => grid_results(s, p, window_width),
        DiscoveryViewMode::List => col()
            .key("discover-results")
            .w_full()
            .gap(spacing::S4)
            .child(list::list(s, p))
            .child(pagination::pagination(s, p)),
    }
}

fn grid_results(s: &LessState, p: &Palette, window_width: f32) -> El {
    let items: Vec<&less_discovery::ResourceProject> = s.discovery_results.iter().collect();
    let cells = grid_rows_stretch(
        &items,
        grid_columns(window_width),
        spacing::S4,
        |_, project| cards::resource_card(s, p, project),
    );
    col()
        .key("discover-results")
        .w_full()
        .gap(spacing::S4)
        .child(col().w_full().gap(spacing::S4).children(cells))
        .child(pagination::pagination(s, p))
}

fn skeleton_body(s: &LessState, p: &Palette, window_width: f32) -> El {
    let label = i18n::tr(s.lang, Key::DiscoverLoading);
    match s.discovery_view {
        DiscoveryViewMode::Grid => {
            let indices: Vec<usize> = (0..DISCOVERY_PAGE_SIZE as usize).collect();
            let cells = grid_rows_stretch(
                &indices,
                grid_columns(window_width),
                spacing::S4,
                |_, index| skeleton::grid_card(p, *index),
            );
            col()
                .key("discover-skeleton")
                .role("status")
                .label(label)
                .w_full()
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
