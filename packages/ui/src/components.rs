//! Shared Rune components built from the launcher design tokens.
//!
//! Views should compose these primitives instead of repeating raw radii, paddings,
//! borders, shadows and control metrics.

use rune::{Align, Color, El, ScrollSpec, Side, TextStyle, Tx, col, el, row, text, text_input};

use crate::{Icon, Palette, control, elevation, icon, motion, radius, spacing, text_style};

/// Base card: elevated graphite surface with `rounded-2xl` and a hairline border.
pub fn card(p: &Palette) -> El {
    col()
        .radius(radius::R2XL)
        .fill(p.card)
        .border(control::BORDER, p.line_soft)
}

/// Rounded badge/chip.
pub fn badge(p: &Palette, label: impl Into<String>, fg: Color, bg: Color, border: Color) -> El {
    let _ = p;
    let label = label.into();
    el().px(spacing::S2)
        .py(spacing::S0_5)
        .radius(radius::FULL)
        .fill(bg)
        .border(control::BORDER, border)
        .items_center()
        .child(
            text(label)
                .font(text_style::CAPTION)
                .color(fg)
                .a11y_hidden(),
        )
}

/// Small coloured status dot.
pub fn dot(color: Color, size: f32) -> El {
    el().size(size, size)
        .radius(size)
        .fill(color)
        .shrink()
        .a11y_hidden()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonSize {
    Small,
    Regular,
}

/// Standard app button with quiet hover/press feedback.
pub fn button<S: 'static>(
    p: &Palette,
    key: impl Into<String>,
    label: impl Into<String>,
    kind: ButtonKind,
    size: ButtonSize,
    on_press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    build_button(p, key.into(), label.into(), None, kind, size, on_press)
}

/// Standard app button with a leading vector icon.
pub fn button_with_icon<S: 'static>(
    p: &Palette,
    key: impl Into<String>,
    label: impl Into<String>,
    glyph: Icon,
    kind: ButtonKind,
    size: ButtonSize,
    on_press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    build_button(
        p,
        key.into(),
        label.into(),
        Some(glyph),
        kind,
        size,
        on_press,
    )
}

/// Convenience button that includes an optional leading icon.
pub fn action_button<S: 'static>(
    p: &Palette,
    key: impl Into<String>,
    label: impl Into<String>,
    glyph: Option<Icon>,
    kind: ButtonKind,
    size: ButtonSize,
    on_press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    match glyph {
        Some(glyph) => button_with_icon(p, key, label, glyph, kind, size, on_press),
        None => button(p, key, label, kind, size, on_press),
    }
}

fn build_button<S: 'static>(
    p: &Palette,
    key: String,
    label: String,
    glyph: Option<Icon>,
    kind: ButtonKind,
    size: ButtonSize,
    on_press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let (fill, hover, press, fg, border) = match kind {
        ButtonKind::Primary => (
            p.accent,
            p.accent_hover,
            p.accent,
            p.accent_ink,
            Color::TRANSPARENT,
        ),
        ButtonKind::Secondary => (p.raised, p.raised_2, p.line, p.text, p.line),
        ButtonKind::Ghost => (
            Color::TRANSPARENT,
            p.raised,
            p.raised_2,
            p.muted,
            Color::TRANSPARENT,
        ),
        ButtonKind::Danger => (p.red, p.red_soft, p.red, p.text_strong, Color::TRANSPARENT),
    };
    let (h, px) = match size {
        ButtonSize::Small => (control::BUTTON_SM, spacing::S3),
        ButtonSize::Regular => (control::BUTTON, spacing::S3_5),
    };
    let style = match size {
        ButtonSize::Small => text_style::SM_SEMIBOLD,
        ButtonSize::Regular => text_style::SM_SEMIBOLD,
    };
    let mut b = el()
        .key(key)
        .role("button")
        .label(label.clone())
        .focusable(true)
        .h(h)
        .px(px)
        .center_y()
        .gap(spacing::S1_5)
        .radius(radius::LG)
        .fill(fill)
        .border(control::BORDER, border)
        .hover(hover)
        .press(press)
        .motion(motion::SNAPPY)
        .on_press(on_press);
    if let Some(glyph) = glyph {
        b = b.child(icon(glyph, 14.0, fg));
    }
    b.child(text(label).font(style).color(fg).a11y_hidden())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconButtonKind {
    Ghost,
    Danger,
    Field,
}

