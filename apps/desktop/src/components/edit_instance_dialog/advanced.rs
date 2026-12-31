//! Collapsible JVM/game argument overrides for the edit-instance dialog.

use less_i18n::{self as i18n, Key, Lang};
use less_ui::text_style;
use less_ui::{
    Icon, Palette, badge, control, form_field, icon, motion, radius, spacing, text_area,
};
use rune::{El, Tx, col, row, text};

use super::super::dialog_layout::DialogLayout;
use crate::state::LessState;

/// Counts whitespace-separated arguments in a text edit buffer.
///
/// # Arguments
///
/// * `edit` - Text edit state whose text is split on whitespace.
///
/// # Returns
///
/// The number of whitespace-delimited argument tokens in the buffer.
///
/// # Examples
///
/// ```rust,ignore
/// let count = arg_count(&draft.jvm_args);
/// ```
fn arg_count(edit: &rune::TextEdit) -> usize {
    edit.text.split_whitespace().count()
}

/// Builds the badge summary row for the advanced section's argument overrides.
///
/// # Arguments
///
/// * `p` - Palette used to theme the badges.
/// * `lang` - Active language used for the default-state label.
/// * `jvm` - Number of JVM argument overrides.
/// * `game` - Number of game argument overrides.
///
/// # Returns
///
/// An `El` row containing a default badge when both counts are zero, otherwise
/// accent badges for each non-zero argument count.
///
/// # Examples
///
/// ```rust,ignore
/// let chips = summary(&palette, lang, 2, 0);
/// ```
fn summary(p: &Palette, lang: Lang, jvm: usize, game: usize) -> El {
    let mut chips = row().center_y().gap(spacing::S1_5).shrink();
    if jvm == 0 && game == 0 {
        return chips.child(badge(
            p,
            i18n::tr(lang, Key::EditInstanceAdvancedDefault),
            p.faint,
            p.field,
            p.line_soft,
        ));
    }
    let chip = |label: String| badge(p, label, p.accent_bright, p.accent_soft, p.accent_line);
    if jvm > 0 {
        chips = chips.child(chip(format!("JVM {jvm}")));
    }
    if game > 0 {
        chips = chips.child(chip(format!("Game {game}")));
    }
    chips
}

/// Renders the collapsible JVM and game argument override section.
///
/// # Arguments
///
/// * `s` - Current launcher state providing the edit draft and expansion state.
/// * `p` - Palette used to theme the section controls.
/// * `lang` - Active language used for labels and placeholders.
/// * `layout` - Dialog layout metrics controlling the field arrangement.
///
/// # Returns
///
/// An `El` section with a toggle header and, when expanded, the JVM and game
/// argument text areas; returns an empty column when there is no edit draft.
///
/// # Examples
///
/// ```rust,ignore
/// let section = advanced(&state, &palette, lang, &layout);
/// ```
pub(super) fn advanced(s: &LessState, p: &Palette, lang: Lang, layout: &DialogLayout) -> El {
    let Some(draft) = &s.instance_edit else {
        return col();
    };
    let open = draft.advanced_open;
    let title = i18n::tr(lang, Key::EditInstanceAdvanced);
    let jvm_label = i18n::tr(lang, Key::FieldJvmArgsOverride);
    let game_label = i18n::tr(lang, Key::FieldGameArgs);
    let jvm = form_field(
        p,
        jvm_label,
        None,
        None,
        text_area(
            p,
            &draft.jvm_args,
            "edit-instance-jvm-args",
            jvm_label,
            i18n::tr(lang, Key::PlaceholderJvmArgsOverride),
            text_style::mono(12.0, 400.0),
            1,
            3,
            |s: &mut LessState| &mut s.instance_edit.as_mut().expect("edit draft").jvm_args,
        ),
    );
    let game = form_field(
        p,
        game_label,
        None,
        None,
        text_area(
            p,
            &draft.game_args,
            "edit-instance-game-args",
            game_label,
            i18n::tr(lang, Key::PlaceholderGameArgs),
            text_style::mono(12.0, 400.0),
            1,
            3,
            |s: &mut LessState| &mut s.instance_edit.as_mut().expect("edit draft").game_args,
        ),
    );
    let fields = if layout.main_inner_width >= 480.0 {
        row()
            .w_full()
            .items_start()
            .gap(spacing::S3)
            .child(col().grow(1.0).min_w(0.0).child(jvm))
            .child(col().grow(1.0).min_w(0.0).child(game))
    } else {
        col().w_full().gap(spacing::S3).child(jvm).child(game)
    };
    let header = row()
        .key("edit-instance-advanced-toggle")
        .role("button")
        .label(title.to_string())
        .focusable(true)
        .w_full()
        .center_y()
        .justify_between()
        .gap(spacing::S3)
        .px(spacing::S3)
        .py(spacing::S2_5)
        .radius(radius::LG)
        .fill(p.field)
        .border(control::BORDER, p.line_soft)
        .hover(p.raised)
        .press(p.raised_2)
        .motion(motion::SNAPPY)
        .on_press(|s: &mut LessState, tx: &mut Tx| {
            s.toggle_edit_advanced();
            s.arm_timers(tx);
        })
        .child(
            row()
                .center_y()
                .gap(spacing::S2)
                .child(icon(
                    if open {
                        Icon::ChevronDown
                    } else {
                        Icon::ChevronRight
                    },
                    14.0,
                    p.muted,
                ))
                .child(
                    text(title)
                        .font(text_style::SM_SEMIBOLD)
                        .color(p.text),
                ),
        )
        .child(summary(
            p,
            lang,
            arg_count(&draft.jvm_args),
            arg_count(&draft.game_args),
        ));
    let mut section = col().w_full().gap(spacing::S3).child(header);
    if open {
        section = section.child(fields);
    }
    section
}
