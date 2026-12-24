//! Discover view: searchable, filterable modpack catalogue with mock installs.

use less_core::ModpackFilter;
use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{ButtonKind, ButtonSize, Icon, Palette, icon};
use rune::{Color, El, TextStyle, Tx, col, el, row, text};

use crate::state::LessState;
use crate::views::{grid_rows, search_field};
use crate::widgets::{action_button, placeholder_text, section_header};

pub fn view(s: &LessState, p: &Palette) -> El {
    let lang = s.lang;
    let filtered = s.filtered_modpacks();
    let body: El = if filtered.is_empty() {
        placeholder_text(p, i18n::tr(lang, Key::DiscoverEmpty))
    } else {
        let cells = grid_rows(&filtered, 3, 16.0, |_, item| {
            let (idx, pack) = *item;
            modpack_card(s, p, idx, pack)
        });
        col().w_full().gap(16.0).children(cells)
    };

    let mut segmented = row()
        .padding(3.0)
        .gap(2.0)
        .radius(10.0)
        .fill(p.field)
        .border(1.0, p.line);
    for filter in ModpackFilter::ALL {
        let active = s.modpack_filter == filter;
        let filter_label = i18n::modpack_filter_label(lang, filter);
        segmented = segmented.child(
            el()
                .key(format!("filter-{}", filter_label))
                .role("button")
                .label(filter_label)
                .focusable(true)
                .px(12.0)
                .py(6.0)
                .radius(7.0)
                .fill(if active { p.raised } else { Color::TRANSPARENT })
                .hover(p.raised)
                .on_press(move |s: &mut LessState, tx: &mut Tx| {
                    s.modpack_filter = filter;
                    s.arm_timers(tx);
                })
                .child(
                    text(filter_label)
                        .font(text_style::SMALL_MED)
                        .color(if active { p.text_strong } else { p.muted })
                        .a11y_hidden(),
                ),
        );
    }

    col()
        .key("view-discover")
        .w_full()
        .gap(18.0)
        .child(
            row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(16.0)
                .child(section_header(
                    p,
                    i18n::tr(lang, Key::DiscoverTitle),
                    i18n::tr(lang, Key::DiscoverSubtitle),
                ))
                .child(search_field(
                    p,
                    &s.modpack_query,
                    "modpack-search",
                    i18n::tr(lang, Key::DiscoverSearchLabel),
                    i18n::tr(lang, Key::DiscoverSearchPlaceholder),
                    270.0,
                    |s: &mut LessState| &mut s.modpack_query,
                )),
        )
        .child(row().w_full().child(segmented))
        .child(body)
}

fn modpack_card(s: &LessState, p: &Palette, idx: usize, pack: &less_core::Modpack) -> El {
    let lang = s.lang;
    let hue = p.loader_color(pack.loader);
    let installed = s.installed(&pack.name);
    let footer_button: El = if installed {
        row()
            .px(10.0)
            .h(30.0)
            .center_y()
            .gap(6.0)
            .radius(8.0)
            .fill(p.accent_soft)
            .border(1.0, p.accent_line)
            .child(icon(Icon::Check, 13.0, p.accent_bright))
            .child(text(i18n::tr(lang, Key::DiscoverInstalled)).font(text_style::SMALL_SEMIBOLD).color(p.accent_bright))
    } else {
        action_button(
            p,
            format!("install-{}", pack.name),
            i18n::tr(lang, Key::DiscoverInstall),
            None,
            ButtonKind::Secondary,
            ButtonSize::Small,
            move |s: &mut LessState, tx: &mut Tx| s.install_modpack(idx, tx),
        )
    };

    col()
        .key(format!("modpack-{}", pack.name))
        .w_full()
        .min_h(182.0)
        .padding(16.0)
        .gap(8.0)
        .justify_between()
        .radius(14.0)
        .fill(p.card)
        .border(1.0, p.line_soft)
        .hover(p.card_hover)
        .child(
            col()
                .w_full()
                .gap(7.0)
                .child(
                    row()
                        .w_full()
                        .center_y()
                        .justify_between()
                        .child(
                            row()
                                .center_y()
                                .gap(8.0)
                                .child(
                                    el()
                                        .size(28.0, 28.0)
                                        .radius(8.0)
                                        .center()
                                        .fill(hue.alpha(0.13))
                                        .child(icon(Icon::Box, 14.0, hue)),
                                )
                                .child(text(i18n::loader_label(lang, pack.loader)).font(text_style::SMALL_MED).color(hue)),
                        )
                        .child(
                            text(i18n::tf(lang, Key::DiscoverDownloads, &[("count", &pack.downloads)]))
                                .font(text_style::CAPTION)
                                .color(p.faint),
                        ),
                )
                .child(
                    text(pack.name.clone())
                        .font(TextStyle::new(15.0, 600.0))
                        .color(p.text_strong),
                )
                .child(
                    text(pack.description.clone())
                        .w_full()
                        .wrap()
                        .max_lines(2)
                        .font(text_style::SMALL.lh(18.0))
                        .color(p.muted),
                ),
        )
        .child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .pt(12.0)
                .border_sides([1.0, 0.0, 0.0, 0.0], p.line_soft)
                .child(
                    text(format!("MC {}", pack.version))
                        .font(text_style::CAPTION)
                        .color(p.faint),
                )
                .child(footer_button),
        )
}
