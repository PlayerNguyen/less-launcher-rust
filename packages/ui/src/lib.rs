//! Design tokens and reusable Rune widgets for Less Launcher.
//!
//! Visual direction: quiet graphite surfaces, a single restrained meadow-green accent,
//! hairline separators instead of boxed-in rows, and typography doing most of the hierarchy.
//!
//! Contributors: compose components from [`components`] and use Tailwind-style scales in
//! [`tokens`] (`spacing::S4`, `radius::R2XL`, `text_style::SM`, `control::FIELD`, …) instead
//! of hardcoding raw sizing/color values in views. See `AGENTS.md` for migration notes.

mod brand;
mod lucide;

pub mod components;
pub mod kit;
pub mod tokens;

pub use components::*;
pub use kit::themed_kit;
pub use tokens::{Palette, text_style};
pub use tokens::{color, control, elevation, motion, radius, spacing};

use rune::El;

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
    Pencil,
    Ellipsis,
    Info,
    LogOut,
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
    CloudOff,
    ArrowLeft,
    LoaderCircle,
    RefreshCw,
    Coffee,
    Monitor,
    LayoutGrid,
    List,
    ExternalLink,
    Minecraft,
    Fabric,
    Forge,
    NeoForge,
}

impl Icon {
    /// The Lucide artwork backing this icon.
    ///
    /// # Arguments
    ///
    /// No arguments beyond `self`.
    ///
    /// # Returns
    ///
    /// A static reference to the `rune::Icon` artwork for this variant.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let glyph = Icon::Home.glyph();
    /// ```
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
            Icon::Pencil => &lucide::PENCIL,
            Icon::Ellipsis => &lucide::ELLIPSIS,
            Icon::Info => &lucide::INFO,
            Icon::LogOut => &lucide::LOG_OUT,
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
            Icon::CloudOff => &lucide::CLOUD_OFF,
            Icon::ArrowLeft => &lucide::ARROW_LEFT,
            Icon::LoaderCircle => &lucide::LOADER_CIRCLE,
            Icon::RefreshCw => &lucide::REFRESH_CW,
            Icon::Coffee => &lucide::COFFEE,
            Icon::Monitor => &lucide::MONITOR,
            Icon::LayoutGrid => &lucide::LAYOUT_GRID,
            Icon::List => &lucide::LIST,
            Icon::ExternalLink => &lucide::EXTERNAL_LINK,
            Icon::Minecraft => &brand::MINECRAFT,
            Icon::Fabric => &brand::FABRIC,
            Icon::Forge => &brand::FORGE,
            Icon::NeoForge => &brand::NEOFORGE,
        }
    }
}

/// Lucide strokes are 2 on a 24 grid; 0.9 keeps the launcher's 1.8 optical weight at every size.
const STROKE_SCALE: f32 = 0.9;
/// Hairline weight for oversized decorative watermarks (0.7 on the 24 grid).
const WATERMARK_STROKE_SCALE: f32 = 0.35;

/// A Lucide vector icon, tinted with `color`.
///
/// # Arguments
///
/// * `kind` - Which [`Icon`] variant to render.
/// * `size` - Icon edge length in logical pixels.
/// * `color` - Fill/stroke tint applied to the glyph.
///
/// # Returns
///
/// A shrunk, accessibility-hidden Rune element rendering the icon.
///
/// # Examples
///
/// ```rust,ignore
/// let el = icon(Icon::Play, 16.0, palette.text_strong);
/// ```
pub fn icon(kind: Icon, size: f32, color: rune::Color) -> El {
    rune::icon(kind.glyph(), size)
        .color(color)
        .icon_stroke_scale(STROKE_SCALE)
        .shrink()
        .a11y_hidden()
}

/// Large decorative watermark of an icon at hairline weight.
///
/// # Arguments
///
/// * `kind` - Which [`Icon`] variant to render.
/// * `size` - Watermark edge length in logical pixels.
/// * `color` - Tint applied to the decorative glyph.
///
/// # Returns
///
/// An inert, accessibility-hidden Rune element at reduced stroke weight.
///
/// # Examples
///
/// ```rust,ignore
/// let el = watermark(Icon::Compass, 180.0, palette.line);
/// ```
pub fn watermark(kind: Icon, size: f32, color: rune::Color) -> El {
    rune::icon(kind.glyph(), size)
        .color(color)
        .icon_stroke_scale(WATERMARK_STROKE_SCALE)
        .shrink()
        .a11y_hidden()
        .inert()
}
