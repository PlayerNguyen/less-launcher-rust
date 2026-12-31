//! Provider rail and compact provider strip for the create-instance wizard.

use less_i18n::{Key, Lang};
use less_instance::available_providers;
use less_ui::{Palette, spacing};
use rune::{El, col, row};

use super::provider_catalog::PLANNED_PROVIDERS;
use super::provider_row::{available_row, caption, coming_row};
use crate::state::LessState;

/// Builds the group of currently available providers with a caption.
///
/// # Arguments
///
/// * `s` - Current launcher state providing the selected provider.
/// * `p` - Theme palette used for caption and row styling.
/// * `lang` - Active language used to localize labels.
/// * `compact` - Whether to render rows in compact strip mode.
///
/// # Returns
///
/// Returns a Rune element containing the available providers group.
///
/// # Examples
///
/// ```rust,ignore
/// let group = available_group(&state, &palette, lang, false);
/// ```
fn available_group(s: &LessState, p: &Palette, lang: Lang, compact: bool) -> El {
    let mut group = col()
        .w_full()
        .gap(spacing::S1)
        .child(caption(p, lang, Key::WizardGroupAvailable));
    for provider in available_providers() {
        group = group.child(available_row(s, p, lang, provider.id(), compact).w_full());
    }
    group
}

/// Builds the group of planned providers with a coming-soon caption.
///
/// # Arguments
///
/// * `p` - Theme palette used for caption and row styling.
/// * `lang` - Active language used to localize labels and badge text.
/// * `compact` - Whether to render rows in compact strip mode.
///
/// # Returns
///
/// Returns a Rune element containing the planned providers group.
///
/// # Examples
///
/// ```rust,ignore
/// let group = coming_group(&palette, lang, false);
/// ```
fn coming_group(p: &Palette, lang: Lang, compact: bool) -> El {
    let mut group = col()
        .w_full()
        .gap(spacing::S1)
        .child(caption(p, lang, Key::WizardGroupComingSoon));
    for planned in PLANNED_PROVIDERS {
        group = group.child(coming_row(p, lang, planned.id, planned.label, compact).w_full());
    }
    group
}

/// Builds the vertical provider rail with available and coming-soon groups.
///
/// # Arguments
///
/// * `s` - Current launcher state providing the selected provider.
/// * `p` - Theme palette used for rail styling.
/// * `lang` - Active language used to localize labels.
///
/// # Returns
///
/// Returns a Rune element rendering the full-height provider rail.
///
/// # Examples
///
/// ```rust,ignore
/// let rail = provider_rail(&state, &palette, lang);
/// ```
pub(super) fn provider_rail(s: &LessState, p: &Palette, lang: Lang) -> El {
    col()
        .w_full()
        .gap(spacing::S5)
        .child(available_group(s, p, lang, false))
        .child(coming_group(p, lang, false))
}

/// Builds the compact provider strip used in narrow dialog layouts.
///
/// # Arguments
///
/// * `s` - Current launcher state providing the selected provider.
/// * `p` - Theme palette used for strip styling.
/// * `lang` - Active language used to localize labels.
/// * `inner_width` - Available inner width used to choose horizontal or stacked coming-soon rows.
///
/// # Returns
///
/// Returns a Rune element rendering the compact provider strip.
///
/// # Examples
///
/// ```rust,ignore
/// let strip = provider_strip(&state, &palette, lang, 420.0);
/// ```
pub(super) fn provider_strip(s: &LessState, p: &Palette, lang: Lang, inner_width: f32) -> El {
    let coming = if inner_width >= 520.0 {
        let mut row = row().w_full().gap(spacing::S2);
        for planned in PLANNED_PROVIDERS {
            row = row.child(
                coming_row(p, lang, planned.id, planned.label, true)
                    .grow(1.0)
                    .min_w(0.0),
            );
        }
        row
    } else {
        let mut group = col().w_full().gap(spacing::S1);
        for planned in PLANNED_PROVIDERS {
            group = group.child(coming_row(p, lang, planned.id, planned.label, true).w_full());
        }
        group
    };
    col()
        .key("wizard-provider-strip")
        .w_full()
        .gap(spacing::S3)
        .child(available_group(s, p, lang, true))
        .child(
            col()
                .w_full()
                .gap(spacing::S1)
                .child(caption(p, lang, Key::WizardGroupComingSoon))
                .child(coming),
        )
}
