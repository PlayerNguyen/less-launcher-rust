#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nav {
    Home,
    Instances,
    Discover,
    Accounts,
    Console,
    Settings,
    InstanceSettings,
}

impl Nav {
    /// Returns the stable navigation key for this screen.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A lowercase identifier such as `home` or `instance-settings`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// assert_eq!(less_core::Nav::Console.key(), "console");
    /// ```
    pub const fn key(self) -> &'static str {
        match self {
            Nav::Home => "home",
            Nav::Instances => "instances",
            Nav::Discover => "discover",
            Nav::Accounts => "accounts",
            Nav::Console => "console",
            Nav::Settings => "settings",
            Nav::InstanceSettings => "instance-settings",
        }
    }
}
