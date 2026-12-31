//! Titlebar update indicator: clickable pill and circular progress ring.

use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{Icon, Palette, control, icon, motion, radius, spacing};
use rune::{Color, El, LoopSpec, Tx, el, row, text};

use crate::state::{LessState, UpdateStatus};

const RING_SIZE: f32 = 30.0;
const RING_WIDTH: f32 = 2.0;

/// Builds the title bar update indicator for the current updater status.
///
/// # Arguments
///
/// * `s` - Current launcher state providing the language and update status.
/// * `p` - Resolved color palette for the active theme.
///
/// # Returns
///
/// `Some(element)` with an available-update pill or progress ring when an update is in
/// progress, or `None` when no indicator should be shown.
///
/// # Examples
///
/// ```rust,ignore
/// let indicator = update_indicator(&state, &p);
/// ```
pub(super) fn update_indicator(s: &LessState, p: &Palette) -> Option<El> {
    let lang = s.lang;
    match &s.update_status {
        UpdateStatus::Available(info) => Some(available_pill(p, lang, &info.version)),
        UpdateStatus::Downloading { progress } => Some(progress_ring(
            p,
            lang,
            *progress,
            false,
            i18n::tf(
                lang,
                Key::UpdateDownloadingPercent,
                &[("percent", &format!("{}", (progress * 100.0).round() as u32))],
            ),
        )),
        UpdateStatus::Verifying => Some(progress_ring(
            p,
            lang,
            0.95,
            true,
            i18n::tr(lang, Key::UpdatesVerifying).to_string(),
        )),
        UpdateStatus::Installing => Some(progress_ring(
            p,
            lang,
            0.98,
            true,
            i18n::tr(lang, Key::UpdatesInstalling).to_string(),
        )),
        UpdateStatus::Restarting => Some(progress_ring(
            p,
            lang,
            1.0,
            false,
            i18n::tr(lang, Key::UpdatesRestarting).to_string(),
        )),
        _ => None,
    }
}

/// Builds the clickable pill shown when an update is available.
///
/// # Arguments
///
/// * `p` - Resolved color palette for the active theme.
/// * `lang` - Active UI language used to localize the label.
/// * `version` - Version string of the available update.
///
/// # Returns
///
/// A focusable row element that starts the update download when pressed.
///
/// # Examples
///
/// ```rust,ignore
/// let pill = available_pill(&p, state.lang, "1.2.3");
/// ```
fn available_pill(p: &Palette, lang: less_i18n::Lang, version: &str) -> El {
    let label = i18n::tr(lang, Key::UpdateAvailable);
    row()
        .key("titlebar-update-available")
        .role("button")
        .label(label)
        .focusable(true)
        .h(26.0)
        .px(spacing::S2_5)
        .gap(spacing::S1_5)
        .center_y()
        .radius(radius::FULL)
        .fill(p.raised)
        .border(control::BORDER, p.accent_line)
        .hover(p.raised_2)
        .press(p.line)
        .motion(motion::SNAPPY)
        .on_press(|s: &mut LessState, tx: &mut Tx| s.start_update_download(tx))
        .child(icon(Icon::Download, 14.0, p.accent_bright))
        .child(
            text(label)
                .font(text_style::CAPTION)
                .color(p.accent_bright)
                .a11y_hidden(),
        )
        .child(
            text(version.to_string())
                .font(text_style::mono(10.0, 500.0))
                .color(p.muted)
                .a11y_hidden(),
        )
}

/// Builds a circular progress ring with an optional spinning download glyph inside.
///
/// # Arguments
///
/// * `p` - Resolved color palette for the active theme.
/// * `lang` - Active UI language (currently unused, retained for caller symmetry).
/// * `progress` - Progress fraction from 0.0 to 1.0, clamped to a valid range.
/// * `spinning` - Whether the inner download icon loops with a rotation animation.
/// * `label` - Accessible label describing the update progress state.
///
/// # Returns
///
/// A 30-pixel circular element with a conic progress gradient and inner glyph.
///
/// # Examples
///
/// ```rust,ignore
/// let ring = progress_ring(&p, state.lang, 0.5, false, "Downloading 50%".into());
/// ```
fn progress_ring(
    p: &Palette,
    lang: less_i18n::Lang,
    progress: f32,
    spinning: bool,
    label: String,
) -> El {
    let fraction = progress.clamp(0.0, 1.0);
    let stops = ring_stops(p, fraction);
    let mut glyph = icon(Icon::Download, 13.0, p.accent_bright);
    if spinning {
        glyph = glyph
            .looping(LoopSpec::rotation(1.2).essential(true))
            .a11y_hidden();
    }
    let _ = lang;
    el().key("titlebar-update-progress")
        .role("img")
        .label(label)
        .a11y_hidden()
        .size(RING_SIZE, RING_SIZE)
        .radius(9999.0)
        .conic_gradient([0.5, 0.5], 0.0, stops)
        .padding(RING_WIDTH)
        .center()
        .child(
            el().size(RING_SIZE - RING_WIDTH * 2.0, RING_SIZE - RING_WIDTH * 2.0)
                .radius(9999.0)
                .center()
                .fill(p.panel)
                .child(glyph),
        )
}

/// Builds the conic gradient color stops for the update progress ring.
///
/// # Arguments
///
/// * `p` - Resolved color palette providing the accent and track colors.
/// * `fraction` - Progress fraction from 0.0 (empty track) to 1.0 (full accent ring).
///
/// # Returns
///
/// A vector of `(position, color)` gradient stops ordered from 0.0 to 1.0.
///
/// # Examples
///
/// ```rust,ignore
/// let stops = ring_stops(&p, 0.5);
/// ```
fn ring_stops(p: &Palette, fraction: f32) -> Vec<(f32, Color)> {
    let accent = p.accent_bright;
    let track = p.line_soft;
    if fraction <= 0.0 {
        return vec![(0.0, track), (1.0, track)];
    }
    if fraction >= 1.0 {
        return vec![(0.0, accent), (1.0, accent)];
    }
    let edge = (fraction + 0.002).min(0.999);
    vec![
        (0.0, accent),
        (fraction, accent),
        (edge, track),
        (1.0, track),
    ]
}
