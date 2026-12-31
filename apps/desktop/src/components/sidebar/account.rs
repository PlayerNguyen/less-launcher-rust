//! Sidebar active account card and account menu trigger.

use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{Icon, Palette, control, icon, radius, spacing};
use rune::{Color, El, Tx, col, el, row, text};

use crate::state::LessState;

/// Builds the active account card that toggles the account dropdown menu.
///
/// # Arguments
///
/// * `s` - Current launcher state providing the active account and menu open state.
/// * `p` - Resolved color palette for the active theme.
/// * `compact` - Whether the card is rendered as a compact avatar-only control.
///
/// # Returns
///
/// A clickable element showing the account avatar and, when expanded, the username, account
/// kind and chevron.
///
/// # Examples
///
/// ```rust,ignore
/// let card = account_card(&state, &p, false);
/// ```
pub(super) fn account_card(s: &LessState, p: &Palette, compact: bool) -> El {
    let lang = s.lang;
    let account = s.active_account();
    let initials = account.initials();
    let account_label = i18n::tf(
        lang,
        Key::SidebarAccountLabel,
        &[("name", &account.username)],
    );
    let menu_open = s.sidebar_account_menu_open;
    let avatar = || {
        el().size(control::AVATAR, control::AVATAR)
            .radius(radius::LG)
            .center()
            .fill(p.raised)
            .border(control::BORDER, p.line)
            .shrink()
            .child(
                text(initials.clone())
                    .font(text_style::mono(10.5, 600.0))
                    .color(p.accent_bright)
                    .a11y_hidden(),
            )
    };
    let toggle_menu = |s: &mut LessState, tx: &mut Tx| {
        s.toggle_sidebar_account_menu();
        s.arm_timers(tx);
    };
    let mut card = if compact {
        el().key("sidebar-account")
            .role("button")
            .label(account_label)
            .focusable(true)
            .size(40.0, 38.0)
            .center()
    } else {
        row()
            .key("sidebar-account")
            .role("button")
            .label(account_label)
            .focusable(true)
            .w_full()
            .padding(spacing::S2)
            .gap(spacing::S2_5)
            .center_y()
    }
    .radius(radius::LG)
    .fill(if menu_open {
        p.raised
    } else {
        Color::TRANSPARENT
    })
    .hover(p.card_hover)
    .press(p.raised)
    .on_press(toggle_menu)
    .child(avatar());
    if !compact {
        card = card
            .child(
                col()
                    .grow(1.0)
                    .min_w(0.0)
                    .gap(spacing::PX)
                    .child(
                        text(account.username.clone())
                            .font(text_style::SM_MED)
                            .color(p.text)
                            .truncate()
                            .a11y_hidden(),
                    )
                    .child(
                        text(i18n::account_kind_label(lang, account.kind))
                            .font(text_style::CAPTION)
                            .color(p.faint)
                            .truncate()
                            .a11y_hidden(),
                    ),
            )
            .child(icon(Icon::ChevronDown, 14.0, p.dim));
    }
    card
}
