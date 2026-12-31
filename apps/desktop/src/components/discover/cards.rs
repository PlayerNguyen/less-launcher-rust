//! Resource cards with provider metadata and loader compatibility pills.

mod footer;
mod tags;

use less_core::Loader;
use less_discovery::{ResourceProject, format_count, loader_from_id};
use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{Icon, Palette, card, control, icon_tile, motion, spacing};
use rune::{El, col, row, text};

use crate::state::LessState;

pub(super) fn resource_card(s: &LessState, p: &Palette, project: &ResourceProject) -> El {
    let lang = s.lang;
    let instance_loader = s
        .selected_instance()
        .map(|instance| instance.loader)
        .unwrap_or(Loader::Vanilla);
    let compatible = project.is_compatible(instance_loader);
    let hue = project
        .loaders()
        .first()
        .and_then(|id| loader_from_id(id))
        .map(|loader| p.loader_color(loader))
        .unwrap_or(p.accent_bright);
    let downloads = format_count(project.downloads);
    let follows = format_count(project.follows);
    let header = row()
        .w_full()
        .center_y()
        .gap(spacing::S3)
        .child(icon_tile(p, Icon::Package, 34.0, 16.0, hue))
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(spacing::S0_5)
                .child(
                    text(project.title.clone())
                        .font(text_style::CARD_TITLE)
                        .color(p.text_strong)
                        .truncate(),
                )
                .child(
                    text(i18n::tf(
                        lang,
                        Key::DiscoverAuthor,
                        &[("author", &project.author)],
                    ))
                    .font(text_style::CAPTION)
                    .color(p.faint)
                    .truncate(),
                ),
        )
        .child(
            col()
                .items_end()
                .gap(spacing::PX)
                .child(
                    text(i18n::tf(
                        lang,
                        Key::DiscoverDownloads,
                        &[("count", &downloads)],
                    ))
                    .font(text_style::CAPTION)
                    .color(p.muted),
                )
                .child(
                    text(i18n::tf(lang, Key::DiscoverFollows, &[("count", &follows)]))
                        .font(text_style::CAPTION)
                        .color(p.faint),
                ),
        );
    card(p)
        .key(format!("resource-{}", project.id))
        .w_full()
        .min_h(214.0)
        .padding(spacing::S4)
        .gap(spacing::S3)
        .justify_between()
        .hover(p.card_hover)
        .motion(motion::SNAPPY)
        .child(
            col()
                .w_full()
                .gap(spacing::S2)
                .child(header)
                .child(
                    text(project.description.clone())
                        .w_full()
                        .wrap()
                        .max_lines(2)
                        .font(text_style::SM.lh(18.0))
                        .color(p.muted),
                )
                .child(tags::tags_row(p, lang, project, compatible)),
        )
        .child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .pt(spacing::S3)
                .border_sides([control::BORDER, 0.0, 0.0, 0.0], p.line_soft)
                .child(
                    text(i18n::tf(
                        lang,
                        Key::DiscoverUpdated,
                        &[("date", project.updated_date())],
                    ))
                    .font(text_style::CAPTION)
                    .color(p.faint),
                )
                .child(footer::footer_action(s, p, project, compatible)),
        )
}
