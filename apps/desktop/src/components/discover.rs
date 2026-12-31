//! Discovery view: provider-aware resource search with filters, cards and pagination.

mod cards;
mod controls;
mod pagination;
mod selects;

use less_i18n::{self as i18n, Key};
use less_ui::{
    ButtonKind, ButtonSize, Icon, Palette, action_button, placeholder_text, section_header, spacing,
};
use rune::{El, Tx, col, row};

use super::grid_rows::grid_rows;
use crate::state::LessState;

pub fn view(s: &LessState, p: &Palette, overlays: &mut Vec<El>) -> El {
    let lang = s.lang;
    let subtitle = match s.selected_instance() {
        Some(instance) => {
            let loader = i18n::loader_label(lang, instance.loader);
            i18n::tf(
                lang,
                Key::DiscoverSubtitle,
                &[
                    ("name", &instance.name),
                    ("version", &instance.version),
                    ("loader", loader),
                ],
            )
        }
        None => i18n::tr(lang, Key::DiscoverNoInstance).to_string(),
    };
    let header = row()
        .w_full()
        .items_center()
        .justify_between()
        .gap(spacing::S4)
        .child(section_header(
            p,
            i18n::tr(lang, Key::DiscoverTitle),
            &subtitle,
        ))
        .child(
            row()
                .center_y()
                .gap(spacing::S3)
                .child(controls::search(s, p))
                .child(selects::provider_select(s, p, overlays)),
        );
    col()
        .key("view-discover")
        .w_full()
        .gap(spacing::S5)
        .child(header)
        .child(controls::toolbar(s, p, overlays))
        .child(body(s, p))
}

fn body(s: &LessState, p: &Palette) -> El {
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
    if s.discovery_job.is_some() && s.discovery_results.is_empty() {
        return placeholder_text(p, i18n::tr(lang, Key::DiscoverLoading));
    }
    if s.discovery_results.is_empty() {
        return placeholder_text(p, i18n::tr(lang, Key::DiscoverEmpty));
    }
    let items: Vec<&less_discovery::ResourceProject> = s.discovery_results.iter().collect();
    let cells = grid_rows(&items, 3, spacing::S4, |_, project| {
        cards::resource_card(s, p, project)
    });
    col()
        .key("discover-results")
        .w_full()
        .gap(spacing::S4)
        .child(col().w_full().gap(spacing::S4).children(cells))
        .child(pagination::pagination(s, p))
}
