//! Deterministic SVG artwork for offline demo resources.

const PALETTES: &[(&str, &str, &str)] = &[
    ("#1f3a5f", "#3d6f8e", "#9ad7e8"),
    ("#3a245f", "#7b4c9e", "#e0b3ff"),
    ("#4a1f2f", "#a83e54", "#ffb3c1"),
    ("#1c3b2b", "#3d7a56", "#a8e6bf"),
    ("#45321a", "#9a6b2f", "#ffd699"),
    ("#1d2f4f", "#4763a6", "#b8c8ff"),
];

/// Generates deterministic SVG artwork for a demo image URL.
/// # Arguments
/// * `rl` - Input value.
/// # Returns
/// An SVG document string, or `None` for non-demo URLs.
/// # Examples
/// ```rust,ignore
/// let _ = svg_for(rl);
/// ```
pub(super) fn svg_for(url: &str) -> Option<String> {
    let (kind, slug) = url
        .strip_prefix("demo://")?
        .split_once('/')?;
    if slug.is_empty() {
        return None;
    }
    let seed = slug
        .bytes()
        .fold(2166136261u32, |acc, byte| (acc ^ u32::from(byte)).wrapping_mul(16777619));
    let (start, end, accent) = PALETTES[seed as usize % PALETTES.len()];
    match kind {
        "icon" => Some(icon_svg(seed, start, end, accent)),
        "cover" => Some(cover_svg(seed, start, end, accent)),
        _ => None,
    }
}

/// Builds the demo project icon SVG for a seed and palette.
/// # Arguments
/// * `seed` - Deterministic seed used for artwork variation.
/// * `start` - Gradient start color.
/// * `end` - Gradient end color.
/// * `accent` - Accent color used for artwork details.
/// # Returns
/// An SVG document string for a square icon.
/// # Examples
/// ```rust,ignore
/// let _ = icon_svg(seed, start, end, accent);
/// ```
fn icon_svg(seed: u32, start: &str, end: &str, accent: &str) -> String {
    let shape = match seed % 3 {
        0 => format!(
            r##"<circle cx="62" cy="32" r="18" fill="{accent}" fill-opacity="0.55"/><rect x="18" y="50" width="34" height="28" rx="8" fill="{accent}" fill-opacity="0.35"/>"##
        ),
        1 => format!(
            r##"<path d="M18 66 L48 22 L78 66 Z" fill="{accent}" fill-opacity="0.45"/><circle cx="66" cy="30" r="10" fill="{accent}" fill-opacity="0.7"/>"##
        ),
        _ => format!(
            r##"<rect x="24" y="24" width="48" height="48" rx="14" transform="rotate(18 48 48)" fill="{accent}" fill-opacity="0.5"/><circle cx="34" cy="66" r="12" fill="{accent}" fill-opacity="0.6"/>"##
        ),
    };
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="96" height="96" viewBox="0 0 96 96"><defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="{start}"/><stop offset="1" stop-color="{end}"/></linearGradient></defs><rect width="96" height="96" fill="url(#g)"/><circle cx="20" cy="20" r="26" fill="#ffffff" fill-opacity="0.10"/>{shape}</svg>"##
    )
}

/// Builds the demo project cover SVG for a seed and palette.
/// # Arguments
/// * `seed` - Deterministic seed used for artwork variation.
/// * `start` - Gradient start color.
/// * `end` - Gradient end color.
/// * `accent` - Accent color used for artwork details.
/// # Returns
/// An SVG document string for a wide banner.
/// # Examples
/// ```rust,ignore
/// let _ = cover_svg(seed, start, end, accent);
/// ```
fn cover_svg(seed: u32, start: &str, end: &str, accent: &str) -> String {
    let offset = 40 + (seed % 120) as i32;
    let second = 260 + (seed % 90) as i32;
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="480" height="220" viewBox="0 0 480 220"><defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="{start}"/><stop offset="1" stop-color="{end}"/></linearGradient></defs><rect width="480" height="220" fill="url(#g)"/><circle cx="{offset}" cy="40" r="130" fill="#ffffff" fill-opacity="0.09"/><circle cx="{second}" cy="190" r="150" fill="{accent}" fill-opacity="0.18"/><path d="M0 180 Q120 110 250 165 T480 130 V220 H0 Z" fill="#000000" fill-opacity="0.16"/><rect x="0" y="0" width="480" height="220" fill="#000000" fill-opacity="0.10"/></svg>"##
    )
}
