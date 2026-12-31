//! Shared responsive modal shell and two-pane body layout.

use less_ui::{Palette, control, modal_backdrop, modal_surface, radius, spacing};
use rune::{El, ScrollSpec, col, row};

use super::dialog_layout::DialogLayout;
use crate::state::LessState;

/// Element keys for the scaffold of a two-pane modal.
#[derive(Clone)]
pub(crate) struct PaneKeys {
    pub body: String,
    pub aside: String,
    pub aside_scroll: String,
    pub main: String,
    pub main_scroll: String,
}

impl PaneKeys {
    /// Creates element keys for a two-pane modal scaffold from the given prefixes.
    ///
    /// # Arguments
    ///
    /// * `prefix` - Base prefix shared by the modal body and main pane keys.
    /// * `aside` - Name segment used to build the aside pane key.
    /// * `aside_scroll` - Name segment used to build the aside scroll container key.
    ///
    /// # Returns
    ///
    /// A `PaneKeys` value holding the derived body, aside, aside-scroll, main and
    /// main-scroll element key strings.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let keys = PaneKeys::new("edit-instance", "aside", "aside-scroll");
    /// assert_eq!(keys.body, "edit-instance-body");
    /// ```
    pub(crate) fn new(prefix: &str, aside: &str, aside_scroll: &str) -> Self {
        Self {
            body: format!("{prefix}-body"),
            aside: format!("{prefix}-{aside}"),
            aside_scroll: format!("{prefix}-{aside_scroll}"),
            main: format!("{prefix}-main"),
            main_scroll: format!("{prefix}-main-scroll"),
        }
    }
}

/// Modal panel wrapped in the shared backdrop and modal behavior.
///
/// # Arguments
///
/// * `p` - Palette used to theme the modal surface and backdrop.
/// * `key` - Stable static element key for the modal surface.
/// * `title` - Accessible dialog label applied to the modal surface.
/// * `layout` - Dialog layout metrics providing width and maximum height.
/// * `header` - Element rendered at the top of the modal panel.
/// * `body` - Element rendered in the middle of the modal panel.
/// * `footer` - Element rendered at the bottom of the modal panel.
///
/// # Returns
///
/// An `El` representing the modal panel wrapped in the shared backdrop, with escape
/// and outside-click dismissal closing the dialog.
///
/// # Examples
///
/// ```rust,ignore
/// let dialog = modal_shell(
///     p,
///     "dialog-edit-instance",
///     "Edit instance",
///     &layout,
///     header,
///     body,
///     footer,
/// );
/// ```
pub(crate) fn modal_shell(
    p: &Palette,
    key: &'static str,
    title: &str,
    layout: &DialogLayout,
    header: El,
    body: El,
    footer: El,
) -> El {
    let panel = modal_surface(p, key, layout.width)
        .role("dialog")
        .label(title.to_string())
        .modal(true, |s: &mut LessState| s.close_dialog())
        .max_h(layout.max_height)
        .clip_rounded(radius::R2XL)
        .child(header)
        .child(body)
        .child(footer);
    modal_backdrop(p, panel)
}

/// Bounded scroll column sized to the dialog body.
///
/// # Arguments
///
/// * `key` - Element key converted into a string for the scroll column.
/// * `layout` - Dialog layout metrics providing the body maximum height.
/// * `pad_x` - Horizontal padding applied to the column.
/// * `pad_y` - Vertical padding applied to the column.
/// * `gap` - Gap between child elements in the column.
/// * `children` - Child elements placed inside the scrolling column.
///
/// # Returns
///
/// An `El` column with full width, bounded height and vertical scrolling enabled.
///
/// # Examples
///
/// ```rust,ignore
/// let scroll = pane_scroll(
///     "edit-instance-body",
///     &layout,
///     layout.main_pad,
///     spacing::S4,
///     spacing::S4,
///     fields,
/// );
/// ```
pub(crate) fn pane_scroll(
    key: impl Into<String>,
    layout: &DialogLayout,
    pad_x: f32,
    pad_y: f32,
    gap: f32,
    children: Vec<El>,
) -> El {
    col()
        .key(key.into())
        .w_full()
        .max_h(layout.body_max_height)
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .px(pad_x)
        .py(pad_y)
        .gap(gap)
        .children(children)
}

/// Responsive two-pane body that collapses to a single scrolling column.
///
/// # Arguments
///
/// * `p` - Palette used for the aside background and border colors.
/// * `layout` - Dialog layout metrics controlling compact mode, widths and padding.
/// * `keys` - Element keys used for the body, aside and main containers.
/// * `compact_leading` - Element rendered before the fields in compact mode.
/// * `aside_content` - Element rendered inside the aside rail in wide mode.
/// * `aside_py` - Vertical padding applied to the aside scroll column.
/// * `fields` - Form fields rendered in the main scrolling column.
///
/// # Returns
///
/// An `El` containing either a single scrolling column in compact mode or a bordered
/// aside rail beside a main scrolling column in wide mode.
///
/// # Examples
///
/// ```rust,ignore
/// let body = two_pane_body(
///     p,
///     layout,
///     keys,
///     preview_panel,
///     preview_content,
///     spacing::S5,
///     fields,
/// );
/// ```
pub(crate) fn two_pane_body(
    p: &Palette,
    layout: &DialogLayout,
    keys: PaneKeys,
    compact_leading: El,
    aside_content: El,
    aside_py: f32,
    fields: Vec<El>,
) -> El {
    if layout.compact {
        let mut children = vec![compact_leading];
        children.extend(fields);
        return pane_scroll(
            keys.body,
            layout,
            layout.main_pad,
            spacing::S4,
            spacing::S4,
            children,
        );
    }
    let aside = col()
        .key(keys.aside)
        .w(layout.rail_width)
        .shrink()
        .min_h(0.0)
        .fill(p.bg)
        .border_sides(
            [spacing::S0, spacing::S0, spacing::S0, control::BORDER],
            p.line_soft,
        )
        .child(pane_scroll(
            keys.aside_scroll,
            layout,
            layout.rail_pad,
            aside_py,
            spacing::S4,
            vec![aside_content],
        ));
    let main = col()
        .key(keys.main)
        .grow(1.0)
        .min_w(0.0)
        .min_h(0.0)
        .child(pane_scroll(
            keys.main_scroll,
            layout,
            layout.main_pad,
            spacing::S5,
            spacing::S5,
            fields,
        ));
    row()
        .key(keys.body)
        .w_full()
        .items_stretch()
        .min_h(0.0)
        .child(aside)
        .child(main)
}
