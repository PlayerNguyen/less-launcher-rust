//! Localized labels for Discovery resource types and sort orders.

use less_discovery::ResourceType;
use less_i18n::{self as i18n, Key, Lang};

/// Returns the localized label for a resource type.
/// # Arguments
/// * `lang` - Active interface language.
/// * `resource_type` - Selected resource type.
/// # Returns
/// The translated resource type name.
/// # Examples
/// ```rust,ignore
/// let _ = type_label(lang, resource_type);
/// ```
pub(crate) fn type_label(lang: Lang, resource_type: ResourceType) -> &'static str {
    let key = match resource_type {
        ResourceType::Mod => Key::DiscoverTypeMod,
        ResourceType::Resourcepack => Key::DiscoverTypeResourcepack,
        ResourceType::Datapack => Key::DiscoverTypeDatapack,
        ResourceType::Shader => Key::DiscoverTypeShader,
    };
    i18n::tr(lang, key)
}

/// Returns the localized label for a sort order.
/// # Arguments
/// * `lang` - Active interface language.
/// * `sort` - Selected sort order.
/// # Returns
/// The translated sort option label.
/// # Examples
/// ```rust,ignore
/// let _ = sort_label(lang, sort);
/// ```
pub(crate) fn sort_label(lang: Lang, sort: less_discovery::ResourceSort) -> &'static str {
    use less_discovery::ResourceSort;
    let key = match sort {
        ResourceSort::Relevance => Key::DiscoverSortRelevance,
        ResourceSort::Downloads => Key::DiscoverSortDownloads,
        ResourceSort::DatePublished => Key::DiscoverSortDatePublished,
        ResourceSort::DateUpdated => Key::DiscoverSortDateUpdated,
    };
    i18n::tr(lang, key)
}
