//! Joined Installed status and dropdown action group.

use less_discovery::ResourceProject;
use less_i18n::{self as i18n, Key};
use less_ui::{Icon, Palette, control, icon, motion, radius, spacing, text_style};
use rune::{Color, El, Tx, el, row, text};

use crate::state::LessState;

/// Builds the joined Installed status and dropdown action group.
/// # Arguments
/// * `s` - Current launcher state.
/// * `p` - Palette used to theme the output.
/// * `project` - Installed resource project being rendered.
/// # Returns
/// A split action group with the Installed status and a dropdown trigger.
/// # Examples
/// ```rust,ignore
/// let _ = installed_action_group(s, p, project);
/// ```
pub(super) fn render(s: &LessState, p: &Palette, project: &ResourceProject) -> El {
    let id = project.id.clone();
    let label = i18n::tf(
        s.lang,
        Key::DiscoverResourceActions,
        &[("name", &project.title)],
    );
    let status = row()
        .h_full()
        .px(spacing::S3)
        .center_y()
        .gap(spacing::S1_5)
        .border_sides([0.0, control::BORDER, 0.0, 0.0], p.line)
        .child(icon(Icon::Check, 13.0, p.accent_bright))
        .child(
            text(i18n::tr(s.lang, Key::DiscoverInstalled))
                .font(text_style::SM_SEMIBOLD)
                .color(p.accent_bright),
        );
    let trigger = el()
        .key(format!("discover-installed-actions-{}", project.id))
        .role("button")
        .label(label)
        .focusable(true)
        .h_full()
        .w(30.0)
        .center()
        .fill(Color::TRANSPARENT)
        .hover(p.raised_2)
        .press(p.raised_2)
        .motion(motion::SNAPPY)
        .on_press(move |s: &mut LessState, tx: &mut Tx| {
            s.toggle_discovery_installed_menu(&id, tx);
        })
        .child(icon(Icon::ChevronDown, 14.0, p.text));
    row()
        .key(format!("discover-installed-group-{}", project.id))
        .role("group")
        .label(i18n::tr(s.lang, Key::DiscoverInstalled))
        .h(control::BUTTON_SM)
        .shrink()
        .center_y()
        .radius(radius::LG)
        .clip_rounded(radius::LG)
        .fill(p.raised)
        .border(control::BORDER, p.line)
        .child(status)
        .child(trigger)
}
