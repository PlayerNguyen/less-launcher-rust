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
    /// Creates a select option with a value and visible label.
    ///
    /// # Arguments
    ///
    /// * `value` - Stable option value passed to callbacks.
    /// * `label` - Visible text shown in the trigger and menu.
    ///
    /// # Returns
    ///
    /// A new [`SelectOption`] without a tag.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let option = SelectOption::new("1.21.1", "Minecraft 1.21.1");
    /// ```
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            tag: None,
        }
    }

    /// Attaches a short tag/badge to the option.
    ///
    /// # Arguments
    ///
    /// * `tag` - Short badge text such as `Latest`.
    ///
    /// # Returns
    ///
    /// The option with `tag` attached.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let option = SelectOption::new("1.21", "1.21").with_tag("Latest");
    /// ```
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
    /// Creates a select specification with derived menu/scrim keys.
    ///
    /// # Arguments
    ///
    /// * `option_key_prefix` - Key prefix for option rows, menu and scrim.
    /// * `trigger_key` - Stable element key for the trigger.
    /// * `label` - Accessibility label for the trigger.
    /// * `placeholder` - Text shown when no value is selected.
    /// * `options` - Available selectable options.
    /// * `current` - Currently selected option value, if any.
    /// * `open` - Whether the dropdown menu is currently open.
    ///
    /// # Returns
    ///
    /// A [`SelectSpec`] with derived `menu_key` and `scrim_key` values.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let spec = SelectSpec::new("version", "version-trigger", "Version", "Select version", options, current, false);
    /// ```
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

    /// Sets a fixed width for the select trigger.
    ///
    /// # Arguments
    ///
    /// * `width` - Trigger width in logical pixels.
    ///
    /// # Returns
    ///
    /// The updated specification with `trigger_width` set.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let spec = spec.with_trigger_width(240.0);
    /// ```
    pub fn with_trigger_width(mut self, width: f32) -> Self {
        self.trigger_width = Some(width);
        self
    }

    /// Sets a fixed width for the dropdown menu overlay.
    ///
    /// # Arguments
    ///
    /// * `width` - Menu width in logical pixels.
    ///
    /// # Returns
    ///
    /// The updated specification with `menu_width` set.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let spec = spec.with_menu_width(280.0);
    /// ```
    pub fn with_menu_width(mut self, width: f32) -> Self {
        self.menu_width = Some(width);
        self
    }

    /// Looks up the option matching [`SelectSpec::current`].
    ///
    /// # Arguments
    ///
    /// No arguments beyond `self`.
    ///
    /// # Returns
    ///
    /// A reference to the matching [`SelectOption`], or `None` when none matches.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let option = spec.current_option();
    /// ```
    pub(super) fn current_option(&self) -> Option<&SelectOption> {
        let current = self.current.as_deref().unwrap_or_default();
        self.options
            .iter()
            .find(|option| option.value == current)
    }

    /// Returns the display label for the current selection.
    ///
    /// # Arguments
    ///
    /// No arguments beyond `self`.
    ///
    /// # Returns
    ///
    /// The matching option label, the raw current value when unmatched, or an empty string.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let label = spec.current_label();
    /// ```
    pub(super) fn current_label(&self) -> String {
        self.current_option()
            .map(|option| option.label.clone())
            .unwrap_or_else(|| self.current.clone().unwrap_or_default())
    }

    /// Returns the optional tag attached to the current option.
    ///
    /// # Arguments
    ///
    /// No arguments beyond `self`.
    ///
    /// # Returns
    ///
    /// The current option's tag text, or `None` when it is absent or unmatched.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let tag = spec.current_tag();
    /// ```
    pub(super) fn current_tag(&self) -> Option<&str> {
        self.current_option()
            .and_then(|option| option.tag.as_deref())
    }
}