/// Square icon-only button used for dialog close, picker browse and window controls.
pub fn icon_button<S: 'static>(
    p: &Palette,
    key: impl Into<String>,
    label: impl Into<String>,
    glyph: Icon,
    kind: IconButtonKind,
    size: f32,
    on_press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let (fill, hover, press, border, fg) = match kind {
        IconButtonKind::Ghost => (
            Color::TRANSPARENT,
            p.raised,
            p.raised_2,
            Color::TRANSPARENT,
            p.muted,
        ),
        IconButtonKind::Danger => (
            Color::TRANSPARENT,
            p.red.alpha(0.18),
            p.red.alpha(0.30),
            Color::TRANSPARENT,
            p.red_soft,
        ),
        IconButtonKind::Field => (p.field, p.raised, p.raised_2, p.line, p.muted),
    };
    let key = key.into();
    let mut button = el()
        .key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .size(size, size)
        .center()
        .radius(radius::LG)
        .fill(fill)
        .border(control::BORDER, border)
        .hover(hover)
        .press(press)
        .motion(motion::SNAPPY)
        .on_press(on_press);
    if kind == IconButtonKind::Danger {
        button = button.hover_group_pointer();
    }
    button.child(icon(glyph, 15.0, fg))
}

/// Thin progress track with a restrained accent fill.
pub fn progress_bar(p: &Palette, percent: u8, height: f32) -> El {
    let frac = percent.min(100) as f32 / 100.0;
    let mut track = row().w_full().h(height).fill(p.line_soft);
    if frac <= 0.0 {
        track = track.child(el().w(0.0));
    } else {
        track = track.child(el().h_full().grow(frac).fill(p.accent)).child(
            el().h_full()
                .grow((1.0 - frac).max(0.0001))
                .fill(Color::TRANSPARENT),
        );
    }
    track
}

pub fn divider(p: &Palette) -> El {
    el().w_full()
        .h(control::BORDER)
        .fill(p.line_soft)
        .a11y_hidden()
}

pub fn section_header(p: &Palette, title: &str, subtitle: &str) -> El {
    col()
        .gap(spacing::S1)
        .child(text(title).font(text_style::XL).color(p.text_strong))
        .child(text(subtitle).font(text_style::SM.lh(18.0)).color(p.muted))
}

/// Dashed placeholder used by searchable/empty lists.
pub fn placeholder_text(p: &Palette, message: &str) -> El {
    el().key("empty-state")
        .w_full()
        .py(spacing::S11)
        .center()
        .radius(radius::R2XL)
        .fill(p.panel)
        .border(control::BORDER, p.line)
        .border_dash(5.0, 5.0)
        .child(
            col()
                .center()
                .gap(spacing::S2)
                .child(icon(Icon::Sparkle, 18.0, p.faint))
                .child(text(message).font(text_style::SM).color(p.muted)),
        )
}

/// Full empty-state panel with icon, title, body copy and an optional action.
pub fn empty_state(
    p: &Palette,
    key: &'static str,
    glyph: Icon,
    title: &str,
    body: &str,
    action: Option<El>,
) -> El {
    let mut panel = col()
        .key(key)
        .w_full()
        .radius(radius::R2XL)
        .fill(p.card)
        .border(control::BORDER, p.line_soft)
        .clip_rounded(radius::R2XL)
        .child(
            col()
                .padding(spacing::S7)
                .gap(spacing::S3)
                .child(
                    row()
                        .center_y()
                        .gap(spacing::S2_5)
                        .child(icon(glyph, 20.0, p.accent_bright))
                        .child(text(title).font(text_style::LG).color(p.text_strong)),
                )
                .child(
                    text(body)
                        .max_w(560.0)
                        .wrap()
                        .font(text_style::BASE.lh(21.0))
                        .color(p.muted),
                ),
        );
    if let Some(action) = action {
        panel = panel.child(col().padding(spacing::S7).pt(0.0).child(action));
    }
    panel
}

/// Label + value pair used in hero stat strips.
pub fn stat(p: &Palette, label: &str, value: String, color: Color) -> El {
    col()
        .grow(1.0)
        .min_w(0.0)
        .gap(spacing::S1)
        .child(text(label).font(text_style::CAPTION).color(p.faint))
        .child(text(value).font(text_style::BASE_SEMIBOLD).color(color))
}

