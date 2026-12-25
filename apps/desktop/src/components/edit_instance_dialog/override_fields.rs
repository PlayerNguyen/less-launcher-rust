//! Per-instance JVM and game argument override fields.

use less_i18n::{self as i18n, Key, Lang};
use less_ui::text_style;
use less_ui::{Palette, form_field, spacing, text_area};
use rune::{El, col, row};

use crate::state::LessState;

pub(super) fn override_fields(s: &LessState, p: &Palette, lang: Lang) -> El {
    let Some(draft) = &s.instance_edit else {
        return col();
    };
    let jvm_args = form_field(
        p,
        i18n::tr(lang, Key::FieldJvmArgsOverride),
        None,
        None,
        text_area(
            p,
            &draft.jvm_args,
            "edit-instance-jvm-args",
            i18n::tr(lang, Key::FieldJvmArgsOverride),
            i18n::tr(lang, Key::PlaceholderJvmArgsOverride),
            text_style::mono(12.0, 400.0),
            1,
            3,
            |s: &mut LessState| &mut s.instance_edit.as_mut().expect("edit draft").jvm_args,
        ),
    );
    let game_args = form_field(
        p,
        i18n::tr(lang, Key::FieldGameArgs),
        None,
        None,
        text_area(
            p,
            &draft.game_args,
            "edit-instance-game-args",
            i18n::tr(lang, Key::FieldGameArgs),
            i18n::tr(lang, Key::PlaceholderGameArgs),
            text_style::mono(12.0, 400.0),
            1,
            3,
            |s: &mut LessState| &mut s.instance_edit.as_mut().expect("edit draft").game_args,
        ),
    );
    row()
        .w_full()
        .items_start()
        .gap(spacing::S3)
        .child(col().grow(1.0).min_w(0.0).child(jvm_args))
        .child(col().grow(1.0).min_w(0.0).child(game_args))
}
