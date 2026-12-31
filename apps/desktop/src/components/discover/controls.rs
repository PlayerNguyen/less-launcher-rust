//! Discovery search field and resource-type button group.

use less_discovery::ResourceType;
use less_i18n::{self as i18n, Key, Lang};
use less_ui::text_style;
use less_ui::{Palette, search_field, segment, segmented_bar, spacing};
use rune::{El, Tx, row, text};

use super::selects;
use crate::state::{DiscoveryViewMode, LessState};

pub(super) fn search(s: &LessState, p: &Palette, width: f32) -> El {
    let lang = s.lang;
    search_field(
        p,
        &s.discovery_query,
        "discover-search",
        i18n::tr(lang, Key::DiscoverSearchLabel),
        i18n::tr(lang, Key::DiscoverSearchPlaceholder),
        width,
        |s: &mut LessState| &mut s.discovery_query,
    )
}

pub(super) fn toolbar(s: &LessState, p: &Palette, overlays: &mut Vec<El>) -> El {
    let lang = s.lang;
    let mut segmented = segmented_bar(p);
    for resource_type in ResourceType::ALL {
        let active = s.discovery_type == resource_type;
        let label = type_label(lang, resource_type);
        segmented = segmented.child(option_segment(
            p,
            format!("discover-type-{}", resource_type.code()),
            label,
            active,
            move |s: &mut LessState, tx: &mut Tx| s.set_discovery_type(resource_type, tx),
        ));
    }
    row()
        .key("discover-toolbar")
        .w_full()
        .center_y()
        .justify_between()
        .gap(spacing::S4)
        .child(segmented)
        .child(
            row()
                .center_y()
                .gap(spacing::S3)
                .child(view_toggle(s, p))
                .child(selects::sort_select(s, p, overlays)),
        )
}

fn view_toggle(s: &LessState, p: &Palette) -> El {
    let lang = s.lang;
    let mut bar = segmented_bar(p);
    for mode in [DiscoveryViewMode::Grid, DiscoveryViewMode::List] {
        let active = s.discovery_view == mode;
        let label = match mode {
            DiscoveryViewMode::Grid => i18n::tr(lang, Key::DiscoverViewGrid),
            DiscoveryViewMode::List => i18n::tr(lang, Key::DiscoverViewList),
        };
        bar = bar.child(option_segment(
            p,
            format!("discover-view-{}", mode.code()),
            label,
            active,
            move |s: &mut LessState, tx: &mut Tx| {
                s.set_discovery_view(mode);
                s.arm_timers(tx);
            },
        ));
    }
    bar
}

fn option_segment(
    p: &Palette,
    key: String,
    label: &'static str,
    active: bool,
    on_press: impl Fn(&mut LessState, &mut Tx) + 'static,
) -> El {
    segment(
        p,
        key,
        label,
        active,
        text(label)
            .font(text_style::SM_MED)
            .color(if active { p.text_strong } else { p.muted })
            .a11y_hidden(),
        on_press,
    )
}

pub(super) fn type_label(lang: Lang, resource_type: ResourceType) -> &'static str {
    let key = match resource_type {
        ResourceType::Mod => Key::DiscoverTypeMod,
        ResourceType::Resourcepack => Key::DiscoverTypeResourcepack,
        ResourceType::Datapack => Key::DiscoverTypeDatapack,
        ResourceType::Shader => Key::DiscoverTypeShader,
    };
    i18n::tr(lang, key)
}

pub(super) fn sort_label(lang: Lang, sort: less_discovery::ResourceSort) -> &'static str {
    use less_discovery::ResourceSort;
    let key = match sort {
        ResourceSort::Relevance => Key::DiscoverSortRelevance,
        ResourceSort::Downloads => Key::DiscoverSortDownloads,
        ResourceSort::DatePublished => Key::DiscoverSortDatePublished,
        ResourceSort::DateUpdated => Key::DiscoverSortDateUpdated,
    };
    i18n::tr(lang, key)
}
