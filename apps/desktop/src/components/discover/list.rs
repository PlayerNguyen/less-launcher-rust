//! Compact list layout for Discovery resources.

use less_discovery::ResourceProject;
use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{Palette, card, motion, radius, spacing};
use rune::{El, Tx, col, el, row, text};

use super::{footer, meta, tags, visual};
use crate::state::LessState;

/// Renders Discovery results as compact list rows.
/// # Arguments
/// * `s` - Current launcher state.
/// * `p` - Palette used to theme the output.
/// # Returns
/// A column element containing one row per resource.
/// # Examples
/// ```rust,ignore
/// let _ = list(s, p);
/// ```
pub(super) fn list(s: &LessState, p: &Palette) -> El {
    let rows: Vec<El> = s
        .discovery_results
        .iter()
        .map(|project| list_row(s, p, project))
        .collect();
    col()
        .key("discover-list")
        .w_full()
        .gap(spacing::S2)
        .children(rows)
}

/// Renders one compact row for a resource project.
/// # Arguments
/// * `s` - Current launcher state.
/// * `p` - Palette used to theme the output.
/// * `project` - Resource project being rendered.
/// # Returns
/// A list row card element with cover, metadata and install action.
/// # Examples
/// ```rust,ignore
/// let _ = list_row(s, p, project);
/// ```
fn list_row(s: &LessState, p: &Palette, project: &ResourceProject) -> El {
    let (lang, compatible, hue) = meta::card_context(s, p, project);
    let cover = el()
        .w(148.0)
        .h(84.0)
        .shrink()
        .clip_rounded(radius::LG)
        .child(visual::cover(s, p, project, hue, 84.0));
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
        .hover(p.card_hover)
        .motion(motion::SNAPPY)
        .on_press(move |s: &mut LessState, tx: &mut Tx| {
            s.open_discovery_detail(&detail_project, tx);
        })
        .padding(spacing::S3)
        .child(
            row()
                .w_full()
                .center_y()
                .gap(spacing::S3)
                .child(cover)
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(spacing::S1_5)
                        .child(meta::header(s, p, project, lang, hue, 28.0))
                        .child(
                            text(project.description.clone())
                                .w_full()
                                .wrap()
                                .max_lines(2)
                                .font(text_style::SM.lh(17.0))
                                .color(p.muted),
                        )
                        .child(tags::tags_row(p, lang, project, compatible)),
                )
                .child(
                    col()
                        .items_end()
                        .gap(spacing::S2)
                        .child(meta::stats_column(p, lang, project))
                        .child(footer::footer_action(s, p, project, compatible)),
                ),
        )
}
