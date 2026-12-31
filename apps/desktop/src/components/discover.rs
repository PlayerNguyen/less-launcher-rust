//! Discovery view: provider-aware resource search with filters, cards and pagination.

mod body;
mod cards;
mod controls;
mod footer;
mod list;
mod media;
mod meta;
mod pagination;
mod selects;
mod skeleton;
mod tags;
mod visual;

use less_i18n::{self as i18n, Key};
use less_ui::{Palette, section_header, spacing};
use rune::{El, col, row};

use crate::state::LessState;

pub fn view(s: &LessState, p: &Palette, window_width: f32, overlays: &mut Vec<El>) -> El {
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
        .child(body::body(s, p, window_width))
}
