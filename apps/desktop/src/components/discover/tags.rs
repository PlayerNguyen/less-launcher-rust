//! Loader and category pills rendered on resource cards.

use less_discovery::{
    KNOWN_LOADERS, ResourceProject, ResourceType, loader_from_id, loader_label,
};
use less_i18n::{self as i18n, Key, Lang};
use less_ui::{Palette, badge, spacing};
use rune::{Color, El, row};

pub(super) fn tags_row(
    p: &Palette,
    lang: Lang,
    project: &ResourceProject,
    compatible: bool,
) -> El {
    let mut tags = row()
        .w_full()
        .min_w(0.0)
        .center_y()
        .gap(spacing::S1_5)
        .flex_wrap();
    if project.resource_type == ResourceType::Mod {
        for id in project.loaders() {
            let (fg, bg, border) = loader_colors(p, id);
            tags = tags.child(
                badge(p, loader_label(id), fg, bg, border)
                    .key(format!("loader-{}-{}", id, project.id)),
            );
        }
        let (key, fg, bg, border) = if compatible {
            (
                Key::DiscoverSupported,
                p.accent_bright,
                p.accent_soft,
                p.accent_line,
            )
        } else {
            (
                Key::DiscoverNotSupported,
                p.red_soft,
                p.red.alpha(0.14),
                p.red.alpha(0.32),
            )
        };
        tags = tags.child(
            badge(p, i18n::tr(lang, key), fg, bg, border)
                .key(format!("compat-{}", project.id)),
        );
    } else {
        for category in project
            .categories
            .iter()
            .filter(|category| !KNOWN_LOADERS.contains(&category.as_str()))
            .take(2)
        {
            tags = tags.child(badge(
                p,
                category.clone(),
                p.muted,
                p.raised,
                p.line_soft,
            ));
        }
    }
    tags
}

fn loader_colors(p: &Palette, id: &str) -> (Color, Color, Color) {
    match loader_from_id(id) {
        Some(loader) => {
            let hue = p.loader_color(loader);
            (hue, hue.alpha(0.12), hue.alpha(0.30))
        }
        None => (p.cyan, p.cyan.alpha(0.12), p.cyan.alpha(0.28)),
    }
}
