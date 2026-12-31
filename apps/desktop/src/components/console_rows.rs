//! Virtualized log rows for the Console view.

use std::borrow::Cow;
use std::rc::Rc;

use less_core::LogEntry;
use less_ui::{Palette, spacing, text_style};
use rune::{El, GrowthSpec, col, el, memo, row, text};

use crate::state::LessState;

/// Estimated single-line row height; measured heights replace it once rows mount.
const ROW_HEIGHT: f32 = 18.0;

/// Indices into `s.logs` accepted by the active level filter.
///
/// # Arguments
///
/// * `s` - Current launcher state containing logs and the active log filter.
///
/// # Returns
///
/// Returns a shared vector of indices into `s.logs` whose level passes the filter.
///
/// # Examples
///
/// ```rust,ignore
/// let indices = visible_indices(&state);
/// ```
pub(super) fn visible_indices(s: &LessState) -> Rc<Vec<usize>> {
    Rc::new(
        s.logs
            .iter()
            .enumerate()
            .filter(|(_, entry)| s.log_filter.accepts(entry.level))
            .map(|(index, _)| index)
            .collect(),
    )
}

/// Builds the windowed log list: only rows intersecting the scroll viewport (plus overscan)
/// are generated, keeping large histories responsive.
///
/// # Arguments
///
/// * `s` - Current launcher state providing logs, theme, and log filter metadata.
/// * `indices` - Indices into `s.logs` defining the visible filtered rows.
///
/// # Returns
///
/// Returns a Rune element rendering a virtualized column of log rows.
///
/// # Examples
///
/// ```rust,ignore
/// let indices = visible_indices(&state);
/// let rows = log_rows(&state, indices);
/// ```
pub(super) fn log_rows(s: &LessState, indices: Rc<Vec<usize>>) -> El {
    let count = indices.len();
    let build_indices = indices.clone();
    col()
        .key("console-rows")
        .w_full()
        .padding(spacing::S4)
        .gap(spacing::S1_5)
        .growth(GrowthSpec::default())
        .selection_group(true)
        .virtual_rows(
            count,
            ROW_HEIGHT,
            |_: &LessState, i| Cow::Owned(format!("log-{i}")),
            move |s: &LessState, i| {
                let Some(entry) = build_indices.get(i).and_then(|&index| s.logs.get(index)) else {
                    return row().w_full().key(format!("log-{i}"));
                };
                memo(
                    format!("log-{i}"),
                    (s.log_filter.label(), s.log_epoch, s.theme.code()),
                    || log_row(entry, i, &Palette::for_theme(s.theme)),
                )
            },
        )
        .virtual_rows_version((s.log_filter.label(), s.log_epoch))
        .virtual_rows_append_only()
}

/// Builds one log row displaying timestamp, level, and message.
///
/// # Arguments
///
/// * `entry` - Log entry whose time, level, and message are rendered.
/// * `index` - Row index used to generate stable element keys.
/// * `p` - Theme palette used for log colors and selection highlights.
///
/// # Returns
///
/// Returns a Rune element rendering a single selectable log line.
///
/// # Examples
///
/// ```rust,ignore
/// let row = log_row(&entry, 0, &palette);
/// ```
fn log_row(entry: &LogEntry, index: usize, p: &Palette) -> El {
    let selection_color = p.accent.alpha(0.35);
    row()
        .key(format!("log-{index}"))
        .w_full()
        .items_start()
        .gap(spacing::S2_5)
        .child(
            text(format!("[{}]", entry.time))
                .font(text_style::mono(11.0, 400.0))
                .color(p.dim)
                .shrink()
                .selectable(true)
                .selection_color(selection_color),
        )
        .child(
            el().w(spacing::S11).shrink().child(
                text(entry.level.label())
                    .font(text_style::mono(11.0, 600.0))
                    .color(p.log_color(entry.level))
                    .selectable(true)
                    .selection_color(selection_color),
            ),
        )
        .child(
            text(entry.message.as_str())
                .key(format!("log-message-{index}"))
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .wrap_anywhere()
                .font(text_style::mono(11.5, 400.0).lh(18.0))
                .color(p.text)
                .selectable(true)
                .selection_color(selection_color),
        )
}
