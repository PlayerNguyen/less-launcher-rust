use less_core::{Instance, Modpack, NewsItem};
use crate::Lang;

pub fn seed_instances(lang: Lang) -> Vec<Instance> {
    match lang {
        Lang::Vi => crate::seed_vi::instances(),
        Lang::En => crate::seed_en::instances(),
    }
}

pub fn seed_modpacks(lang: Lang) -> Vec<Modpack> {
    match lang {
        Lang::Vi => crate::seed_vi::modpacks(),
        Lang::En => crate::seed_en::modpacks(),
    }
}

pub fn seed_news(lang: Lang) -> Vec<NewsItem> {
    match lang {
        Lang::Vi => crate::seed_vi::news(),
        Lang::En => crate::seed_en::news(),
    }
}
