//! Stats grid for the Discovery detail view.

use less_discovery::{ResourceProject, format_count};
use less_i18n::{self as i18n, Key};
use less_ui::{Palette, spacing, stat};
use rune::{El, col, row};

use super::super::relative_date::relative_updated;
use crate::state::LessState;

/// Renders the download, follower and date stats grid for a resource detail.
/// # Arguments
/// * `s` - Current launcher state.
/// * `p` - Palette used to theme the output.
/// * `project` - Resource project being displayed.
/// # Returns
/// A column with two rows of stat cells.
/// # Examples
/// ```rust,ignore
/// let _ = stats(s, p, project);
/// ```
pub(super) fn stats(s: &LessState, p: &Palette, project: &ResourceProject) -> El {
    let lang = s.lang;
    let downloads = format_count(project.downloads);
    let followers = format_count(project.follows);
    let updated = relative_updated(lang, project);
    let published = project.date_created.get(..10).unwrap_or(&project.date_created);
    col()
        .w_full()
        .min_w(0.0)
        .gap(spacing::S3)
        .child(
            row()
                .w_full()
                .min_w(0.0)
                .gap(spacing::S4)
                .child(stat(
                    p,
                    i18n::tr(lang, Key::DiscoverDetailDownloads),
                    downloads,
                    p.text_strong,
                ))
                .child(stat(
                    p,
                    i18n::tr(lang, Key::DiscoverDetailFollowers),
                    followers,
                    p.text_strong,
                )),
        )
        .child(
            row()
                .w_full()
                .min_w(0.0)
                .gap(spacing::S4)
                .child(stat(
                    p,
                    i18n::tr(lang, Key::DiscoverDetailUpdated),
                    updated,
                    p.muted,
                ))
                .child(stat(
                    p,
                    i18n::tr(lang, Key::DiscoverDetailPublished),
                    published.to_string(),
                    p.muted,
                )),
        )
}
