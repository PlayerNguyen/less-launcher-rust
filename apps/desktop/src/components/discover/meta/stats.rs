//! Download, follower and update metadata helpers for Discovery cards.

use less_discovery::{ResourceProject, format_count};
use less_i18n::{self as i18n, Key, Lang};
use less_ui::text_style;
use less_ui::{Palette, spacing};
use rune::{El, col, text};

use super::super::relative_date::relative_updated;

/// Builds the localized download count text.
/// # Arguments
/// * `p` - Palette used to theme the output.
/// * `lang` - Active interface language.
/// * `project` - Resource project being rendered.
/// # Returns
/// A caption text element for downloads.
/// # Examples
/// ```rust,ignore
/// let _ = downloads(p, lang, project);
/// ```
pub(crate) fn downloads(p: &Palette, lang: Lang, project: &ResourceProject) -> El {
    let count = format_count(project.downloads);
    text(i18n::tf(lang, Key::DiscoverDownloads, &[("count", &count)]))
        .font(text_style::CAPTION)
        .color(p.muted)
}

/// Builds the localized follower count text.
/// # Arguments
/// * `p` - Palette used to theme the output.
/// * `lang` - Active interface language.
/// * `project` - Resource project being rendered.
/// # Returns
/// A caption text element for followers.
/// # Examples
/// ```rust,ignore
/// let _ = follows(p, lang, project);
/// ```
pub(crate) fn follows(p: &Palette, lang: Lang, project: &ResourceProject) -> El {
    let count = format_count(project.follows);
    text(i18n::tf(lang, Key::DiscoverFollows, &[("count", &count)]))
        .font(text_style::CAPTION)
        .color(p.faint)
}

/// Builds the localized updated-date text.
/// # Arguments
/// * `p` - Palette used to theme the output.
/// * `lang` - Active interface language.
/// * `project` - Resource project being rendered.
/// # Returns
/// A caption text element for the update date.
/// # Examples
/// ```rust,ignore
/// let _ = updated(p, lang, project);
/// ```
pub(crate) fn updated(p: &Palette, lang: Lang, project: &ResourceProject) -> El {
    let relative = relative_updated(lang, project);
    text(i18n::tf(
        lang,
        Key::DiscoverUpdated,
        &[("date", &relative)],
    ))
    .font(text_style::CAPTION)
    .color(p.faint)
}

/// Builds the right-aligned metadata column used by list rows.
/// # Arguments
/// * `p` - Palette used to theme the output.
/// * `lang` - Active interface language.
/// * `project` - Resource project being rendered.
/// # Returns
/// A column with downloads, followers and updated date.
/// # Examples
/// ```rust,ignore
/// let _ = stats_column(p, lang, project);
/// ```
pub(crate) fn stats_column(p: &Palette, lang: Lang, project: &ResourceProject) -> El {
    col()
        .items_end()
        .gap(spacing::PX)
        .child(downloads(p, lang, project))
        .child(follows(p, lang, project))
        .child(updated(p, lang, project))
}

/// Builds the shrinking stats column used by grid card footers.
/// # Arguments
/// * `p` - Palette used to theme the output.
/// * `lang` - Active interface language.
/// * `project` - Resource project being rendered.
/// # Returns
/// A growable column with truncated downloads and follower lines.
/// # Examples
/// ```rust,ignore
/// let _ = compact_stats(p, lang, project);
/// ```
pub(crate) fn compact_stats(p: &Palette, lang: Lang, project: &ResourceProject) -> El {
    col()
        .grow(1.0)
        .min_w(0.0)
        .gap(spacing::PX)
        .child(downloads(p, lang, project).w_full().truncate())
        .child(follows(p, lang, project).w_full().truncate())
}
