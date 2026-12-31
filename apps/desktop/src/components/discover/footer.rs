//! Footer action button for resource cards (install/installed/installing).

use less_discovery::ResourceProject;
use less_i18n::{self as i18n, Key};
use less_ui::{
    ButtonKind, ButtonSize, Icon, Palette, action_button, control, icon, radius, spacing,
    text_style,
};
use rune::{El, LoopSpec, Tx, row, text};

use super::installed_group::render as installed_action_group;
use crate::state::LessState;

/// Renders the card footer action for install state or availability.
/// # Arguments
/// * `s` - Current launcher state.
/// * `p` - Palette used to theme the output.
/// * `project` - Resource project being rendered.
/// * `compatible` - Input value.
/// # Returns
/// An installed badge, installing indicator, install button or empty spacer.
/// # Examples
/// ```rust,ignore
/// let _ = footer_action(s, p, project, compatible);
/// ```
pub(super) fn footer_action(
    s: &LessState,
    p: &Palette,
    project: &ResourceProject,
    compatible: bool,
) -> El {
    if s.discovery_project_installed(project) {
        return installed_action_group(s, p, project);
    }
    if s.discovery_is_installing(&project.id) {
        return status_pill(
            Icon::LoaderCircle,
            i18n::tr(s.lang, Key::DiscoverInstalling),
            p.raised,
            p.line_soft,
            p.muted,
            text_style::SM_MED,
            true,
        );
    }
    if !compatible {
        return rune::el().w(0.0).h(0.0);
    }
    let project = project.clone();
    action_button(
        p,
        format!("install-{}", project.id),
        i18n::tr(s.lang, Key::DiscoverInstall),
        Some(Icon::Download),
        ButtonKind::Secondary,
        ButtonSize::Small,
        move |s: &mut LessState, tx: &mut Tx| s.install_resource(&project, tx),
    )
    .shrink()
}

/// Renders a compact status pill with an icon and label.
/// # Arguments
/// * `glyph` - Input value.
/// * `label` - Visible label text.
/// * `fill` - Input value.
/// * `border` - Input value.
/// * `fg` - Input value.
/// * `style` - Text style applied to the label.
/// * `spinning` - Whether the leading icon loops with rotation.
/// # Returns
/// A styled pill row element.
/// # Examples
/// ```rust,ignore
/// let _ = status_pill(glyph, label, fill, border, fg, style, true);
/// ```
fn status_pill(
    glyph: Icon,
    label: &str,
    fill: rune::Color,
    border: rune::Color,
    fg: rune::Color,
    style: rune::tok::TextStyle,
    spinning: bool,
) -> El {
    let mut glyph_el = icon(glyph, 13.0, fg);
    if spinning {
        glyph_el = glyph_el
            .looping(LoopSpec::rotation(1.2).essential(true))
            .a11y_hidden();
    }
    row()
        .px(spacing::S2_5)
        .h(control::BUTTON_SM)
        .center_y()
        .gap(spacing::S1_5)
        .radius(radius::LG)
        .fill(fill)
        .border(control::BORDER, border)
        .shrink()
        .child(glyph_el)
        .child(text(label.to_string()).font(style).color(fg))
}
