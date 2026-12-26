//! Select/dropdown data specification.

/// One option for [`select_trigger`] / [`select_overlays`].
#[derive(Clone, Debug)]
pub struct SelectOption {
    pub value: String,
    pub label: String,
    /// Optional short tag rendered beside the label (for example `Latest`).
    pub tag: Option<String>,
}

impl SelectOption {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            tag: None,
        }
    }

    /// Attaches a short tag/badge to the option.
    pub fn with_tag(mut self, tag: impl Into<String>) -> Self {
        self.tag = Some(tag.into());
        self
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

    pub(super) fn current_option(&self) -> Option<&SelectOption> {
        let current = self.current.as_deref().unwrap_or_default();
        self.options
            .iter()
            .find(|option| option.value == current)
    }

    pub(super) fn current_label(&self) -> String {
        self.current_option()
            .map(|option| option.label.clone())
            .unwrap_or_else(|| self.current.clone().unwrap_or_default())
    }

    pub(super) fn current_tag(&self) -> Option<&str> {
        self.current_option()
            .and_then(|option| option.tag.as_deref())
    }
}
