//! Main preview card for the Discovery detail view.

use less_discovery::ResourceProject;
use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{Palette, badge, card, radius, spacing};
use rune::{El, col, row, text};

use super::super::{footer, meta, tags, visual};
use super::{gallery, stats};
use crate::state::LessState;

/// Renders the main preview card with gallery, title, description and stats.
/// # Arguments
/// * `s` - Current launcher state.
/// * `p` - Palette used to theme the output.
/// * `project` - Resource project being displayed.
/// * `type_label` - Localized resource type label.
/// * `width` - Available main card width in points.
/// # Returns
/// A card element containing the preview and primary resource information.
/// # Examples
/// ```rust,ignore
/// let _ = hero(s, p, project, type_label, width);
/// ```
pub(super) fn hero(
    s: &LessState,
    p: &Palette,
    project: &ResourceProject,
    type_label: &str,
    width: f32,
) -> El {
    let lang = s.lang;
    let (_, compatible, hue) = meta::card_context(s, p, project);
    let cover = gallery::banner(s, p, project, hue, width);
    let author = i18n::tf(lang, Key::DiscoverAuthor, &[("author", &project.author)]);
    let header = row()
        .w_full()
        .min_w(0.0)
        .center_y()
        .gap(spacing::S4)
        .child(visual::icon(s, p, project, hue, 64.0))
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(spacing::S1_5)
                .child(
                    text(project.title.clone())
                        .w_full()
                        .wrap()
                        .font(text_style::XL)
                        .color(p.text_strong),
                )
                .child(
                    row()
                        .center_y()
                        .gap(spacing::S2)
                        .flex_wrap()
                        .child(text(author).font(text_style::SM).color(p.muted))
                        .child(badge(
                            p,
                            type_label,
                            p.accent_bright,
                            p.accent_soft,
                            p.accent_line,
                        )),
                )
                .child(tags::tags_row(p, lang, project, compatible)),
        )
        .child(footer::footer_action(s, p, project, compatible));
    let description = if project.description.trim().is_empty() {
        i18n::tr(lang, Key::DiscoverDetailNoDescription).to_string()
    } else {
        project.description.trim().to_string()
    };
    card(p)
        .key("discover-detail-hero")
        .w_full()
        .min_w(0.0)
        .clip_rounded(radius::R2XL)
        .child(cover)
        .child(
            col()
                .w_full()
                .min_w(0.0)
                .padding(spacing::S5)
                .gap(spacing::S4)
                .children(gallery::thumbnails(s, p, project, hue))
                .child(header)
                .child(
                    text(description)
                        .w_full()
                        .wrap()
                        .font(text_style::SM.lh(19.0))
                        .color(p.muted),
                )
                .child(stats::stats(s, p, project)),
        )
}
