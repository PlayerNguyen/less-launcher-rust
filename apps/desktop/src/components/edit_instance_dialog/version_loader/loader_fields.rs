//! Mod-loader cards for the edit-instance dialog.

use less_i18n::{self as i18n, Key, Lang};
use less_instance::available_loaders;
use less_ui::text_style;
use less_ui::{Icon, Palette, control, icon, motion, radius, spacing};
use rune::{El, Tx, col, el, row, text};

use crate::components::loader_visual::loader_visual;
use crate::components::read_only_row::read_only_row;
use crate::components::selectable_title::selectable_title;
use crate::state::LessState;

fn loader_tile(p: &Palette, loader: less_core::Loader, dimmed: bool) -> El {
    let (glyph, hue) = loader_visual(loader, p);
    let hue = if dimmed { hue.alpha(0.55) } else { hue };
    el().size(24.0, 24.0)
        .radius(radius::MD)
        .center()
        .shrink()
        .fill(hue.alpha(if dimmed { 0.07 } else { 0.14 }))
        .child(icon(glyph, 15.0, hue))
}

fn current_unsupported_row(s: &LessState, p: &Palette, lang: Lang) -> Option<El> {
    let draft = s.instance_edit.as_ref()?;
    if available_loaders().contains(&draft.loader) {
        return None;
    }
    let loader_label = i18n::loader_label(lang, draft.loader);
    Some(
        read_only_row("edit-instance-loader-current", p)
            .child(loader_tile(p, draft.loader, true))
            .child(
                text(i18n::tf(
                    lang,
                    Key::FieldLoaderCurrentUnsupported,
                    &[("loader", loader_label)],
                ))
                .font(text_style::SM)
                .color(p.muted)
                .grow(1.0)
                .min_w(0.0)
                .truncate(),
            ),
    )
}

pub(super) fn loader_fields(s: &LessState, p: &Palette, lang: Lang) -> El {
    let Some(draft) = &s.instance_edit else {
        return col();
    };
    let mut controls = col().w_full().gap(spacing::S2);
    if let Some(current) = current_unsupported_row(s, p, lang) {
        controls = controls.child(current);
    }
    let mut cards = row().w_full().gap(spacing::S2);
    for &loader in available_loaders() {
        let label = i18n::loader_label(lang, loader);
        let selected = draft.loader == loader;
        let key = format!("edit-instance-loader-{}", loader.label().to_ascii_lowercase());
        cards = cards.child(
            row()
                .key(key)
                .role("button")
                .label(label)
                .focusable(true)
                .grow(1.0)
                .min_w(0.0)
                .h(control::FIELD)
                .px(spacing::S3)
                .center_y()
                .gap(spacing::S2)
                .radius(radius::LG)
                .fill(if selected {
                    p.accent.alpha(0.18)
                } else {
                    p.field
                })
                .border(
                    control::BORDER,
                    if selected { p.accent_line } else { p.line },
                )
                .hover(p.raised)
                .press(p.raised_2)
                .motion(motion::SNAPPY)
                .on_press(move |s: &mut LessState, tx: &mut Tx| {
                    s.set_edit_loader(loader);
                    s.arm_timers(tx);
                })
                .child(loader_tile(p, loader, false))
                .child(selectable_title(p, label.to_string(), selected))
                .children(selected.then(|| icon(Icon::Check, 14.0, p.accent_bright))),
        );
    }
    let label = i18n::tr(lang, Key::FieldModLoader);
    col()
        .w_full()
        .gap(spacing::S1_5)
        .child(text(label).font(text_style::SM_MED).color(p.text))
        .child(controls.child(cards))
}
