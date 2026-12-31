//! Visual metadata for available and planned instance providers.

use less_core::Loader;
use less_i18n::Key;
use less_ui::{Icon, Palette};
use rune::Color;

use super::super::loader_visual::loader_visual;

#[derive(Clone, Copy)]
pub(super) struct ProviderVisual {
    pub icon: Icon,
    pub hue: Color,
}

/// Icon and accent hue for a provider id; unknown ids fall back to the vanilla mark.
///
/// # Arguments
///
/// * `provider_id` - Provider identifier such as `"fabric"`, `"forge"`, or `"vanilla"`.
/// * `p` - Theme palette used to resolve loader and accent colors.
///
/// # Returns
///
/// Returns a `ProviderVisual` containing the icon glyph and accent color.
///
/// # Examples
///
/// ```rust,ignore
/// let visual = provider_visual("fabric", &palette);
/// ```
pub(super) fn provider_visual(provider_id: &str, p: &Palette) -> ProviderVisual {
    match provider_id {
        "fabric" => {
            let (icon, hue) = loader_visual(Loader::Fabric, p);
            ProviderVisual { icon, hue }
        }
        "forge" => {
            let (icon, hue) = loader_visual(Loader::Forge, p);
            ProviderVisual { icon, hue }
        }
        "neoforge" => {
            let (icon, hue) = loader_visual(Loader::NeoForge, p);
            ProviderVisual { icon, hue }
        }
        "optifine" => ProviderVisual {
            icon: Icon::Zap,
            hue: p.amber,
        },
        _ => {
            let (icon, hue) = loader_visual(Loader::Vanilla, p);
            ProviderVisual { icon, hue }
        }
    }
}

pub(super) struct PlannedProvider {
    pub id: &'static str,
    pub label: Key,
}

pub(super) const PLANNED_PROVIDERS: &[PlannedProvider] = &[
    PlannedProvider {
        id: "optifine",
        label: Key::WizardOptiFineName,
    },
];
