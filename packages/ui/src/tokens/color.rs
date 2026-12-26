//! Tailwind color palette values.

use rune::Color;

fn c(hex: &str) -> Color {
    rune::hex(hex).expect("valid palette hex")
}

pub fn neutral_950() -> Color {
    c("#0b0d10")
}
pub fn neutral_975() -> Color {
    c("#08090b")
}
pub fn neutral_900() -> Color {
    c("#0e1116")
}
pub fn neutral_850() -> Color {
    c("#13171d")
}
pub fn neutral_800() -> Color {
    c("#171c23")
}
pub fn neutral_750() -> Color {
    c("#1a2028")
}
pub fn neutral_700() -> Color {
    c("#212832")
}
pub fn neutral_950_field() -> Color {
    c("#0a0d11")
}
pub fn neutral_700_line() -> Color {
    c("#232a34")
}
pub fn neutral_800_line() -> Color {
    c("#1a2029")
}
pub fn neutral_600_line() -> Color {
    c("#303a47")
}
pub fn neutral_50() -> Color {
    c("#f2f4f7")
}
pub fn neutral_200() -> Color {
    c("#d5dbe3")
}
pub fn neutral_400() -> Color {
    c("#8f9aa9")
}
pub fn neutral_500() -> Color {
    c("#647081")
}
pub fn neutral_600() -> Color {
    c("#414b59")
}
pub fn accent() -> Color {
    c("#3d508a")
}
pub fn accent_hover() -> Color {
    c("#4a61a3")
}
pub fn accent_bright() -> Color {
    c("#a7b8ea")
}
pub fn accent_ink() -> Color {
    c("#f5f7fc")
}
pub fn amber() -> Color {
    c("#e3b566")
}
pub fn red() -> Color {
    c("#e2666d")
}
pub fn red_soft() -> Color {
    c("#f08a90")
}
pub fn cyan() -> Color {
    c("#6fb9c8")
}
pub fn purple() -> Color {
    c("#b79ae0")
}
pub fn portal_top() -> Color {
    c("#1a1f30")
}
pub fn portal_bottom() -> Color {
    c("#121624")
}
pub fn portal_violet() -> Color {
    c("#8b5cf6")
}
pub fn portal_amethyst() -> Color {
    c("#a78bfa")
}
pub fn portal_indigo() -> Color {
    c("#7388c7")
}
