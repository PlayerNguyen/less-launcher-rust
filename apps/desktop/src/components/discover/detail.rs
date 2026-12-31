//! Discovery resource detail view.

use less_discovery::{ResourceProject, ResourceType};
use less_i18n::{self as i18n, Key, Lang};
use less_ui::{Palette, spacing};
use rune::{El, col, row};
use crate::state::LessState;

const SIDE_BY_SIDE_BREAKPOINT: f32 = 900.0;

mod banner;
mod gallery;
mod hero;
mod image;
mod info;
mod stats;
mod summary;

/// Renders the detail view for a Discovery resource project.
/// # Arguments
/// * `s` - Current launcher state.
/// * `p` - Palette used to theme the output.
/// * `project` - Resource project being displayed.
/// * `content_width` - Available content width in points.
/// # Returns
/// A detail view element using a 9/3 split on wide layouts and stacked columns otherwise.
/// # Examples
/// ```rust,ignore
/// let _ = view(s, p, project, content_width);
/// ```
pub(super) fn view(
    s: &LessState,
    p: &Palette,
    project: &ResourceProject,
    content_width: f32,
) -> El {
    let lang = s.lang;
    let type_label = resource_type_label(lang, project.resource_type);
    let side = info::information(s, p, project, type_label);
    let layout = if content_width >= SIDE_BY_SIDE_BREAKPOINT {
        let gap = spacing::S5;
        let usable = (content_width - gap).max(0.0);
        let side_width = usable / 4.0;
        let main_width = usable - side_width;
        let main = hero::hero(s, p, project, type_label, main_width);
        row()
            .w_full()
            .min_w(0.0)
            .items_start()
            .gap(gap)
            .child(col().w(main_width).min_w(0.0).child(main))
            .child(col().w(side_width).min_w(0.0).child(side))
    } else {
        let main = hero::hero(s, p, project, type_label, content_width);
        col()
            .w_full()
            .min_w(0.0)
            .gap(spacing::S5)
            .child(main)
            .child(side)
    };
    col()
        .key("discover-detail")
        .w_full()
        .min_w(0.0)
        .child(layout)
}

/// Returns the localized label for a resource type breadcrumb.
/// # Arguments
/// * `lang` - Active interface language.
/// * `resource_type` - Resource type to label.
/// # Returns
/// The translated resource type name.
/// # Examples
/// ```rust,ignore
/// let _ = resource_type_label(lang, ResourceType::Mod);
/// ```
pub(super) fn resource_type_label(lang: Lang, resource_type: ResourceType) -> &'static str {
    let key = match resource_type {
        ResourceType::Mod => Key::DiscoverTypeMod,
        ResourceType::Resourcepack => Key::DiscoverTypeResourcepack,
        ResourceType::Datapack => Key::DiscoverTypeDatapack,
        ResourceType::Shader => Key::DiscoverTypeShader,
    };
    i18n::tr(lang, key)
}

