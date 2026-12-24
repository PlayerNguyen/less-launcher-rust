//! Design tokens and reusable Rune widgets for Less Launcher.
//!
//! Visual direction: quiet graphite surfaces, a single restrained meadow-green accent,
//! hairline separators instead of boxed-in rows, and typography doing most of the hierarchy.

use less_core::{Loader, LogLevel};
use rune::tok::{TextStyle, type_};
use rune::{Color, El, LineCap, Shape, Tx, canvas, col, el, row, text};

fn c(hex: &str) -> Color {
    rune::hex(hex).expect("valid palette hex")
}

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub bg: Color,
    pub bg_deep: Color,
    pub panel: Color,
    pub card: Color,
    pub card_hover: Color,
    pub raised: Color,
    pub raised_2: Color,
    pub field: Color,
    pub line: Color,
    pub line_soft: Color,
    pub line_strong: Color,
    pub text_strong: Color,
    pub text: Color,
    pub muted: Color,
    pub faint: Color,
    pub dim: Color,
    pub accent: Color,
    pub accent_hover: Color,
    pub accent_bright: Color,
    pub accent_ink: Color,
    pub accent_soft: Color,
    pub accent_line: Color,
    pub amber: Color,
    pub red: Color,
    pub red_soft: Color,
    pub cyan: Color,
    pub purple: Color,
}

impl Palette {
    pub fn dark() -> Self {
        let accent = c("#3d508a");
        let accent_bright = c("#a7b8ea");
        Palette {
            bg: c("#0b0d10"),
            bg_deep: c("#08090b"),
            panel: c("#0e1116"),
            card: c("#13171d"),
            card_hover: c("#171c23"),
            raised: c("#1a2028"),
            raised_2: c("#212832"),
            field: c("#0a0d11"),
            line: c("#232a34"),
            line_soft: c("#1a2029"),
            line_strong: c("#303a47"),
            text_strong: c("#f2f4f7"),
            text: c("#d5dbe3"),
            muted: c("#8f9aa9"),
            faint: c("#647081"),
            dim: c("#414b59"),
            accent,
            accent_hover: c("#4a61a3"),
            accent_bright,
            accent_ink: c("#f5f7fc"),
            accent_soft: accent.alpha(0.28),
            accent_line: accent_bright.alpha(0.30),
            amber: c("#e3b566"),
            red: c("#e2666d"),
            red_soft: c("#f08a90"),
            cyan: c("#6fb9c8"),
            purple: c("#b79ae0"),
        }
    }

    pub fn log_color(&self, level: LogLevel) -> Color {
        match level {
            LogLevel::Info => self.accent_bright,
            LogLevel::Warn => self.amber,
            LogLevel::Error => self.red_soft,
        }
    }

    /// Muted hue associated with a mod loader, used for tiles and card art strips.
    pub fn loader_color(&self, loader: Loader) -> Color {
        match loader {
            Loader::Vanilla => self.accent_bright,
            Loader::Fabric => c("#d9b777"),
            Loader::Forge => c("#d9917f"),
            Loader::NeoForge => c("#b79ae0"),
        }
    }
}

/// Tailwind-like text styles used across the app.
pub mod text_style {
    use super::{TextStyle, type_};

    pub const TINY: TextStyle = TextStyle::new(10.5, 500.0);
    pub const CAPTION: TextStyle = TextStyle::new(11.5, 500.0);
    pub const SMALL: TextStyle = TextStyle::new(12.5, 400.0);
    pub const SMALL_MED: TextStyle = TextStyle::new(12.5, 500.0);
    pub const SMALL_SEMIBOLD: TextStyle = TextStyle::new(12.5, 600.0);
    pub const BODY: TextStyle = type_::BODY;
    pub const BODY_MED: TextStyle = TextStyle::new(13.5, 500.0);
    pub const BODY_SEMIBOLD: TextStyle = TextStyle::new(14.0, 600.0);
    pub const TITLE: TextStyle = TextStyle::new(16.0, 600.0).tracking(-0.2);
    pub const HEADING: TextStyle = TextStyle::new(22.0, 700.0).tracking(-0.4);
    pub const HERO: TextStyle = TextStyle::new(34.0, 700.0).tracking(-0.8);
    pub const DISPLAY: TextStyle = TextStyle::new(44.0, 700.0).tracking(-1.3).lh(50.0);
    pub const BRAND: TextStyle = TextStyle::new(13.5, 600.0).tracking(-0.1);

