//! Resource cards with cover art, icon, provider metadata and loader compatibility pills.

use less_discovery::ResourceProject;
use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{Palette, card, control, motion, radius, spacing};
use rune::{El, Tx, col, row, text};

use super::{footer, meta, tags, visual};
use crate::state::LessState;

/// Renders one grid card for a discovered resource project.
/// # Arguments
/// * `s` - Current launcher state.
/// * `p` - Palette used to theme the output.
/// * `project` - Resource project being rendered.
/// # Returns
/// A complete card element with cover, icon, metadata and install action.
/// # Examples
/// ```rust,ignore
/// let _ = resource_card(s, p, project);
/// ```
pub(super) fn resource_card(s: &LessState, p: &Palette, project: &ResourceProject) -> El {
    let (lang, compatible, hue) = meta::card_context(s, p, project);
    let header = meta::header(s, p, project, lang, hue, 38.0);
    let detail_project = project.clone();
    card(p)
        .key(format!("resource-{}", project.id))
        .role("button")
        .label(i18n::tf(
            lang,
            Key::DiscoverOpenDetail,
            &[("name", &project.title)],
        ))
        .focusable(true)
        .w_full()
        .h_full()
        .min_h(304.0)
        .hover(p.card_hover)
        .motion(motion::SNAPPY)
        .on_press(move |s: &mut LessState, tx: &mut Tx| {
            s.open_discovery_detail(&detail_project, tx);
        })
        .child(
            visual::cover(s, p, project, hue, 104.0)
                .corners([radius::R2XL, radius::R2XL, 0.0, 0.0])
                .clip_corners([radius::R2XL, radius::R2XL, 0.0, 0.0]),
        )
        .child(
            col()
                .w_full()
                .grow(1.0)
                .padding(spacing::S4)
                .gap(spacing::S3)
                .justify_between()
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
                    col()
                        .w_full()
                        .gap(spacing::S2)
                        .pt(spacing::S3)
                        .border_sides([control::BORDER, 0.0, 0.0, 0.0], p.line_soft)
                        .child(meta::updated(p, lang, project).w_full().truncate())
                        .child(
                            row()
                                .w_full()
                                .center_y()
                                .justify_between()
                                .gap(spacing::S2)
                                .child(meta::compact_stats(p, lang, project))
                                .child(footer::footer_action(s, p, project, compatible)),
                        ),
                ),
        )
}
