//! Tailwind-style design tokens for Less Launcher.
//!
//! Tokens are grouped by utility family (`spacing`, `radius`, `color`, `typography`,
//! `control`, `elevation`, `motion`) with Tailwind's familiar scale steps. Views should
//! compose [`crate::components`] and reference these tokens instead of hardcoding raw
//! spacing, radii, colors, or control metrics.

pub mod color;
pub mod control;
pub mod elevation;
pub mod motion;
pub mod radius;
pub mod spacing;
pub mod text_style;

mod palette;
mod theme_dark;
mod theme_light;
mod theme_oled;
pub use palette::Palette;