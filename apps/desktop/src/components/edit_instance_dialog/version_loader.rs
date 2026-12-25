//! Version selector, loader choices and change warning for editing an instance.

mod loader_fields;
mod version_field;

use less_i18n::{self as i18n, Key, Lang};
use less_instance::is_loader_supported;
use less_ui::text_style;
use less_ui::{Icon, Palette, icon, spacing};
use rune::{El, col, row, text};

use crate::state::LessState;

pub(super) fn version_loader_fields(
    s: &LessState,
    p: &Palette,
    lang: Lang,
    overlays: &mut Vec<El>,
) -> El {
    let Some(draft) = &s.instance_edit else {
        return col();
    };
    let mut section = col().w_full().gap(spacing::S2).child(
        row()
            .w_full()
            .items_start()
            .gap(spacing::S3)
            .child(
                col()
                    .grow(1.0)
                    .min_w(0.0)
                    .child(version_field::version_field(s, p, lang, overlays)),
            )
            .child(
                col()
                    .grow(1.0)
                    .min_w(0.0)
                    .child(loader_fields::loader_fields(s, p, lang)),
            ),
    );
    if !is_loader_supported(draft.loader) {
        section = section.child(
            text(i18n::tf(
                lang,
                Key::FieldLoaderCurrentUnsupported,
                &[("loader", i18n::loader_label(lang, draft.loader))],
            ))
            .w_full()
            .wrap()
            .font(text_style::CAPTION)
            .color(p.amber),
        );
    }
    if draft.version_or_loader_changed() {
        section = section.child(
            row()
                .key("edit-instance-warning")
                .w_full()
                .items_start()
                .gap(spacing::S2)
                .child(icon(Icon::Alert, 15.0, p.amber))
                .child(
                    text(i18n::tr(lang, Key::EditInstanceVersionLoaderWarning))
                        .font(text_style::CAPTION)
                        .color(p.amber)
                        .grow(1.0)
                        .min_w(0.0)
                        .wrap(),
                ),
        );
    }
    section
}