    pub const fn mono(size: f32, weight: f32) -> TextStyle {
        TextStyle::new(size, weight).mono()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Box,
    Home,
    Layers,
    Compass,
    Users,
    Terminal,
    Settings,
    FolderOpen,
    Sliders,
    Play,
    Square,
    Minus,
    X,
    Zap,
    Plus,
    Search,
    Trash,
    UserPlus,
    Package,
    ChevronRight,
    ChevronDown,
    Newspaper,
    Download,
    Check,
    Cpu,
    User,
    Alert,
    ArrowRight,
    Sparkle,
}

impl Icon {
    pub const fn path(self) -> &'static str {
        match self {
            Icon::Box => "M21 8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73l7 4a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16Z M3.3 7 12 12 20.7 7 M12 22V12",
            Icon::Home => "M15 21v-8a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v8 M3 10a2 2 0 0 1 .709-1.528l7-5.999a2 2 0 0 1 2.582 0l7 5.999A2 2 0 0 1 21 10v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z",
            Icon::Layers => "M12.83 2.18a2 2 0 0 0-1.66 0L2.6 6.08a1 1 0 0 0 0 1.83l8.58 3.91a2 2 0 0 0 1.66 0l8.58-3.9a1 1 0 0 0 0-1.83Z M22 17.65l-9.17 4.16a2 2 0 0 1-1.66 0L2 17.65 M22 12.65l-9.17 4.16a2 2 0 0 1-1.66 0L2 12.65",
            Icon::Compass => "M22 12a10 10 0 1 1-20 0 10 10 0 0 1 20 0 M16.24 7.76l-2.12 6.36-6.36 2.12 2.12-6.36z",
            Icon::Users => "M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2 M13 7a4 4 0 1 1-8 0 4 4 0 0 1 8 0 M22 21v-2a4 4 0 0 0-3-3.87 M16 3.13a4 4 0 0 1 0 7.75",
            Icon::Terminal => "m4 17 6-6-6-6 M12 19h8",
            Icon::Settings => "M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z M15 12a3 3 0 1 1-6 0 3 3 0 0 1 6 0",
            Icon::FolderOpen => "m6 14 1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H18a2 2 0 0 1 2 2v2",
            Icon::Sliders => "M21 4h-7 M10 4H3 M21 12h-9 M8 12H3 M21 20h-5 M12 20H3 M14 2v4 M8 10v4 M16 18v4",
            Icon::Play => "M7 4.5 19 12 7 19.5z",
            Icon::Square => "M6 6h12v12H6z",
            Icon::Minus => "M5 12h14",
            Icon::X => "M18 6 6 18 M6 6l12 12",
            Icon::Zap => "M4 14a1 1 0 0 1-.78-1.63l9.9-10.2a.5.5 0 0 1 .86.46l-1.92 6.02A1 1 0 0 0 13 10h7a1 1 0 0 1 .78 1.63l-9.9 10.2a.5.5 0 0 1-.86-.46l1.92-6.02A1 1 0 0 0 11 14z",
            Icon::Plus => "M5 12h14 M12 5v14",
            Icon::Search => "M21 21l-4.34-4.34 M19 11a8 8 0 1 1-16 0 8 8 0 0 1 16 0",
            Icon::Trash => "M3 6h18 M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2 M19 6l-1 14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6 M10 11v6 M14 11v6",
            Icon::UserPlus => "M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2 M13 7a4 4 0 1 1-8 0 4 4 0 0 1 8 0 M19 8v6 M22 11h-6",
            Icon::Package => "M12 22V12 M21 16V8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73l7 4a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16Z M3.3 7 12 12 20.7 7",
            Icon::ChevronRight => "m9 18 6-6-6-6",
            Icon::ChevronDown => "m6 9 6 6 6-6",
            Icon::Newspaper => "M15 18h-5 M18 14h-8 M4 22h16a2 2 0 0 0 2-2V4a2 2 0 0 0-2-2H8a2 2 0 0 0-2 2v16a2 2 0 0 1-2 2 2 2 0 0 1-2-2v-9c0-1.1.9-2 2-2h2 M18 2h-2v5a2 2 0 0 0 2 2h2",
            Icon::Download => "M12 15V3 M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4 M7 10l5 5 5-5",
            Icon::Check => "M20 6 9 17l-5-5",
            Icon::Cpu => "M4 4h16v16H4z M9 9h6v6H9z M9 1v3 M15 1v3 M9 20v3 M15 20v3 M20 9h3 M20 14h3 M1 9h3 M1 14h3",
            Icon::User => "M19 21v-2a4 4 0 0 0-4-4H9a4 4 0 0 0-4 4v2 M16 7a4 4 0 1 1-8 0 4 4 0 0 1 8 0",
            Icon::Alert => "m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3 M12 9v4 M12 17h.01",
            Icon::ArrowRight => "M5 12h14 M13 6l6 6-6 6",
            Icon::Sparkle => "M12 3l1.9 5.1L19 10l-5.1 1.9L12 17l-1.9-5.1L5 10l5.1-1.9z M19 15l.8 2.2L22 18l-2.2.8L19 21l-.8-2.2L16 18l2.2-.8z",
        }
    }

