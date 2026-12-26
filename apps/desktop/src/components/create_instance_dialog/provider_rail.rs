//! Provider rail and compact provider strip for the create-instance wizard.

use less_i18n::{Key, Lang};
use less_instance::available_providers;
use less_ui::{Palette, spacing};
use rune::{El, col, row};

use super::provider_catalog::PLANNED_PROVIDERS;
use super::provider_row::{available_row, caption, coming_row};
use crate::state::LessState;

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

pub(super) fn provider_rail(s: &LessState, p: &Palette, lang: Lang) -> El {
    col()
        .w_full()
        .gap(spacing::S5)
        .child(available_group(s, p, lang, false))
        .child(coming_group(p, lang, false))
}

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
