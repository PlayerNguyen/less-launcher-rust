//! Settings layout helpers shared by card builders.

use less_ui::text_style;
use less_ui::{Palette, card, spacing};
use rune::{El, col, row, text};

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