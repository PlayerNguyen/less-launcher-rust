use less_core::{Instance, Modpack, NewsItem};
use crate::Lang;

pub fn seed_instances(lang: Lang) -> Vec<Instance> {
    match lang {
        Lang::Vi => less_core::seed_instances(),
        Lang::En => crate::seed_en::instances(),
    }
}

pub fn seed_modpacks(lang: Lang) -> Vec<Modpack> {
    match lang {
        Lang::Vi => less_core::seed_modpacks(),
        Lang::En => crate::seed_en::modpacks(),
    }
}

pub fn seed_news(lang: Lang) -> Vec<NewsItem> {
    match lang {
        Lang::Vi => less_core::seed_news(),
        Lang::En => crate::seed_en::news(),
    }
}
