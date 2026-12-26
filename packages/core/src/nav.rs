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