    pub const fn filled(self) -> bool {
        matches!(self, Icon::Play | Icon::Square)
    }
}

/// A stroked vector icon drawn from embedded SVG path data.
pub fn icon(kind: Icon, size: f32, color: Color) -> El {
    let mut shape = Shape::new();
    shape = if kind.filled() {
        shape.fill_svg(kind.path(), color)
    } else {
        shape.stroke_svg(kind.path(), 1.8, LineCap::Round, color)
    };
    canvas(shape.view_box(24.0, 24.0)).size(size, size).shrink().a11y_hidden()
}

/// Large decorative watermark of the app mark.
pub fn watermark(kind: Icon, size: f32, color: Color) -> El {
    let shape = Shape::new()
        .stroke_svg(kind.path(), 0.7, LineCap::Round, color)
        .view_box(24.0, 24.0);
    canvas(shape).size(size, size).shrink().a11y_hidden().inert()
}

/// Base card: elevated graphite, rounded 14, hairline border.
pub fn card(p: &Palette) -> El {
    col().radius(14.0).fill(p.card).border(1.0, p.line_soft)
}

/// Rounded badge/chip.
pub fn badge(p: &Palette, label: impl Into<String>, fg: Color, bg: Color, border: Color) -> El {
    let _ = p;
    let label = label.into();
    el()
        .px(8.0)
        .py(2.0)
        .radius(9999.0)
        .fill(bg)
        .border(1.0, border)
        .items_center()
        .child(text(label).font(text_style::CAPTION).color(fg).a11y_hidden())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonSize {
    Small,
    Regular,
}

/// Standard app button with quiet hover/press feedback.
pub fn button<S: 'static>(
    p: &Palette,
    key: impl Into<String>,
    label: impl Into<String>,
    kind: ButtonKind,
    size: ButtonSize,
    on_press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    build_button(p, key.into(), label.into(), None, kind, size, on_press)
}

/// Standard app button with a leading vector icon.
pub fn button_with_icon<S: 'static>(
    p: &Palette,
    key: impl Into<String>,
    label: impl Into<String>,
    glyph: Icon,
    kind: ButtonKind,
    size: ButtonSize,
    on_press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    build_button(p, key.into(), label.into(), Some(glyph), kind, size, on_press)
}

fn build_button<S: 'static>(
    p: &Palette,
    key: String,
    label: String,
    glyph: Option<Icon>,
    kind: ButtonKind,
    size: ButtonSize,
    on_press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let (fill, hover, press, fg, border) = match kind {
        ButtonKind::Primary => (p.accent, p.accent_hover, p.accent, p.accent_ink, Color::TRANSPARENT),
        ButtonKind::Secondary => (p.raised, p.raised_2, p.line, p.text, p.line),
        ButtonKind::Ghost => (Color::TRANSPARENT, p.raised, p.raised_2, p.muted, Color::TRANSPARENT),
        ButtonKind::Danger => (p.red, p.red_soft, p.red, p.text_strong, Color::TRANSPARENT),
    };
    let (h, px, style) = match size {
        ButtonSize::Small => (30.0, 11.0, text_style::SMALL_SEMIBOLD),
        ButtonSize::Regular => (36.0, 14.0, text_style::SMALL_SEMIBOLD),
    };
    let mut b = el()
        .key(key)
        .role("button")
        .label(label.clone())
        .focusable(true)
        .h(h)
        .px(px)
        .center_y()
        .gap(7.0)
        .radius(9.0)
        .fill(fill)
        .border(1.0, border)
        .hover(hover)
        .press(press)
        .motion(rune::tok::motion::SNAPPY)
        .on_press(on_press);
    if let Some(glyph) = glyph {
        b = b.child(icon(glyph, 14.0, fg));
    }
    b.child(text(label).font(style).color(fg).a11y_hidden())
}

/// Thin progress track with a restrained accent fill.
pub fn progress_bar(p: &Palette, percent: u8, height: f32) -> El {
    let frac = percent.min(100) as f32 / 100.0;
    let mut track = row().w_full().h(height).fill(p.line_soft);
    if frac <= 0.0 {
        track = track.child(el().w(0.0));
    } else {
        track = track
            .child(el().h_full().grow(frac).fill(p.accent))
            .child(el().h_full().grow((1.0 - frac).max(0.0001)).fill(Color::TRANSPARENT));
    }
    track
}

/// A small coloured status dot.
pub fn dot(color: Color, size: f32) -> El {
    el().size(size, size).radius(size).fill(color).shrink().a11y_hidden()
}
