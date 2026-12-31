//! Tailwind color palette values.

use rune::Color;

/// Parses a palette hex literal into a Rune color.
///
/// # Arguments
///
/// * `hex` - CSS-style hex color string such as `#0b0d10`.
///
/// # Returns
///
/// The parsed `rune::Color`, panicking when the palette literal is invalid.
///
/// # Examples
///
/// ```rust,ignore
/// let color = c("#0b0d10");
/// ```
fn c(hex: &str) -> Color {
    rune::hex(hex).expect("valid palette hex")
}

/// Returns the `#0b0d10` base palette color for neutral 950.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// The `rune::Color` parsed from `#0b0d10`.
///
/// # Examples
///
/// ```rust,ignore
/// let color = color::neutral_950();
/// ```
pub fn neutral_950() -> Color {
    c("#0b0d10")
}
/// Returns the `#08090b` base palette color for neutral 975.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// The `rune::Color` parsed from `#08090b`.
///
/// # Examples
///
/// ```rust,ignore
/// let color = color::neutral_975();
/// ```
pub fn neutral_975() -> Color {
    c("#08090b")
}
/// Returns the `#0e1116` base palette color for neutral 900.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// The `rune::Color` parsed from `#0e1116`.
///
/// # Examples
///
/// ```rust,ignore
/// let color = color::neutral_900();
/// ```
pub fn neutral_900() -> Color {
    c("#0e1116")
}
/// Returns the `#13171d` base palette color for neutral 850.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// The `rune::Color` parsed from `#13171d`.
///
/// # Examples
///
/// ```rust,ignore
/// let color = color::neutral_850();
/// ```
pub fn neutral_850() -> Color {
    c("#13171d")
}
/// Returns the `#171c23` base palette color for neutral 800.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// The `rune::Color` parsed from `#171c23`.
///
/// # Examples
///
/// ```rust,ignore
/// let color = color::neutral_800();
/// ```
pub fn neutral_800() -> Color {
    c("#171c23")
}
/// Returns the `#1a2028` base palette color for neutral 750.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// The `rune::Color` parsed from `#1a2028`.
///
/// # Examples
///
/// ```rust,ignore
/// let color = color::neutral_750();
/// ```
pub fn neutral_750() -> Color {
    c("#1a2028")
}
/// Returns the `#212832` base palette color for neutral 700.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// The `rune::Color` parsed from `#212832`.
///
/// # Examples
///
/// ```rust,ignore
/// let color = color::neutral_700();
/// ```
pub fn neutral_700() -> Color {
    c("#212832")
}
/// Returns the `#0a0d11` base palette color for neutral 950 field.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// The `rune::Color` parsed from `#0a0d11`.
///
/// # Examples
///
/// ```rust,ignore
/// let color = color::neutral_950_field();
/// ```
pub fn neutral_950_field() -> Color {
    c("#0a0d11")
}
/// Returns the `#232a34` base palette color for neutral 700 line.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// The `rune::Color` parsed from `#232a34`.
///
/// # Examples
///
/// ```rust,ignore
/// let color = color::neutral_700_line();
/// ```
pub fn neutral_700_line() -> Color {
    c("#232a34")
}
/// Returns the `#1a2029` base palette color for neutral 800 line.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// The `rune::Color` parsed from `#1a2029`.
///
/// # Examples
///
/// ```rust,ignore
/// let color = color::neutral_800_line();
/// ```
pub fn neutral_800_line() -> Color {
    c("#1a2029")
}
/// Returns the `#303a47` base palette color for neutral 600 line.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// The `rune::Color` parsed from `#303a47`.
///
/// # Examples
///
/// ```rust,ignore
/// let color = color::neutral_600_line();
/// ```
pub fn neutral_600_line() -> Color {
    c("#303a47")
}
/// Returns the `#f2f4f7` base palette color for neutral 50.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// The `rune::Color` parsed from `#f2f4f7`.
///
/// # Examples
///
/// ```rust,ignore
/// let color = color::neutral_50();
/// ```
pub fn neutral_50() -> Color {
    c("#f2f4f7")
}
/// Returns the `#d5dbe3` base palette color for neutral 200.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// The `rune::Color` parsed from `#d5dbe3`.
///
/// # Examples
///
/// ```rust,ignore
/// let color = color::neutral_200();
/// ```
pub fn neutral_200() -> Color {
    c("#d5dbe3")
}
/// Returns the `#8f9aa9` base palette color for neutral 400.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// The `rune::Color` parsed from `#8f9aa9`.
///
/// # Examples
///
/// ```rust,ignore
/// let color = color::neutral_400();
/// ```
pub fn neutral_400() -> Color {
    c("#8f9aa9")
}
/// Returns the `#647081` base palette color for neutral 500.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// The `rune::Color` parsed from `#647081`.
///
/// # Examples
///
/// ```rust,ignore
/// let color = color::neutral_500();
/// ```
pub fn neutral_500() -> Color {
    c("#647081")
}
/// Returns the `#414b59` base palette color for neutral 600.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// The `rune::Color` parsed from `#414b59`.
///
/// # Examples
///
/// ```rust,ignore
/// let color = color::neutral_600();
/// ```
pub fn neutral_600() -> Color {
    c("#414b59")
}
/// Returns the `#3d508a` base palette color for accent.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// The `rune::Color` parsed from `#3d508a`.
///
/// # Examples
///
/// ```rust,ignore
/// let color = color::accent();
/// ```
pub fn accent() -> Color {
    c("#3d508a")
}
/// Returns the `#4a61a3` base palette color for accent hover.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// The `rune::Color` parsed from `#4a61a3`.
///
/// # Examples
///
/// ```rust,ignore
/// let color = color::accent_hover();
/// ```
pub fn accent_hover() -> Color {
    c("#4a61a3")
}
/// Returns the `#a7b8ea` base palette color for accent bright.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// The `rune::Color` parsed from `#a7b8ea`.
///
/// # Examples
///
/// ```rust,ignore
/// let color = color::accent_bright();
/// ```
pub fn accent_bright() -> Color {
    c("#a7b8ea")
}
/// Returns the `#f5f7fc` base palette color for accent ink.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// The `rune::Color` parsed from `#f5f7fc`.
///
/// # Examples
///
/// ```rust,ignore
/// let color = color::accent_ink();
/// ```
pub fn accent_ink() -> Color {
    c("#f5f7fc")
}
/// Returns the `#e3b566` base palette color for amber.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// The `rune::Color` parsed from `#e3b566`.
///
/// # Examples
///
/// ```rust,ignore
/// let color = color::amber();
/// ```
pub fn amber() -> Color {
    c("#e3b566")
}
/// Returns the `#e2666d` base palette color for red.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// The `rune::Color` parsed from `#e2666d`.
///
/// # Examples
///
/// ```rust,ignore
/// let color = color::red();
/// ```
pub fn red() -> Color {
    c("#e2666d")
}
/// Returns the `#f08a90` base palette color for red soft.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// The `rune::Color` parsed from `#f08a90`.
///
/// # Examples
///
/// ```rust,ignore
/// let color = color::red_soft();
/// ```
pub fn red_soft() -> Color {
    c("#f08a90")
}
/// Returns the `#6fb9c8` base palette color for cyan.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// The `rune::Color` parsed from `#6fb9c8`.
///
/// # Examples
///
/// ```rust,ignore
/// let color = color::cyan();
/// ```
pub fn cyan() -> Color {
    c("#6fb9c8")
}
/// Returns the `#b79ae0` base palette color for purple.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// The `rune::Color` parsed from `#b79ae0`.
///
/// # Examples
///
/// ```rust,ignore
/// let color = color::purple();
/// ```
pub fn purple() -> Color {
    c("#b79ae0")
}
/// Returns the `#1a1f30` base palette color for portal top.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// The `rune::Color` parsed from `#1a1f30`.
///
/// # Examples
///
/// ```rust,ignore
/// let color = color::portal_top();
/// ```
pub fn portal_top() -> Color {
    c("#1a1f30")
}
/// Returns the `#121624` base palette color for portal bottom.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// The `rune::Color` parsed from `#121624`.
///
/// # Examples
///
/// ```rust,ignore
/// let color = color::portal_bottom();
/// ```
pub fn portal_bottom() -> Color {
    c("#121624")
}
/// Returns the `#8b5cf6` base palette color for portal violet.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// The `rune::Color` parsed from `#8b5cf6`.
///
/// # Examples
///
/// ```rust,ignore
/// let color = color::portal_violet();
/// ```
pub fn portal_violet() -> Color {
    c("#8b5cf6")
}
/// Returns the `#a78bfa` base palette color for portal amethyst.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// The `rune::Color` parsed from `#a78bfa`.
///
/// # Examples
///
/// ```rust,ignore
/// let color = color::portal_amethyst();
/// ```
pub fn portal_amethyst() -> Color {
    c("#a78bfa")
}
/// Returns the `#7388c7` base palette color for portal indigo.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// The `rune::Color` parsed from `#7388c7`.
///
/// # Examples
///
/// ```rust,ignore
/// let color = color::portal_indigo();
/// ```
pub fn portal_indigo() -> Color {
    c("#7388c7")
}
