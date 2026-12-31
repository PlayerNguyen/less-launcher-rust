//! Live preview card for the create-instance wizard.

use less_i18n::{self as i18n, Key, Lang};
use less_ui::{Icon, Palette, card, control, icon, radius, spacing, text_style};
use rune::{El, col, el, row, text};

use super::super::meta_chip::muted_chip;
use super::provider_catalog::provider_visual;
use crate::state::LessState;

/// Builds the live instance preview card with provider, version, name, and RAM.
///
/// # Arguments
///
/// * `s` - Current launcher state used to derive the wizard preview values.
/// * `p` - Theme palette used for card colors and provider hue.
/// * `lang` - Active language used to localize provider and accessibility labels.
///
/// # Returns
///
/// Returns a Rune element rendering the preview card.
///
/// # Examples
///
/// ```rust,ignore
/// let card = preview_card(&state, &palette, lang);
/// ```
pub(super) fn preview_card(s: &LessState, p: &Palette, lang: Lang) -> El {
    let preview = s.wizard_preview();
    let visual = provider_visual(&preview.provider_id, p);
    let provider_label = i18n::provider_label(lang, &preview.provider_id);
    let version_text = if preview.version.is_empty() {
        "Minecraft —".to_string()
    } else {
        format!("Minecraft {}", preview.version)
    };
    let name_text = if preview.name.is_empty() {
        "—".to_string()
    } else {
        preview.name.clone()
    };
    let name_color = if preview.name.is_empty() {
        p.faint
    } else {
        p.text_strong
    };
    let glyph = if preview.provider_id == "vanilla" {
        26.0
    } else {
        20.0
    };
    card(p)
        .key("wizard-preview-card")
        .role("group")
        .label(i18n::tr(lang, Key::WizardPreviewLabel))
        .w_full()
        .padding(spacing::S3_5)
        .gap(spacing::S3)
        .child(
            row()
                .w_full()
                .center_y()
                .gap(spacing::S3)
                .child(
                    el().size(control::ICON_TILE_LG, control::ICON_TILE_LG)
                        .radius(radius::LG)
                        .center()
                        .shrink()
                        .fill(visual.hue.alpha(0.14))
                        .border(control::BORDER, visual.hue.alpha(0.28))
                        .child(icon(visual.icon, glyph, visual.hue)),
                )
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(spacing::PX)
                        .child(
                            row()
                                .w_full()
                                .center_y()
                                .gap(spacing::S2)
                                .child(
                                    text(provider_label)
                                        .font(text_style::SM_SEMIBOLD)
                                        .color(visual.hue)
                                        .truncate(),
                                )
                                .child(
                                    text(version_text)
                                        .font(text_style::CAPTION)
                                        .color(p.faint)
                                        .truncate(),
                                ),
                        )
                        .child(
                            text(name_text)
                                .font(text_style::LG)
                                .color(name_color)
                                .truncate(),
                        ),
                )
                .child(muted_chip(
                    p,
                    Icon::Cpu,
                    format!("{} GB", preview.ram_gb),
                )),
        )
}
