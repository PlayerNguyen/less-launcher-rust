//! Form fields and text inputs.

use rune::tok::TextStyle;
use rune::{Align, Color, El, col, row, text, text_input};

use crate::{Icon, Palette, control, icon, radius, spacing, text_style};

/// Form field wrapper: label, optional help text, control and optional error.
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

/// Search input with a leading icon and quiet field styling.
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