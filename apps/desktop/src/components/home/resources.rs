//! Play view: browse and delete resources installed in the selected instance.

use less_discovery::ResourceType;
use less_i18n::{self as i18n, Key, Lang};
use less_ui::text_style;
use less_ui::{
    Icon, Palette, card, divider, icon, radius, segment, segmented_bar, spacing,
};
use rune::{El, Tx, row, text};

use crate::state::LessState;

mod rows;

/// Renders the instance resource browser card with category tabs and file list.
/// # Arguments
/// * `s` - Current launcher state with the selected instance and active resource type.
/// * `p` - Palette used to theme the output.
/// # Returns
/// A full-width card listing the active resource category and delete actions.
/// # Examples
/// ```rust,ignore
/// let _ = resources(s, p);
/// ```
pub(super) fn resources(s: &LessState, p: &Palette) -> El {
    let lang = s.lang;
    let active = s.home_resources_type;
    let mut tabs = segmented_bar(p);
    for resource_type in ResourceType::ALL {
        let selected = resource_type == active;
        let count = s.instance_resource_count(resource_type);
        let label = format!("{} ({count})", type_label(lang, resource_type));
        let key = format!("home-resources-tab-{}", resource_type.code());
        tabs = tabs.child(segment(
            p,
            key,
            label.clone(),
            selected,
            text(label)
                .font(text_style::SM_MED)
                .color(if selected { p.text_strong } else { p.muted })
                .a11y_hidden(),
            move |s: &mut LessState, _tx: &mut Tx| s.home_resources_type = resource_type,
        ));
    }
    let items = s.instance_resources(active);
    let body = if items.is_empty() {
        row().w_full().padding(spacing::S5).child(
            text(i18n::tf(
                lang,
                Key::HomeResourcesEmpty,
                &[("type", &type_label(lang, active).to_lowercase())],
            ))
            .font(text_style::SM)
            .color(p.faint),
        )
    } else {
        rows::resource_rows(s, p, active, &items)
    };
    card(p)
        .key("home-resources")
        .w_full()
        .clip_rounded(radius::R2XL)
        .child(
            row()
                .w_full()
                .px(spacing::S5)
                .pt(spacing::S4)
                .pb(spacing::S3_5)
                .center_y()
                .gap(spacing::S2)
                .child(icon(Icon::Package, 15.0, p.accent_bright))
                .child(
                    text(i18n::tr(lang, Key::HomeResourcesTitle))
                        .font(text_style::BASE_SEMIBOLD)
                        .color(p.text_strong),
                ),
        )
        .child(divider(p))
        .child(
            row()
                .w_full()
                .px(spacing::S5)
                .py(spacing::S4)
                .child(tabs),
        )
        .child(body)
}

/// Returns the localized Discover-style label for a resource category.
/// # Arguments
/// * `lang` - Active interface language.
/// * `resource_type` - Resource category to label.
/// # Returns
/// The localized category name.
/// # Examples
/// ```rust,ignore
/// let _ = type_label(lang, ResourceType::Mod);
/// ```
fn type_label(lang: Lang, resource_type: ResourceType) -> &'static str {
    let key = match resource_type {
        ResourceType::Mod => Key::DiscoverTypeMod,
        ResourceType::Resourcepack => Key::DiscoverTypeResourcepack,
        ResourceType::Datapack => Key::DiscoverTypeDatapack,
        ResourceType::Shader => Key::DiscoverTypeShader,
    };
    i18n::tr(lang, key)
}
