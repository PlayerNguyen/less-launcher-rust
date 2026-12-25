//! Toast notification stack.

use less_ui::text_style;
use less_ui::{Palette, control, dot, elevation, radius, spacing};
use rune::{Color, El, col, row, text};

use crate::state::{LessState, ToastKind};

pub fn toasts(s: &LessState, p: &Palette) -> El {
    let mut layer = col()
        .key("toast-layer")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .justify_end()
        .items_end()
        .pt(spacing::S6)
        .pb(spacing::S24)
        .px(spacing::S6)
        .gap(spacing::S2)
        .inert()
        .a11y_hidden();
    for toast in &s.toasts {
        let color = match toast.kind {
            ToastKind::Info => p.cyan,
            ToastKind::Success => p.accent_bright,
            ToastKind::Warning => p.amber,
        };
        layer = layer.child(
            row()
                .key(format!("toast-{}", toast.id))
                .px(spacing::S3_5)
                .py(spacing::S2_5)
                .center_y()
                .gap(spacing::S2)
                .radius(radius::XL)
                .fill(p.card)
                .border(control::BORDER, p.line)
                .shadow(
                    elevation::SHADOW_MD_Y,
                    elevation::SHADOW_MD_BLUR,
                    Color::BLACK.alpha(elevation::TOAST_ALPHA),
                )
                .child(dot(color, 6.0))
                .child(
                    text(toast.message.clone())
                        .font(text_style::SM_MED)
                        .color(p.text_strong),
                ),
        );
    }
    layer
}
