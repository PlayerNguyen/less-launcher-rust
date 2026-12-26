//! Titlebar update indicator: clickable pill and circular progress ring.

use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{Icon, Palette, control, icon, motion, radius, spacing};
use rune::{Color, El, LoopSpec, Tx, el, row, text};

use crate::state::{LessState, UpdateStatus};

const RING_SIZE: f32 = 30.0;
const RING_WIDTH: f32 = 2.0;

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
