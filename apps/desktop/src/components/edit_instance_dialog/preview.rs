//! Live preview panel for the edit-instance dialog.

use less_core::Loader;
use less_i18n::{self as i18n, Key, Lang};
use less_ui::text_style;
use less_ui::{Icon, Palette, control, icon, radius, spacing};
use rune::{El, col, el, row, text};

use super::super::loader_visual::loader_visual;
use super::super::meta_chip::muted_chip;
use crate::state::LessState;

/// Builds the live instance preview content from the current edit draft.
///
/// # Arguments
///
/// * `s` - Current launcher state providing the edit draft.
/// * `p` - Palette used to theme the preview glyph, text and chip.
/// * `lang` - Active language used for loader and provider labels.
///
/// # Returns
///
/// An `El` preview column showing the loader glyph, version, name, RAM chip and
/// optional description, or an empty column when there is no edit draft.
///
/// # Examples
///
/// ```rust,ignore
/// let element = preview(&state, &palette, lang);
/// ```
fn preview(s: &LessState, p: &Palette, lang: Lang) -> El {
    let Some(draft) = &s.instance_edit else {
        return col();
    };
    let (glyph_icon, hue) = loader_visual(draft.loader, p);
    let provider_label = i18n::provider_label(lang, &draft.provider);
    let label = if provider_label == draft.provider {
        i18n::loader_label(lang, draft.loader).to_string()
    } else {
        provider_label
    };
    let version_text = if draft.version.trim().is_empty() {
        "Minecraft —".to_string()
    } else {
        format!("Minecraft {}", draft.version.trim())
    };
    let name = draft.name.text.trim();
    let (name_text, name_color) = if name.is_empty() {
        ("—".to_string(), p.faint)
    } else {
        (name.to_string(), p.text_strong)
    };
    let description = draft.description.text.trim();
    let glyph = if draft.loader == Loader::Vanilla {
        28.0
    } else {
        22.0
    };
    let mut content = col()
        .key("edit-instance-preview")
        .role("group")
        .label(i18n::tr(lang, Key::WizardPreviewLabel))
        .w_full()
        .gap(spacing::S4)
        .child(
            row()
                .w_full()
                .center_y()
                .gap(spacing::S3)
                .child(
                    el().size(spacing::S12, spacing::S12)
                        .radius(radius::XL)
                        .center()
                        .shrink()
                        .fill(hue.alpha(0.14))
                        .border(control::BORDER, hue.alpha(0.28))
                        .child(icon(glyph_icon, glyph, hue)),
                )
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(spacing::PX)
                        .child(
                            text(label)
                                .font(text_style::SM_SEMIBOLD)
                                .color(hue)
                                .truncate(),
                        )
                        .child(
                            text(version_text)
                                .font(text_style::CAPTION)
                                .color(p.faint)
                                .truncate(),
                        ),
                ),
        )
        .child(
            text(name_text)
                .font(text_style::XL)
                .color(name_color)
                .w_full()
                .wrap(),
        )
        .child(muted_chip(
            p,
            Icon::Cpu,
            format!("{} GB", draft.ram_gb),
        ).self_start());
    if !description.is_empty() {
        content = content.child(
            text(description.to_string())
                .w_full()
                .wrap()
                .font(text_style::SM.lh(18.0))
                .color(p.muted),
        );
    }
    content
}

/// Returns the live preview content used in the desktop aside pane.
///
/// # Arguments
///
/// * `s` - Current launcher state providing the edit draft.
/// * `p` - Palette used to theme the preview.
/// * `lang` - Active language used for preview labels.
///
/// # Returns
///
/// An `El` with the live preview content rendered directly inside the aside rail.
///
/// # Examples
///
/// ```rust,ignore
/// let aside = preview_content(&state, &palette, lang);
/// ```
pub(super) fn preview_content(s: &LessState, p: &Palette, lang: Lang) -> El {
    preview(s, p, lang)
}

/// Wraps the live instance preview in a bordered panel for compact layouts.
///
/// # Arguments
///
/// * `s` - Current launcher state providing the edit draft.
/// * `p` - Palette used to theme the panel and preview.
/// * `lang` - Active language used for preview labels.
///
/// # Returns
///
/// An `El` bordered card panel containing the live preview content.
///
/// # Examples
///
/// ```rust,ignore
/// let leading = preview_panel(&state, &palette, lang);
/// ```
pub(super) fn preview_panel(s: &LessState, p: &Palette, lang: Lang) -> El {
    col()
        .w_full()
        .padding(spacing::S4)
        .radius(radius::XL)
        .fill(p.bg)
        .border(control::BORDER, p.line_soft)
        .child(preview(s, p, lang))
}
