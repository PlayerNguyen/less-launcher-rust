//! Settings layout helpers shared by card builders.

use less_ui::text_style;
use less_ui::{Palette, card, spacing};
use rune::{El, col, row, text};

/// Builds a horizontal settings card with a title/subtitle block and a trailing control.
///
/// # Arguments
///
/// * `p` - Resolved color palette for the active theme.
/// * `key` - Stable element key used for diffing and lookups.
/// * `title` - Card title text.
/// * `subtitle` - Supporting hint text shown under the title.
/// * `control` - Control element rendered on the right side of the card.
///
/// # Returns
///
/// A full-width card element containing the text column and the control.
///
/// # Examples
///
/// ```rust,ignore
/// let card = setting_card(&p, "settings-theme", "Theme", "Pick a theme", control);
/// ```
pub(super) fn setting_card(
    p: &Palette,
    key: &'static str,
    title: &str,
    subtitle: &str,
    control: El,
) -> El {
    card(p).key(key).w_full().child(
        row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(spacing::S4)
            .px(spacing::S4)
            .py(spacing::S4)
            .child(
                col()
                    .gap(spacing::S1)
                    .grow(1.0)
                    .min_w(0.0)
                    .child(
                        text(title.to_string())
                            .font(text_style::BASE_SEMIBOLD)
                            .color(p.text_strong),
                    )
                    .child(
                        text(subtitle.to_string())
                            .font(text_style::SM)
                            .color(p.muted),
                    ),
            )
            .child(control),
    )
}

/// Builds a labeled group section with a muted heading above its content.
///
/// # Arguments
///
/// * `p` - Resolved color palette for the active theme.
/// * `title` - Group heading text.
/// * `content` - Content element placed below the heading.
///
/// # Returns
///
/// A full-width column element containing the heading and content.
///
/// # Examples
///
/// ```rust,ignore
/// let section = group(&p, "Updates", content);
/// ```
pub(super) fn group(p: &Palette, title: &str, content: El) -> El {
    col()
        .w_full()
        .gap(spacing::S2)
        .child(
            text(title)
                .font(text_style::SM_MED)
                .color(p.muted)
                .pl(spacing::S0_5),
        )
        .child(content)
}

/// Builds the title and hint text column shared by stacked settings cards.
///
/// # Arguments
///
/// * `p` - Resolved color palette for the active theme.
/// * `title` - Card heading text.
/// * `hint` - Supporting description shown under the heading.
///
/// # Returns
///
/// A column element containing the styled title and hint texts.
///
/// # Examples
///
/// ```rust,ignore
/// let heading = card_heading(&p, "Memory", "Allocated to the game");
/// ```
pub(super) fn card_heading(p: &Palette, title: &str, hint: &str) -> El {
    col()
        .gap(spacing::S1)
        .child(
            text(title.to_string())
                .font(text_style::BASE_SEMIBOLD)
                .color(p.text_strong),
        )
        .child(
            text(hint.to_string())
                .font(text_style::SM)
                .color(p.muted),
        )
}

/// Builds a vertical settings card with a heading and a control stacked below it.
///
/// # Arguments
///
/// * `p` - Resolved color palette for the active theme.
/// * `key` - Stable element key used for diffing and lookups.
/// * `title` - Card heading text.
/// * `hint` - Supporting description shown under the heading.
/// * `control` - Control element rendered below the heading.
///
/// # Returns
///
/// A full-width card element containing the heading and control in a padded column.
///
/// # Examples
///
/// ```rust,ignore
/// let card = stacked_card(&p, "settings-ram", "Memory", "Allocated RAM", slider);
/// ```
pub(super) fn stacked_card(
    p: &Palette,
    key: &'static str,
    title: &str,
    hint: &str,
    control: El,
) -> El {
    card(p).key(key).w_full().child(
        col()
            .w_full()
            .px(spacing::S4)
            .py(spacing::S4)
            .gap(spacing::S2_5)
            .child(card_heading(p, title, hint))
            .child(control),
    )
}
/// Builds a labeled pixel-dimension text field with a trailing "px" unit label.
///
/// # Arguments
///
/// * `p` - Resolved color palette for the active theme.
/// * `edit` - Current text edit state for the field.
/// * `key` - Stable element key used for diffing and lookups.
/// * `label` - Field label and accessibility label.
/// * `placeholder` - Placeholder text shown when the field is empty.
/// * `lens` - Lens function selecting the matching text edit field on the state.
///
/// # Returns
///
/// A column element containing the label and a bordered input row with the "px" suffix.
///
/// # Examples
///
/// ```rust,ignore
/// let field = res_field::<LessState>(&p, &state.width, "width", "Width", "1280", |s| &mut s.width);
/// ```
pub(super) fn res_field<S: 'static>(
    p: &Palette,
    edit: &rune::TextEdit,
    key: &'static str,
    label: &str,
    placeholder: &str,
    lens: for<'a> fn(&'a mut S) -> &'a mut rune::TextEdit,
) -> El {
    col()
        .gap(spacing::S1)
        .child(text(label).font(text_style::CAPTION).color(p.muted))
        .child(
            row()
                .center_y()
                .gap(spacing::S1_5)
                .child(
                    less_ui::text_field(
                        p,
                        edit,
                        key,
                        label,
                        placeholder,
                        text_style::mono(12.5, 500.0),
                        lens,
                    )
                    .w(148.0),
                )
                .child(text("px").font(text_style::CAPTION).color(p.faint)),
        )
}