/// Form field wrapper: label, optional help text, control and optional error.
pub fn form_field(
    p: &Palette,
    label: &str,
    help: Option<&str>,
    error: Option<&str>,
    control: El,
) -> El {
    let mut field = col()
        .w_full()
        .gap(spacing::S1_5)
        .child(text(label).font(text_style::SM_MED).color(p.text))
        .child(control);
    if let Some(help) = help {
        field = field.child(text(help).font(text_style::CAPTION).color(p.faint));
    }
    if let Some(error) = error {
        field = field.child(text(error).font(text_style::SM_MED).color(p.red_soft));
    }
    field
}

/// Shared single-line input with tokenized box metrics.
pub fn text_field<S: 'static>(
    p: &Palette,
    edit: &rune::TextEdit,
    key: impl Into<String>,
    label: impl Into<String>,
    placeholder: &str,
    style: TextStyle,
    lens: impl for<'a> Fn(&'a mut S) -> &'a mut rune::TextEdit + 'static,
) -> El {
    text_input(edit, style)
        .key(key.into())
        .label(label)
        .placeholder(placeholder, p.faint)
        .color(p.text)
        .grow(1.0)
        .shrink()
        .h(control::FIELD)
        .px(spacing::S3)
        .radius(radius::LG)
        .fill(p.field)
        .border(control::BORDER, p.line)
        .focus_border(p.accent_bright)
        .align_y(Align::Center)
        .on_edit(lens)
}

/// Search input with a leading icon and quiet field styling.
pub fn search_field<S: 'static>(
    p: &Palette,
    edit: &rune::TextEdit,
    key: impl Into<String>,
    label: impl Into<String>,
    placeholder: &str,
    width: f32,
    lens: impl for<'a> Fn(&'a mut S) -> &'a mut rune::TextEdit + 'static,
) -> El {
    let key = key.into();
    row()
        .w(width)
        .h(control::SEARCH)
        .px(spacing::S2_5)
        .gap(spacing::S2)
        .center_y()
        .radius(radius::LG)
        .fill(p.field)
        .border(control::BORDER, p.line)
        .child(icon(Icon::Search, 14.0, p.faint))
        .child(
            text_input(edit, text_style::SM)
                .key(key)
                .label(label)
                .placeholder(placeholder, p.faint)
                .color(p.text)
                .grow(1.0)
                .shrink()
                .h(control::SEARCH - spacing::S0_5)
                .px(spacing::S0)
                .fill(Color::TRANSPARENT)
                .border(0.0, Color::TRANSPARENT)
                .align_y(Align::Center)
                .on_edit(lens),
        )
}

/// One option for [`select_trigger`] / [`select_overlays`].
#[derive(Clone, Debug)]
pub struct SelectOption {
    pub value: String,
    pub label: String,
}

impl SelectOption {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
        }
    }
}

/// Shared select/dropdown specification.
#[derive(Clone, Debug)]
pub struct SelectSpec {
    pub trigger_key: String,
    pub option_key_prefix: String,
    pub menu_key: String,
    pub scrim_key: String,
    pub label: String,
    pub placeholder: String,
    pub options: Vec<SelectOption>,
    pub current: Option<String>,
    pub open: bool,
    pub trigger_width: Option<f32>,
    pub menu_width: Option<f32>,
}

impl SelectSpec {
    pub fn new(
        option_key_prefix: impl Into<String>,
        trigger_key: impl Into<String>,
        label: impl Into<String>,
        placeholder: impl Into<String>,
        options: Vec<SelectOption>,
        current: Option<String>,
        open: bool,
    ) -> Self {
        let prefix = option_key_prefix.into();
        let menu_key = format!("{prefix}-menu");
        let scrim_key = format!("{prefix}-scrim");
        Self {
            trigger_key: trigger_key.into(),
            option_key_prefix: prefix,
            menu_key,
            scrim_key,
            label: label.into(),
            placeholder: placeholder.into(),
            options,
            current,
            open,
            trigger_width: None,
            menu_width: None,
        }
    }

    pub fn with_trigger_width(mut self, width: f32) -> Self {
        self.trigger_width = Some(width);
        self
    }

    pub fn with_menu_width(mut self, width: f32) -> Self {
        self.menu_width = Some(width);
        self
    }

    fn current_label(&self) -> String {
        let current = self.current.as_deref().unwrap_or_default();
        self.options
            .iter()
            .find(|option| option.value == current)
            .map(|option| option.label.clone())
            .unwrap_or_else(|| current.to_string())
    }
}

