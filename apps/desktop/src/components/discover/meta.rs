//! Shared metadata text helpers for Discovery grid cards and list rows.

use less_core::Loader;
use less_discovery::ResourceProject;
use less_i18n::{self as i18n, Key, Lang};
use less_ui::text_style;
use less_ui::{Palette, spacing};
use rune::{Color, El, col, row, text};

use super::visual;
use crate::state::LessState;

/// Computes shared card display context for a project.
/// # Arguments
/// * `s` - Current launcher state.
/// * `p` - Palette used to theme the output.
/// * `project` - Resource project being rendered.
/// # Returns
/// The language, compatibility flag and accent hue.
/// # Examples
/// ```rust,ignore
/// let _ = card_context(s, p, project);
/// ```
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

/// Builds the icon and title/author header row for a card or list row.
/// # Arguments
/// * `s` - Current launcher state.
/// * `p` - Palette used to theme the output.
/// * `project` - Resource project being rendered.
/// * `lang` - Active interface language.
/// * `hue` - Accent hue derived from the project.
/// * `icon_size` - Input value.
/// # Returns
/// A horizontal header element.
/// # Examples
/// ```rust,ignore
/// let _ = header(s, p, project, lang, hue, icon_size);
/// ```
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

/// Checks whether a project is compatible with the selected instance loader.
/// # Arguments
/// * `s` - Current launcher state.
/// * `project` - Resource project being rendered.
/// # Returns
/// `true` when the project can be installed for that loader.
/// # Examples
/// ```rust,ignore
/// let _ = is_compatible(s, project);
/// ```
pub(super) fn is_compatible(s: &LessState, project: &ResourceProject) -> bool {
    let loader = s
        .selected_instance()
        .map(|instance| instance.loader)
        .unwrap_or(Loader::Vanilla);
    project.is_compatible(loader)
}

/// Builds the title and author text column for a resource.
/// # Arguments
/// * `p` - Palette used to theme the output.
/// * `lang` - Active interface language.
/// * `project` - Resource project being rendered.
/// # Returns
/// A truncating column element.
/// # Examples
/// ```rust,ignore
/// let _ = title_author(p, lang, project);
/// ```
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

mod stats;
pub(super) use stats::{compact_stats, stats_column, updated};
