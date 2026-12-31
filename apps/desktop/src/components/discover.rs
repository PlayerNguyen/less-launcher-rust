//! Discover view: searchable, filterable modpack catalogue with mock installs.

use less_core::ModpackFilter;
use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{
    ButtonKind, ButtonSize, Icon, Palette, action_button, card, control, icon, motion,
    placeholder_text, radius, segment, segmented_bar, spacing,
};
use rune::{El, Tx, col, el, row, text};

use super::grid_rows::grid_rows;
use crate::state::LessState;
use less_ui::search_field;
use less_ui::section_header;

/// Renders the Discover view with modpack search, filter segments and a card grid.
///
/// # Arguments
///
/// * `s` - Current launcher state providing the query, active filter and installed packs.
/// * `p` - Palette used to theme the view and its cards.
///
/// # Returns
///
/// An `El` root for the Discover view containing the search header, filter bar and
/// either the filtered modpack grid or an empty-state placeholder.
///
/// # Examples
///
/// ```rust,ignore
/// let element = discover::view(&state, &palette);
/// ```
pub fn view(s: &LessState, p: &Palette) -> El {
    let lang = s.lang;
    let filtered = s.filtered_modpacks();
    let body: El = if filtered.is_empty() {
        placeholder_text(p, i18n::tr(lang, Key::DiscoverEmpty))
    } else {
        let cells = grid_rows(&filtered, 3, spacing::S4, |_, item| {
            let (idx, pack) = *item;
            modpack_card(s, p, idx, pack)
        });
        col().w_full().gap(spacing::S4).children(cells)
    };

    let mut segmented = segmented_bar(p);
    for filter in ModpackFilter::ALL {
        let active = s.modpack_filter == filter;
        let filter_label = i18n::modpack_filter_label(lang, filter);
        segmented = segmented.child(segment(
            p,
            format!("filter-{}", filter_label),
            filter_label,
            active,
            text(filter_label)
                .font(text_style::SM_MED)
                .color(if active { p.text_strong } else { p.muted })
                .a11y_hidden(),
            move |s: &mut LessState, tx: &mut Tx| {
                s.modpack_filter = filter;
                s.arm_timers(tx);
            },
        ));
    }

    col()
        .key("view-discover")
        .w_full()
        .gap(spacing::S5)
        .child(
            row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(spacing::S4)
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

/// Builds a single modpack catalogue card with loader badge, metadata and install action.
///
/// # Arguments
///
/// * `s` - Current launcher state used to check whether the modpack is installed.
/// * `p` - Palette used to theme the card, loader hue and footer action.
/// * `idx` - Index of the modpack in the filtered list, passed to the install action.
/// * `pack` - Modpack metadata rendered in the card.
///
/// # Returns
///
/// An `El` card showing the loader, download count, name, description, Minecraft
/// version and either an installed badge or an install button.
///
/// # Examples
///
/// ```rust,ignore
/// let card = modpack_card(&state, &palette, 0, &filtered[0].1);
/// ```
fn modpack_card(s: &LessState, p: &Palette, idx: usize, pack: &less_core::Modpack) -> El {
    let lang = s.lang;
    let hue = p.loader_color(pack.loader);
    let installed = s.installed(&pack.name);
    let footer_button: El = if installed {
        row()
            .px(spacing::S2_5)
            .h(control::BUTTON_SM)
            .center_y()
            .gap(spacing::S1_5)
            .radius(radius::LG)
            .fill(p.accent_soft)
            .border(control::BORDER, p.accent_line)
            .child(icon(Icon::Check, 13.0, p.accent_bright))
            .child(
                text(i18n::tr(lang, Key::DiscoverInstalled))
                    .font(text_style::SM_SEMIBOLD)
                    .color(p.accent_bright),
            )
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

    card(p)
        .key(format!("modpack-{}", pack.name))
        .w_full()
        .min_h(182.0)
        .padding(spacing::S4)
        .gap(spacing::S2)
        .justify_between()
        .hover(p.card_hover)
        .motion(motion::SNAPPY)
        .child(
            col()
                .w_full()
                .gap(spacing::S2)
                .child(
                    row()
                        .w_full()
                        .center_y()
                        .justify_between()
                        .child(
                            row()
                                .center_y()
                                .gap(spacing::S2)
                                .child(
                                    el().size(control::ICON_TILE_SM, control::ICON_TILE_SM)
                                        .radius(radius::LG)
                                        .center()
                                        .fill(hue.alpha(0.13))
                                        .child(icon(Icon::Box, 14.0, hue)),
                                )
                                .child(
                                    text(i18n::loader_label(lang, pack.loader))
                                        .font(text_style::SM_MED)
                                        .color(hue),
                                ),
                        )
                        .child(
                            text(i18n::tf(
                                lang,
                                Key::DiscoverDownloads,
                                &[("count", &pack.downloads)],
                            ))
                            .font(text_style::CAPTION)
                            .color(p.faint),
                        ),
                )
                .child(
                    text(pack.name.clone())
                        .font(text_style::CARD_TITLE)
                        .color(p.text_strong),
                )
                .child(
                    text(pack.description.clone())
                        .w_full()
                        .wrap()
                        .max_lines(2)
                        .font(text_style::SM.lh(18.0))
                        .color(p.muted),
                ),
        )
        .child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .pt(spacing::S3)
                .border_sides([control::BORDER, 0.0, 0.0, 0.0], p.line_soft)
                .child(
                    text(format!("MC {}", pack.version))
                        .font(text_style::CAPTION)
                        .color(p.faint),
                )
                .child(footer_button),
        )
}
