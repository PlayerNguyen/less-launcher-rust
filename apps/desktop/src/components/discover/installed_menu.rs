//! Installed resource action dropdown overlay.

use less_i18n::{self as i18n, Key};
use less_ui::{Icon, Palette, divider, menu_item, popover_panel, scrim, spacing};
use rune::{Align, El, Side, Tx};

use crate::state::LessState;

/// Builds the installed-resource dropdown overlay when open.
/// # Arguments
/// * `s` - Current launcher state providing the open menu project id.
/// * `p` - Palette used to theme the output.
/// # Returns
/// A vector with the scrim and anchored menu, or an empty vector when closed.
/// # Examples
/// ```rust,ignore
/// let overlays = overlay(s, p);
/// ```
pub(super) fn overlay(s: &LessState, p: &Palette) -> Vec<El> {
    let Some(id) = s.discovery_installed_menu.as_deref() else {
        return Vec::new();
    };
    let Some(project) = s
        .discovery_detail
        .as_ref()
        .filter(|project| project.id == id)
        .or_else(|| s.discovery_results.iter().find(|project| project.id == id))
        .cloned()
    else {
        return Vec::new();
    };
    let lang = s.lang;
    let id = project.id.clone();
    let title = project.title.clone();
    let website_project = project.clone();
    let close_scrim = scrim(format!("discover-installed-scrim-{id}"), |s: &mut LessState, tx: &mut Tx| {
        s.close_discovery_installed_menu();
        s.arm_timers(tx);
    });
    let menu = popover_panel(
        p,
        format!("discover-installed-menu-{id}"),
        178.0,
        spacing::S1,
        spacing::PX,
    )
    .role("menu")
    .label(i18n::tf(
        lang,
        Key::DiscoverResourceActions,
        &[("name", &title)],
    ))
    .anchored(
        format!("discover-installed-actions-{id}"),
        Side::Bottom,
        Align::End,
        spacing::S1_5,
    )
    .on_escape(|s: &mut LessState, tx: &mut Tx| {
        s.close_discovery_installed_menu();
        s.arm_timers(tx);
    })
    .child(menu_item(
        p,
        format!("discover-website-{id}"),
        i18n::tr(lang, Key::DiscoverGoToWebsite),
        Icon::ExternalLink,
        false,
        move |s: &mut LessState, tx: &mut Tx| s.open_resource_website(&website_project, tx),
    ))
    .child(divider(p).key(format!("discover-installed-menu-divider-{id}")))
    .child(menu_item(
        p,
        format!("discover-uninstall-{id}"),
        i18n::tr(lang, Key::DiscoverUninstall),
        Icon::Trash,
        true,
        move |s: &mut LessState, tx: &mut Tx| s.uninstall_resource(&project, tx),
    ));
    vec![close_scrim, menu]
}
