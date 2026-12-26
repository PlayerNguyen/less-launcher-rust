//! Settings views: launcher-wide General settings and per-instance settings.

mod about_section;
mod display_card;
mod general;
mod instance;
mod instances_section;
mod java_card;
mod java_list;
mod java_section;
mod language_card;
mod launch_cards;
mod layout;
mod ram_card;
mod resolution_card;
mod shell;
mod theme_card;
mod updates_section;

use less_ui::Palette;
use rune::El;

use crate::state::LessState;

pub(crate) fn general_view(s: &LessState, p: &Palette, overlays: &mut Vec<El>) -> El {
    general::view(s, p, overlays)
}

pub(crate) fn instance_view(s: &LessState, p: &Palette, _overlays: &mut Vec<El>) -> El {
    instance::view(s, p)
}
