//! Resource file rows for the Play view instance resource browser.

use less_discovery::ResourceType;
use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{Icon, IconButtonKind, Palette, divider, icon, icon_button, spacing};
use rune::{El, Tx, col, row, text};

use crate::state::{InstanceResource, LessState};

/// Builds the list rows for installed files and their delete buttons.
/// # Arguments
/// * `s` - Current launcher state.
/// * `p` - Palette used to theme the output.
/// * `resource_type` - Active resource category.
/// * `items` - Resource files to render.
/// # Returns
/// A column containing divided file rows with name, size and delete action.
/// # Examples
/// ```rust,ignore
/// let _ = resource_rows(s, p, resource_type, &items);
/// ```
pub(super) fn resource_rows(
    s: &LessState,
    p: &Palette,
    resource_type: ResourceType,
    items: &[InstanceResource],
) -> El {
    let lang = s.lang;
    let code = resource_type.code();
    let mut list = col().key("home-resources-list").w_full();
    for item in items {
        let delete_name = item.name.clone();
        let label = i18n::tf(lang, Key::HomeResourceDelete, &[("name", &item.name)]);
        list = list.child(divider(p)).child(
            row()
                .key(format!("home-resource-{code}-{}", item.name))
                .w_full()
                .center_y()
                .gap(spacing::S3)
                .px(spacing::S5)
                .py(spacing::S2_5)
                .child(icon(Icon::Package, 15.0, p.muted))
                .child(
                    text(item.name.clone())
                        .font(text_style::SM_MED)
                        .color(p.text)
                        .grow(1.0)
                        .min_w(0.0)
                        .truncate(),
                )
                .child(
                    text(less_launch::format_bytes(item.size_bytes))
                        .font(text_style::CAPTION)
                        .color(p.faint),
                )
                .child(icon_button(
                    p,
                    format!("home-resource-delete-{code}-{}", item.name),
                    label,
                    Icon::Trash,
                    IconButtonKind::Danger,
                    28.0,
                    move |s: &mut LessState, tx: &mut Tx| {
                        s.delete_instance_resource(resource_type, &delete_name, tx);
                    },
                )),
        );
    }
    list
}
