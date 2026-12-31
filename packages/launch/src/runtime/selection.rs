use std::collections::HashMap;

use super::types::RuntimeProduct;

/// Mojang runtime platform keys for the current host, primary first then compatible fallbacks.
///
/// Mojang does not publish all components for every architecture. Notably `jre-legacy`
/// (Java 8) only exists for `mac-os` (x86_64), not `mac-os-arm64`, so Apple Silicon falls back
/// to the x86_64 runtime under Rosetta 2. Windows ARM64 similarly falls back to `windows-x64`.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// A list of Mojang runtime platform keys for the current host in preference order, or an empty
/// list for unsupported platforms.
///
/// # Examples
///
/// ```rust,ignore
/// let platforms = runtime_platform_candidates();
/// ```
pub(super) fn runtime_platform_candidates() -> Vec<&'static str> {
    let os = less_minecraft::Os::current();
    let arch = less_minecraft::Arch::current();
    match (os, arch) {
        (less_minecraft::Os::Windows, less_minecraft::Arch::X64) => vec!["windows-x64"],
        (less_minecraft::Os::Windows, less_minecraft::Arch::Arm64) => {
            vec!["windows-arm64", "windows-x64"]
        }
        (less_minecraft::Os::Windows, less_minecraft::Arch::X86) => vec!["windows-x86"],
        (less_minecraft::Os::MacOs, less_minecraft::Arch::Arm64) => {
            vec!["mac-os-arm64", "mac-os"]
        }
        (less_minecraft::Os::MacOs, less_minecraft::Arch::X64) => vec!["mac-os"],
        (less_minecraft::Os::Linux, less_minecraft::Arch::X64) => vec!["linux"],
        (less_minecraft::Os::Linux, less_minecraft::Arch::X86) => vec!["linux-i386"],
        _ => Vec::new(),
    }
}

#[derive(Clone, Debug)]
pub(super) struct RuntimeSelection {
    pub(super) platform_key: &'static str,
    pub(super) component: String,
    pub(super) product: RuntimeProduct,
}

/// Picks the best available official runtime product for the requested component/major.
///
/// Empty component arrays are treated as unavailable and fall back to the next compatible
/// platform key (for example `mac-os` for `jre-legacy` on Apple Silicon).
///
/// # Arguments
///
/// * `catalog` - Runtime catalog mapping platform keys to components and their products.
/// * `platforms` - Preferred runtime platform keys to try in order.
/// * `requested_component` - Optional explicitly requested component name.
/// * `required_major` - Required Java major version used to derive a default component.
///
/// # Returns
///
/// The selected `RuntimeSelection` with platform key, component, and product, or `None` when no
/// matching component is available.
///
/// # Examples
///
/// ```rust,ignore
/// let selection = select_runtime_product(
///     &catalog, &platforms, Some("java-runtime-gamma"), 17,
/// );
/// ```
pub(super) fn select_runtime_product(
    catalog: &HashMap<String, HashMap<String, Vec<RuntimeProduct>>>,
    platforms: &[&'static str],
    requested_component: Option<&str>,
    required_major: u32,
) -> Option<RuntimeSelection> {
    for platform_key in platforms {
        let Some(platform_products) = catalog.get(*platform_key) else {
            continue;
        };
        let component = requested_component
            .filter(|component| !component.trim().is_empty())
            .filter(|component| {
                platform_products
                    .get(*component)
                    .is_some_and(|products| !products.is_empty())
            })
            .map(str::to_string)
            .or_else(|| {
                component_for_major(required_major)
                    .filter(|component| {
                        platform_products
                            .get(*component)
                            .is_some_and(|products| !products.is_empty())
                    })
                    .map(str::to_string)
            });
        let Some(component) = component else {
            continue;
        };
        let Some(product) = platform_products
            .get(&component)
            .and_then(|products| products.first())
            .cloned()
        else {
            continue;
        };
        return Some(RuntimeSelection {
            platform_key,
            component,
            product,
        });
    }
    None
}

/// Maps a Java major version to its Mojang runtime component name.
///
/// # Arguments
///
/// * `major` - Java major version number.
///
/// # Returns
///
/// The matching Mojang component name, or `None` for versions without a known component.
///
/// # Examples
///
/// ```rust,ignore
/// assert_eq!(component_for_major(21), Some("java-runtime-delta"));
/// ```
pub(super) fn component_for_major(major: u32) -> Option<&'static str> {
    match major {
        8 => Some("jre-legacy"),
        16 => Some("java-runtime-alpha"),
        17 => Some("java-runtime-gamma"),
        21 => Some("java-runtime-delta"),
        25 => Some("java-runtime-epsilon"),
        _ => None,
    }
}
