use less_core::{Instance, Modpack, NewsItem};
use crate::Lang;

/// Returns sample instances localized for the given language.
///
/// # Arguments
///
/// * `lang` - Language whose localized sample data should be returned.
///
/// # Returns
///
/// A vector of sample [`Instance`] records for `lang`.
///
/// # Examples
///
/// ```rust,ignore
/// let instances = seed_instances(Lang::En);
/// ```
pub fn seed_instances(lang: Lang) -> Vec<Instance> {
    match lang {
        Lang::Vi => less_core::seed_instances(),
        Lang::En => crate::seed_en::instances(),
    }
}

/// Returns sample modpacks localized for the given language.
///
/// # Arguments
///
/// * `lang` - Language whose localized sample data should be returned.
///
/// # Returns
///
/// A vector of sample [`Modpack`] records for `lang`.
///
/// # Examples
///
/// ```rust,ignore
/// let modpacks = seed_modpacks(Lang::En);
/// ```
pub fn seed_modpacks(lang: Lang) -> Vec<Modpack> {
    match lang {
        Lang::Vi => less_core::seed_modpacks(),
        Lang::En => crate::seed_en::modpacks(),
    }
}

/// Returns sample news items localized for the given language.
///
/// # Arguments
///
/// * `lang` - Language whose localized sample data should be returned.
///
/// # Returns
///
/// A vector of sample [`NewsItem`] records for `lang`.
///
/// # Examples
///
/// ```rust,ignore
/// let news = seed_news(Lang::En);
/// ```
pub fn seed_news(lang: Lang) -> Vec<NewsItem> {
    match lang {
        Lang::Vi => less_core::seed_news(),
        Lang::En => crate::seed_en::news(),
    }
}
