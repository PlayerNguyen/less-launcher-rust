//! Information card for the Discovery detail view.

use less_discovery::ResourceProject;
use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{Palette, card, spacing};
use rune::{El, col, text};

use super::summary::{categories_summary, versions_summary};
use crate::state::LessState;

/// Renders the information card with type, version, license and category rows.
/// # Arguments
/// * `s` - Current launcher state.
/// * `p` - Palette used to theme the output.
/// * `project` - Resource project being displayed.
/// * `type_label` - Localized resource type label.
/// # Returns
/// A card element containing the resource information rows.
/// # Examples
/// ```rust,ignore
/// let _ = information(s, p, project, type_label);
/// ```
pub(super) fn information(
    s: &LessState,
    p: &Palette,
    project: &ResourceProject,
    type_label: &str,
) -> El {
    let lang = s.lang;
    let latest = project.latest_version.clone().unwrap_or_else(|| "—".into());
    let license = project.license.clone().unwrap_or_else(|| "—".into());
    let versions = versions_summary(lang, project);
    let categories = categories_summary(project);
    card(p)
        .key("discover-detail-information")
        .w_full()
        .min_w(0.0)
        .padding(spacing::S5)
        .gap(spacing::S3)
        .child(
            text(i18n::tr(lang, Key::DiscoverDetailInformation))
                .font(text_style::LG)
                .color(p.text_strong),
        )
        .child(detail_row(
            p,
            i18n::tr(lang, Key::DiscoverDetailType),
            type_label.to_string(),
        ))
        .child(detail_row(
            p,
            i18n::tr(lang, Key::DiscoverDetailLatestVersion),
            latest,
        ))
        .child(detail_row(
            p,
            i18n::tr(lang, Key::DiscoverDetailLicense),
            license,
        ))
        .child(detail_row(
            p,
            i18n::tr(lang, Key::DiscoverDetailSupportedVersions),
            versions,
        ))
        .child(detail_row(
            p,
            i18n::tr(lang, Key::DiscoverDetailCategories),
            categories,
        ))
}

/// Builds a label and wrapped value row for the information card.
/// # Arguments
/// * `p` - Palette used to theme the output.
/// * `label` - Row label.
/// * `value` - Wrapped value text.
/// # Returns
/// A stacked label/value column element.
/// # Examples
/// ```rust,ignore
/// let _ = detail_row(p, label, value);
/// ```
fn detail_row(p: &Palette, label: &str, value: String) -> El {
    col()
        .w_full()
        .min_w(0.0)
        .gap(spacing::S0_5)
        .child(
            text(label.to_string())
                .font(text_style::CAPTION)
                .color(p.faint),
        )
        .child(
            text(value)
                .w_full()
                .wrap()
                .font(text_style::SM)
                .color(p.text),
        )
}
