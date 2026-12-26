//! Reusable provider rows for the rail and compact strip.

use less_i18n::{self as i18n, Key, Lang};
use less_ui::{Icon, Palette, badge, control, icon, motion, radius, spacing, text_style};
use rune::{Color, El, Tx, el, row, text};

use super::super::selectable_title::selectable_title;
use super::provider_catalog::provider_visual;
use crate::state::LessState;

fn tile(p: &Palette, id: &str, size: f32, glyph: f32, dimmed: bool) -> El {
    let visual = provider_visual(id, p);
    let hue = if dimmed {
        visual.hue.alpha(0.55)
    } else {
        visual.hue
    };
    el().size(size, size)
        .radius(radius::LG)
        .center()
        .shrink()
        .fill(hue.alpha(if dimmed { 0.07 } else { 0.14 }))
        .border(
            control::BORDER,
            hue.alpha(if dimmed { 0.16 } else { 0.28 }),
        )
        .child(icon(visual.icon, glyph, hue))
}

pub(super) fn caption(p: &Palette, lang: Lang, key: Key) -> El {
    text(i18n::tr(lang, key))
        .font(text_style::CAPTION)
        .color(p.faint)
}

pub(super) fn available_row(
    s: &LessState,
    p: &Palette,
    lang: Lang,
    id: &str,
    compact: bool,
) -> El {
    let label = i18n::provider_label(lang, id);
    let selected = s.wizard_provider == id;
    let id_owned = id.to_string();
    let tile_size = if compact {
        control::ICON_TILE_SM
    } else {
        control::ICON_TILE
    };
    let glyph = if compact { 16.0 } else { 20.0 };
    row()
        .key(format!("wizard-provider-{id}"))
        .role("button")
        .label(label.clone())
        .focusable(true)
        .center_y()
        .gap(spacing::S2_5)
        .px(spacing::S3)
        .py(if compact { spacing::S1_5 } else { spacing::S2_5 })
        .radius(radius::LG)
        .fill(if selected {
            p.accent.alpha(0.18)
        } else {
            Color::TRANSPARENT
        })
        .border(
            control::BORDER,
            if selected {
                p.accent_line
            } else {
                Color::TRANSPARENT
            },
        )
        .hover(p.card_hover)
        .press(p.raised_2)
        .motion(motion::SNAPPY)
        .on_press(move |s: &mut LessState, tx: &mut Tx| {
            if s.wizard_provider != id_owned {
                s.select_wizard_provider(&id_owned);
            }
            s.arm_timers(tx);
        })
        .child(tile(p, id, tile_size, glyph, false))
        .child(selectable_title(p, label, selected))
        .children(selected.then(|| icon(Icon::Check, 14.0, p.accent_bright)))
}

pub(super) fn coming_row(
    p: &Palette,
    lang: Lang,
    id: &str,
    label_key: Key,
    compact: bool,
) -> El {
    let label = i18n::tr(lang, label_key).to_string();
    let coming = i18n::tr(lang, Key::WizardComingSoonBadge);
    let tile_size = if compact { 24.0 } else { 30.0 };
    row()
        .key(format!("wizard-provider-{id}"))
        .role("button")
        .label(format!("{label} — {coming}"))
        .disabled(true)
        .center_y()
        .gap(spacing::S2)
        .px(spacing::S2_5)
        .py(if compact { spacing::S1_5 } else { spacing::S2 })
        .radius(radius::LG)
        .child(tile(p, id, tile_size, 15.0, true))
        .child(
            text(label)
                .font(text_style::SM_MED)
                .color(p.muted)
                .grow(1.0)
                .min_w(0.0)
                .truncate(),
        )
        .child(badge(p, coming, p.faint, p.raised, p.line_soft))
}