/// Styled select trigger matching the launcher's field/dropdown look.
pub fn select_trigger<S: 'static>(
    p: &Palette,
    spec: &SelectSpec,
    on_toggle: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let current = spec.current.as_deref().unwrap_or_default();
    let current_label = spec.current_label();
    let mut trigger = row()
        .key(spec.trigger_key.clone())
        .role("button")
        .label(spec.label.clone())
        .focusable(true)
        .w_full()
        .h(control::FIELD)
        .px(spacing::S3)
        .center_y()
        .justify_between()
        .gap(spacing::S2)
        .radius(radius::LG)
        .fill(p.field)
        .border(
            control::BORDER,
            if spec.open { p.accent_bright } else { p.line },
        )
        .hover(p.raised)
        .press(p.raised_2)
        .motion(motion::SNAPPY)
        .on_press(on_toggle)
        .child(
            text(if current_label.is_empty() {
                spec.placeholder.clone()
            } else {
                current_label
            })
            .font(text_style::INPUT)
            .color(if current.is_empty() { p.faint } else { p.text })
            .grow(1.0)
            .min_w(0.0)
            .truncate(),
        )
        .child(icon(Icon::ChevronDown, 14.0, p.faint));
    if let Some(width) = spec.trigger_width {
        trigger = trigger.w(width);
    }
    trigger
}

/// Scrim + anchored dropdown menu overlays for an open [`SelectSpec`].
pub fn select_overlays<S: 'static>(
    p: &Palette,
    spec: &SelectSpec,
    on_close: impl Fn(&mut S, &mut Tx) + 'static + Clone,
    on_choose: impl Fn(&mut S, &str, &mut Tx) + 'static + Clone,
) -> Vec<El> {
    if !spec.open || spec.options.is_empty() {
        return Vec::new();
    }
    let close_scrim = on_close.clone();
    let close_menu = on_close;
    let scrim = el()
        .key(spec.scrim_key.clone())
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .on_press(close_scrim);
    let current = spec.current.as_deref().unwrap_or_default();
    let menu_width = spec.menu_width.or(spec.trigger_width).unwrap_or(260.0);
    let mut menu = col()
        .key(spec.menu_key.clone())
        .role("listbox")
        .label(spec.label.clone())
        .w(menu_width)
        .max_h(226.0)
        .min_h(0.0)
        .padding(spacing::S1)
        .gap(spacing::PX)
        .radius(radius::XL)
        .fill(p.card)
        .border(control::BORDER, p.line)
        .shadow(
            elevation::SHADOW_LG_Y,
            elevation::SHADOW_LG_BLUR,
            Color::BLACK.alpha(elevation::TOAST_ALPHA),
        )
        .anchored(
            spec.trigger_key.clone(),
            Side::Bottom,
            Align::Start,
            spacing::S1_5,
        )
        .scroll(ScrollSpec::default())
        .on_escape(close_menu);
    for option in &spec.options {
        let selected = option.value == current;
        let prefix = spec.option_key_prefix.clone();
        let option_key = format!("{}-option-{}", spec.option_key_prefix, option.value);
        let value = option.value.clone();
        let choose = on_choose.clone();
        menu = menu.child(
            row()
                .key(option_key)
                .role("button")
                .label(option.label.clone())
                .focusable(true)
                .w_full()
                .h(control::BUTTON_SM)
                .px(spacing::S2_5)
                .center_y()
                .justify_between()
                .gap(spacing::S2)
                .radius(radius::MD)
                .fill(if selected {
                    p.raised
                } else {
                    Color::TRANSPARENT
                })
                .hover(p.card_hover)
                .press(p.raised_2)
                .on_press(move |s: &mut S, tx: &mut Tx| {
                    choose(s, &value, tx);
                    let _ = &prefix;
                })
                .child(
                    text(option.label.clone())
                        .font(text_style::SM_MED)
                        .color(if selected { p.accent_bright } else { p.text })
                        .grow(1.0)
                        .min_w(0.0)
                        .truncate(),
                )
                .children(selected.then(|| icon(Icon::Check, 14.0, p.accent_bright))),
        );
    }
    vec![scrim, menu]
}

/// Overlay scrim that closes a popup when pressed.
pub fn scrim<S: 'static>(
    key: impl Into<String>,
    on_press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    el().key(key.into())
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .on_press(on_press)
}

/// Floating popover/menu surface.
pub fn popover_panel(
    p: &Palette,
    key: impl Into<String>,
    width: f32,
    padding: f32,
    gap: f32,
) -> El {
    col()
        .key(key.into())
        .w(width)
        .padding(padding)
        .gap(gap)
        .radius(radius::XL)
        .fill(p.card)
        .border(control::BORDER, p.line)
        .shadow(
            elevation::SHADOW_XL_Y,
            elevation::SHADOW_XL_BLUR,
            Color::BLACK.alpha(elevation::TOAST_ALPHA),
        )
}

