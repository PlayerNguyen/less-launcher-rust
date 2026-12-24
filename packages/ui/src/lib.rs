//! Design tokens and reusable Rune widgets for Less Launcher.
//!
//! Visual direction: quiet graphite surfaces, a single restrained meadow-green accent,
//! hairline separators instead of boxed-in rows, and typography doing most of the hierarchy.

mod lucide;

use less_core::{Loader, LogLevel};
use rune::tok::{TextStyle, type_};
use rune::{Color, El, Tx, col, el, row, text};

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
    Stop,
    Minus,
    X,
    Copy,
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
    PanelLeftClose,
    PanelLeftOpen,
}

impl Icon {
    /// The Lucide artwork backing this icon.
    pub const fn glyph(self) -> &'static rune::Icon {
        match self {
            Icon::Box => &lucide::BOX,
            Icon::Home => &lucide::HOME,
            Icon::Layers => &lucide::LAYERS,
            Icon::Compass => &lucide::COMPASS,
            Icon::Users => &lucide::USERS,
            Icon::Terminal => &lucide::TERMINAL,
            Icon::Settings => &lucide::SETTINGS,
            Icon::FolderOpen => &lucide::FOLDER_OPEN,
            Icon::Sliders => &lucide::SLIDERS,
            Icon::Play => &lucide::PLAY,
            Icon::Square => &lucide::SQUARE,
            Icon::Stop => &lucide::STOP,
            Icon::Minus => &lucide::MINUS,
            Icon::X => &lucide::X,
            Icon::Copy => &lucide::COPY,
            Icon::Zap => &lucide::ZAP,
            Icon::Plus => &lucide::PLUS,
            Icon::Search => &lucide::SEARCH,
            Icon::Trash => &lucide::TRASH,
            Icon::UserPlus => &lucide::USER_PLUS,
            Icon::Package => &lucide::PACKAGE,
            Icon::ChevronRight => &lucide::CHEVRON_RIGHT,
            Icon::ChevronDown => &lucide::CHEVRON_DOWN,
            Icon::Newspaper => &lucide::NEWSPAPER,
            Icon::Download => &lucide::DOWNLOAD,
            Icon::Check => &lucide::CHECK,
            Icon::Cpu => &lucide::CPU,
            Icon::User => &lucide::USER,
            Icon::Alert => &lucide::ALERT,
            Icon::ArrowRight => &lucide::ARROW_RIGHT,
            Icon::Sparkle => &lucide::SPARKLE,
            Icon::PanelLeftClose => &lucide::PANEL_LEFT_CLOSE,
            Icon::PanelLeftOpen => &lucide::PANEL_LEFT_OPEN,
        }
    }
}

/// Lucide strokes are 2 on a 24 grid; 0.9 keeps the launcher's 1.8 optical weight at every size.
const STROKE_SCALE: f32 = 0.9;
/// Hairline weight for oversized decorative watermarks (0.7 on the 24 grid).
const WATERMARK_STROKE_SCALE: f32 = 0.35;

/// A Lucide vector icon, tinted with `color`.
pub fn icon(kind: Icon, size: f32, color: Color) -> El {
    rune::icon(kind.glyph(), size)
        .color(color)
        .icon_stroke_scale(STROKE_SCALE)
        .shrink()
        .a11y_hidden()
}

/// Large decorative watermark of an icon at hairline weight.
pub fn watermark(kind: Icon, size: f32, color: Color) -> El {
    rune::icon(kind.glyph(), size)
        .color(color)
        .icon_stroke_scale(WATERMARK_STROKE_SCALE)
        .shrink()
        .a11y_hidden()
        .inert()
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
