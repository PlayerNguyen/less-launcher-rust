//! Form fields and text inputs.

use rune::tok::TextStyle;
use rune::{Align, Color, El, auto_grow, col, row, text, text_input};

use crate::{Icon, Palette, control, icon, radius, spacing, text_style};

/// Form field wrapper: label, optional help text, control and optional error.
///
/// # Arguments
///
/// * `p` - Theme palette used for label/help/error colors.
/// * `label` - Field label shown above the control.
/// * `help` - Optional helper text shown under the control.
/// * `error` - Optional validation error shown instead of/below help.
/// * `control` - Input element rendered between label and help text.
///
/// # Returns
///
/// A vertical Rune column containing the wrapped form field.
///
/// # Examples
///
/// ```rust,ignore
/// let el = form_field(&palette, "Name", Some("Shown in-game"), None, input);
/// ```
pub fn form_field(
    p: &Palette,
    label: &str,
    help: Option<&str>,
    error: Option<&str>,
    control: El,
) -> El {
    let mut field = col()
        .w_full()
        .gap(spacing::S1_5)
        .child(text(label).font(text_style::SM_MED).color(p.text))
        .child(control);
    if let Some(help) = help {
        field = field.child(text(help).font(text_style::CAPTION).color(p.faint));
    }
    if let Some(error) = error {
        field = field.child(text(error).font(text_style::SM_MED).color(p.red_soft));
    }
    field
}

/// Shared single-line input with tokenized box metrics.
///
/// # Arguments
///
/// * `p` - Theme palette used for field colors and borders.
/// * `edit` - Current `TextEdit` state rendered by the input.
/// * `key` - Stable element key.
/// * `label` - Accessibility label for the input.
/// * `placeholder` - Placeholder copy shown when empty.
/// * `style` - Typography preset for the input text.
/// * `lens` - Callback returning a mutable reference to the bound `TextEdit`.
///
/// # Returns
///
/// A single-line styled Rune text input element.
///
/// # Examples
///
/// ```rust,ignore
/// let el = text_field(&palette, &state.name, "name", "Profile name", "New profile", text_style::INPUT, |s: &mut State| &mut s.name);
/// ```
pub fn text_field<S: 'static>(
    p: &Palette,
    edit: &rune::TextEdit,
    key: impl Into<String>,
    label: impl Into<String>,
    placeholder: &str,
    style: TextStyle,
    lens: impl for<'a> Fn(&'a mut S) -> &'a mut rune::TextEdit + 'static,
) -> El {
    text_input(edit, style)
        .key(key.into())
        .label(label)
        .placeholder(placeholder, p.faint)
        .color(p.text)
        .grow(1.0)
        .shrink()
        .h(control::FIELD)
        .px(spacing::S3)
        .radius(radius::LG)
        .fill(p.field)
        .border(control::BORDER, p.line)
        .focus_border(p.accent_bright)
        .align_y(Align::Center)
        .on_edit(lens)
}

/// Shared wrapped multi-line input that grows between `min_lines` and `max_lines`.
///
/// # Arguments
///
/// * `p` - Theme palette used for field colors and borders.
/// * `edit` - Current `TextEdit` state rendered by the input.
/// * `key` - Stable element key.
/// * `label` - Accessibility label for the input.
/// * `placeholder` - Placeholder copy shown when empty.
/// * `style` - Typography preset for the input text.
/// * `min_lines` - Minimum visible line count before scrolling.
/// * `max_lines` - Maximum line count before scrolling.
/// * `lens` - Callback returning a mutable reference to the bound `TextEdit`.
///
/// # Returns
///
/// An auto-growing multi-line Rune text input element.
///
/// # Examples
///
/// ```rust,ignore
/// let el = text_area(&palette, &state.notes, "notes", "Notes", "Optional notes", text_style::INPUT, 2, 6, |s: &mut State| &mut s.notes);
/// ```
pub fn text_area<S: 'static>(
    p: &Palette,
    edit: &rune::TextEdit,
    key: impl Into<String>,
    label: impl Into<String>,
    placeholder: &str,
    style: TextStyle,
    min_lines: usize,
    max_lines: usize,
    lens: impl for<'a> Fn(&'a mut S) -> &'a mut rune::TextEdit + 'static,
) -> El {
    let field = text_input(edit, style)
        .key(key.into())
        .label(label)
        .placeholder(placeholder, p.faint)
        .color(p.text)
        .w_full()
        .px(spacing::S3)
        .py(spacing::S2_5)
        .radius(radius::LG)
        .fill(p.field)
        .border(control::BORDER, p.line)
        .focus_border(p.accent_bright)
        .on_edit(lens);
    auto_grow(field, min_lines, max_lines)
}

/// Search input with a leading icon and quiet field styling.
///
/// # Arguments
///
/// * `p` - Theme palette used for field colors, borders and icon tint.
/// * `edit` - Current `TextEdit` state rendered by the search input.
/// * `key` - Stable element key.
/// * `label` - Accessibility label for the search input.
/// * `placeholder` - Placeholder copy shown when empty.
/// * `width` - Fixed outer width in logical pixels.
/// * `lens` - Callback returning a mutable reference to the bound `TextEdit`.
///
/// # Returns
///
/// A row element combining the search icon and borderless inner input.
///
/// # Examples
///
/// ```rust,ignore
/// let el = search_field(&palette, &state.query, "search", "Search", "Find instances", 260.0, |s: &mut State| &mut s.query);
/// ```
pub fn search_field<S: 'static>(
    p: &Palette,
    edit: &rune::TextEdit,
    key: impl Into<String>,
    label: impl Into<String>,
    placeholder: &str,
    width: f32,
    lens: impl for<'a> Fn(&'a mut S) -> &'a mut rune::TextEdit + 'static,
) -> El {
    let key = key.into();
    row()
        .w(width)
        .h(control::SEARCH)
        .px(spacing::S2_5)
        .gap(spacing::S2)
        .center_y()
        .radius(radius::LG)
        .fill(p.field)
        .border(control::BORDER, p.line)
        .child(icon(Icon::Search, 14.0, p.faint))
        .child(
            text_input(edit, text_style::SM)
                .key(key)
                .label(label)
                .placeholder(placeholder, p.faint)
                .color(p.text)
                .grow(1.0)
                .shrink()
                .h(control::SEARCH - spacing::S0_5)
                .px(spacing::S0)
                .fill(Color::TRANSPARENT)
                .border(0.0, Color::TRANSPARENT)
                .align_y(Align::Center)
                .on_edit(lens),
        )
}