/// Base clickable list row: quiet surface, hover, press and motion tokens.
pub fn list_row(p: &Palette) -> El {
    row()
        .w_full()
        .center_y()
        .gap(spacing::S3)
        .padding(spacing::S3)
        .radius(radius::LG)
        .fill(Color::TRANSPARENT)
        .hover(p.card_hover)
        .press(p.raised_2)
        .motion(motion::SNAPPY)
}

/// Modal backdrop.
pub fn modal_backdrop(dialog: El) -> El {
    el().key("dialog-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .center()
        .fill(Color::BLACK.alpha(elevation::SCRIM_ALPHA))
        .child(dialog)
}

/// Modal panel shell with tokenized width/padding/radius/shadow.
pub fn modal_panel(p: &Palette, key: &'static str, width: f32, padding: f32, gap: f32) -> El {
    col()
        .key(key)
        .role("dialog")
        .w(width)
        .padding(padding)
        .gap(gap)
        .radius(radius::R2XL)
        .fill(p.card)
        .border(control::BORDER, p.line)
        .shadow(
            elevation::SHADOW_2XL_Y,
            elevation::SHADOW_2XL_BLUR,
            Color::BLACK.alpha(elevation::SCRIM_ALPHA),
        )
}

/// Standard modal header with title, subtitle and close icon button.
pub fn modal_header<S: 'static>(
    p: &Palette,
    title: &str,
    subtitle: &str,
    close_key: &'static str,
    close_label: &str,
    on_close: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    row()
        .w_full()
        .items_start()
        .justify_between()
        .gap(spacing::S3)
        .child(
            col()
                .gap(spacing::S1)
                .child(
                    text(title)
                        .font(text_style::DIALOG_TITLE)
                        .color(p.text_strong),
                )
                .child(text(subtitle).font(text_style::SM.lh(18.0)).color(p.muted)),
        )
        .child(icon_button(
            p,
            close_key,
            close_label,
            Icon::X,
            IconButtonKind::Ghost,
            28.0,
            on_close,
        ))
}

/// Segmented-control track.
pub fn segmented_bar(p: &Palette) -> El {
    row()
        .padding(spacing::PX)
        .gap(spacing::S0_5)
        .radius(radius::XL)
        .fill(p.field)
        .border(control::BORDER, p.line)
}

/// One segment inside [`segmented_bar`].
pub fn segment<S: 'static>(
    p: &Palette,
    key: impl Into<String>,
    label: impl Into<String>,
    active: bool,
    content: El,
    on_press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    el().key(key.into())
        .role("button")
        .label(label)
        .focusable(true)
        .px(spacing::S3)
        .py(spacing::S1_5)
        .radius(radius::MD)
        .fill(if active { p.raised } else { Color::TRANSPARENT })
        .hover(p.raised)
        .motion(motion::SNAPPY)
        .on_press(on_press)
        .child(content)
}

/// Rounded icon tile used by lists, cards and settings rows.
pub fn icon_tile(p: &Palette, glyph: Icon, size: f32, glyph_size: f32, hue: Color) -> El {
    el().size(size, size)
        .radius(radius::LG)
        .center()
        .fill(p.raised)
        .border(control::BORDER, p.line_soft)
        .shrink()
        .child(icon(glyph, glyph_size, hue))
}

/// Themed rune-kit switch.
pub fn switch<S: 'static>(
    p: &Palette,
    value: bool,
    label: impl Into<String>,
    on_toggle: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let kit = crate::themed_kit(p);
    rune_kit::Switch::new(value)
        .label(label)
        .hide_label()
        .on_toggle_tx(on_toggle)
        .build(&kit)
}

/// Themed rune-kit slider.
pub fn slider<S: 'static>(
    p: &Palette,
    key: impl Into<String>,
    value: f32,
    range: std::ops::RangeInclusive<f32>,
    step: f32,
    label: impl Into<String>,
    value_text: String,
    on_change: impl Fn(&mut S, f32, bool) + 'static,
) -> El {
    let kit = crate::themed_kit(p);
    rune_kit::Slider::new(key, value)
        .range(range)
        .step(step)
        .fill()
        .label(label)
        .hide_label()
        .value_text(value_text)
        .on_change(on_change)
        .build(&kit)
}
