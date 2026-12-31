//! Shared metadata text helpers for Discovery grid cards and list rows.

use less_core::Loader;
use less_discovery::{ResourceProject, format_count};
use less_i18n::{self as i18n, Key, Lang};
use less_ui::text_style;
use less_ui::{Palette, spacing};
use rune::{Color, El, col, row, text};

use super::visual;
use crate::state::LessState;

pub(super) fn card_context(
    s: &LessState,
    p: &Palette,
    project: &ResourceProject,
) -> (Lang, bool, Color) {
    (
        s.lang,
        is_compatible(s, project),
        visual::project_hue(p, project),
    )
}

pub(super) fn header(
    s: &LessState,
    p: &Palette,
    project: &ResourceProject,
    lang: Lang,
    hue: Color,
    icon_size: f32,
) -> El {
    row()
        .w_full()
        .center_y()
        .gap(spacing::S3)
        .child(visual::icon(s, p, project, hue, icon_size))
        .child(title_author(p, lang, project))
}

pub(super) fn is_compatible(s: &LessState, project: &ResourceProject) -> bool {
    let loader = s
        .selected_instance()
        .map(|instance| instance.loader)
        .unwrap_or(Loader::Vanilla);
    project.is_compatible(loader)
}

pub(super) fn title_author(p: &Palette, lang: Lang, project: &ResourceProject) -> El {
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
        )
}

pub(super) fn downloads(p: &Palette, lang: Lang, project: &ResourceProject) -> El {
    let count = format_count(project.downloads);
    text(i18n::tf(lang, Key::DiscoverDownloads, &[("count", &count)]))
        .font(text_style::CAPTION)
        .color(p.muted)
}

pub(super) fn follows(p: &Palette, lang: Lang, project: &ResourceProject) -> El {
    let count = format_count(project.follows);
    text(i18n::tf(lang, Key::DiscoverFollows, &[("count", &count)]))
        .font(text_style::CAPTION)
        .color(p.faint)
}

pub(super) fn updated(p: &Palette, lang: Lang, project: &ResourceProject) -> El {
    text(i18n::tf(
        lang,
        Key::DiscoverUpdated,
        &[("date", project.updated_date())],
    ))
    .font(text_style::CAPTION)
    .color(p.faint)
}

pub(super) fn stats_column(p: &Palette, lang: Lang, project: &ResourceProject) -> El {
    col()
        .items_end()
        .gap(spacing::PX)
        .child(downloads(p, lang, project))
        .child(follows(p, lang, project))
        .child(updated(p, lang, project))
}

pub(super) fn compact_stats(p: &Palette, lang: Lang, project: &ResourceProject) -> El {
    col()
        .grow(1.0)
        .min_w(0.0)
        .gap(spacing::PX)
        .child(downloads(p, lang, project).w_full().truncate())
        .child(follows(p, lang, project).w_full().truncate())
}
