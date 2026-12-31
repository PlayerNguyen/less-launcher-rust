use crate::Key;

/// Returns the English translation for an i18n key.
///
/// # Arguments
///
/// * `key` - Translation key to look up.
///
/// # Returns
///
/// The static English string for `key`.
///
/// # Examples
///
/// ```rust,ignore
/// let text = catalog_en::get(Key::NavSettings);
/// ```
pub fn get(key: Key) -> &'static str {
    match key {
        Key::WinMinimize => "Minimize",
        Key::WinMaximize => "Maximize",
        Key::WinRestore => "Restore",
        Key::WinClose => "Close",

        Key::SidebarWorkspace => "Workspace",
        Key::SidebarCollapse => "Collapse sidebar",
        Key::SidebarExpand => "Expand sidebar",
        Key::NavHome => "Play",
        Key::NavInstances => "Instances",
        Key::NavDiscover => "Discover",
        Key::NavAccounts => "Accounts",
        Key::NavConsole => "Logs",
        Key::NavSettings => "Settings",
        Key::SidebarAccountLabel => "Account: {name}",
        Key::SidebarAccountAbout => "About",
        Key::SidebarAccountLogout => "Log out",

        Key::LaunchSelectInstance => "Select instance",
        Key::LaunchInstanceCaption => "Instance",
        Key::LaunchNoInstance => "No instance",
        Key::LaunchStatusIdle => "Ready",
        Key::LaunchStatusPreparing => "Preparing...",
        Key::LaunchStatusResources => "Downloading resources...",
        Key::LaunchStatusStartingJvm => "Starting JVM...",
        Key::LaunchStatusRunning => "Running",
        Key::LaunchButtonIdle => "Launch",
        Key::LaunchButtonPreparing => "Preparing...",
        Key::LaunchButtonResources => "Downloading...",
        Key::LaunchButtonStartingJvm => "Starting...",
        Key::LaunchButtonRunning => "Stop",
        Key::LaunchStageIdle => "Ready",
        Key::LaunchStagePreparing => "Preparing",
        Key::LaunchStageDownloading => "Downloading",
        Key::LaunchStageVerifying => "Verifying",
        Key::LaunchStageExtracting => "Extracting",
        Key::LaunchStageInstalling => "Installing",
        Key::LaunchStageStarting => "Starting JVM",
        Key::LaunchStageRunning => "Running",
        Key::LaunchProgressEta => "~{eta} remaining",

        Key::OnboardingUnnamed => "Unnamed",
        Key::OnboardingSetupBadge => "Profile setup",
        Key::OnboardingHeadline1 => "One name.",
        Key::OnboardingHeadline2 => "A whole new world.",
        Key::OnboardingIntro => {
            "Pick a username to create your player profile. You can add a Microsoft account or switch instances at any time."
        }
        Key::OnboardingFooter => "Written in Rust · Rune UI",
        Key::OnboardingProfileMeta => "Offline profile  ·  Stored on this device",
        Key::OnboardingUsernameLabel => "Username",
        Key::OnboardingUsernamePlaceholder => "e.g. Steve_VN",
        Key::OnboardingUsernameHint => "3–16 characters: letters, digits and underscores only.",
        Key::OnboardingUsernameTaken => "That username is already taken.",
        Key::OnboardingSubmitLabel => "Create profile and get started",
        Key::OnboardingSubmitText => "Create profile & start",
        Key::OnboardingTitle => "Create profile",
        Key::OnboardingSubtitle => "Enter your username to get started.",
        Key::OnboardingFootnote => {
            "You can add a Microsoft account from the Accounts tab after entering the app."
        }
        Key::OnboardingProfilesTitle => "Saved profiles",
        Key::OnboardingProfilesEmpty => "No saved profiles yet. Create one below.",
        Key::OnboardingProfileOpenLabel => "Open profile {name}",
        Key::OnboardingProfileMore => "Profile actions",
        Key::ProfileDeletePermanently => "Delete permanently",
        Key::DeleteProfileTitle => "Delete profile permanently?",
        Key::DeleteProfileSubtitle => {
            "This profile and all of its instances will be removed from this device."
        }
        Key::DeleteProfileBody => {
            "Delete \"{name}\" and all of its instances and data on disk? This cannot be undone. Shared assets, libraries, versions and runtimes used by other profiles are kept."
        }
        Key::DeleteProfileConfirm => "Delete permanently",
        Key::ToastProfileDeleted => "Deleted profile {name}",
        Key::ToastProfileCleanupFailed => {
            "Deleted profile {name}, but could not remove some data: {error}"
        }
        Key::ErrProfileDeleteNotFound => "Profile not found.",

        Key::HomeNoInstancesTitle => "No instances in this profile",
        Key::HomeNoInstancesBody => "Create an instance with the instance wizard to start playing.",
        Key::HomeCreateInstance => "Create instance",
        Key::HomeLastPlayed => "Last played: {when}",
        Key::HomeFolder => "Folder",
        Key::HomeCustomize => "Customize",
        Key::HomeFolderToast => "Opening instance folder...",
        Key::HomeFolderFailed => "Could not open instance folder: {error}",
        Key::HomeResourcesTitle => "Instance resources",
        Key::HomeResourcesEmpty => "No {type} installed for this instance.",
        Key::HomeResourceDelete => "Delete {name}",
        Key::ToastResourceDeleted => "Deleted {name}",
        Key::ToastResourceDeleteFailed => "Could not delete {name}: {error}",
        Key::StatRam => "Allocated RAM",
        Key::StatLoader => "Mod Loader",
        Key::StatPlaytime => "Playtime",
        Key::StatJava => "Java runtime",
        Key::FeedTitle => "Updates & notes",
        Key::FeedCount => "{count} items",
        Key::QuickTitle => "Quick switch",
        Key::QuickSeeAll => "See all",
        Key::QuickEmpty => "No instances yet.",
        Key::SelectInstanceLabel => "Select {name}",

        Key::InstancesEmpty => "No instances match your search.",
        Key::InstancesEmptyNone => {
            "This profile doesn't have any instances yet. Create one with New."
        }
        Key::InstancesTitle => "Instances",
        Key::InstancesSubtitle => "Instances owned by {name}.",
        Key::InstancesSearchLabel => "Search instances",
        Key::InstancesSearchPlaceholder => "Search instances...",
        Key::InstancesCreate => "New",
        Key::InstancesSelected => "Selected",
        Key::InstancesChoose => "Select",

        Key::DiscoverEmpty => "No resources match the current filters.",
        Key::DiscoverTitle => "Discover",
        Key::DiscoverSubtitle => "Resources for {name} (Minecraft {version} · {loader}).",
        Key::DiscoverNoInstance => "Select an instance to browse compatible resources.",
        Key::DiscoverSearchLabel => "Search resources",
        Key::DiscoverSearchPlaceholder => "Search resources by name...",
        Key::DiscoverInstalled => "Installed",
        Key::DiscoverInstall => "Install",
        Key::DiscoverInstalling => "Installing...",
        Key::DiscoverDownloads => "{count} downloads",
        Key::DiscoverFollows => "{count} followers",
        Key::DiscoverAuthor => "by {author}",
        Key::DiscoverUpdated => "Updated {date}",
        Key::DiscoverProviderLabel => "Provider",
        Key::DiscoverSortLabel => "Sort by",
        Key::DiscoverSortRelevance => "Relevance",
        Key::DiscoverSortDownloads => "Downloads",
        Key::DiscoverSortDatePublished => "Date published",
        Key::DiscoverSortDateUpdated => "Date updated",
        Key::DiscoverTypeMod => "Mods",
        Key::DiscoverTypeResourcepack => "Resource packs",
        Key::DiscoverTypeDatapack => "Data packs",
        Key::DiscoverTypeShader => "Shaders",
        Key::DiscoverLoading => "Loading resources...",
        Key::DiscoverError => "Could not load resources: {error}",
        Key::DiscoverRetry => "Retry",
        Key::DiscoverCurseForgeSoon => {
            "CurseForge integration is coming soon. Choose Modrinth to browse resources."
        }
        Key::DiscoverComingSoon => "Soon",
        Key::DiscoverPageInfo => "Page {page} of {pages}",
        Key::DiscoverResultsRange => "Showing {from}-{to} of {total}",
        Key::DiscoverSupported => "Supported",
        Key::DiscoverNotSupported => "Not supported",
        Key::DiscoverPrevious => "Previous",
        Key::DiscoverNext => "Next",
        Key::DiscoverViewGrid => "Grid",
        Key::DiscoverViewList => "List",
        Key::DiscoverOpenDetail => "View details for {name}",
        Key::DiscoverDetailBack => "Back to Discover",
        Key::DiscoverDetailInformation => "Information",
        Key::DiscoverDetailDownloads => "Downloads",
        Key::DiscoverDetailFollowers => "Followers",
        Key::DiscoverDetailUpdated => "Updated",
        Key::DiscoverDetailPublished => "Published",
        Key::DiscoverDetailType => "Type",
        Key::DiscoverDetailLatestVersion => "Latest version",
        Key::DiscoverDetailLicense => "License",
        Key::DiscoverDetailSupportedVersions => "Supported versions",
        Key::DiscoverDetailCategories => "Loaders & categories",
        Key::DiscoverDetailAllVersions => "All versions",
        Key::DiscoverDetailNoDescription => "No description provided.",
        Key::DiscoverDetailImageLabel => "View image {index} of {total}",
        Key::DiscoverUninstall => "Uninstall",
        Key::DiscoverGoToWebsite => "Go to website",
        Key::ToastOpenWebsiteFailed => "Could not open website: {error}",
        Key::DiscoverResourceActions => "Resource actions for {name}",
        Key::ToastResourceUninstalled => "Uninstalled {name}",
        Key::ToastResourceUninstallFailed => "Could not uninstall {name}: {error}",

        Key::RelativeJustNow => "just now",
        Key::RelativeMinuteAgo => "1 minute ago",
        Key::RelativeMinutesAgo => "{count} minutes ago",
        Key::RelativeHourAgo => "1 hour ago",
        Key::RelativeHoursAgo => "{count} hours ago",
        Key::RelativeDayAgo => "1 day ago",
        Key::RelativeDaysAgo => "{count} days ago",
        Key::RelativeMonthAgo => "1 month ago",
        Key::RelativeMonthsAgo => "{count} months ago",
        Key::RelativeYearAgo => "1 year ago",
        Key::RelativeYearsAgo => "{count} years ago",

        Key::AccountsEmpty => "No accounts yet.",
        Key::AccountsTitle => "Accounts",
        Key::AccountsSubtitle => "Switch between Microsoft accounts and Offline profiles.",
        Key::AccountsAdd => "Add account",
        Key::AccountsActive => "Active",
        Key::AccountsChoose => "Select",
        Key::AccountsUseLabel => "Use account {name}",

        Key::ConsoleEmpty => "No log lines match the filter.",
        Key::ConsoleFilterLabel => "Filter {level}",
        Key::ConsoleLines => "{count} lines",
        Key::ConsoleTitle => "Logs",
        Key::ConsoleSubtitle => "Real-time terminal output from the JVM and Minecraft client.",
        Key::ConsoleClear => "Clear",

        Key::SettingsRamTitle => "Memory allocated to the game",
        Key::SettingsRamHint => "Maximum heap size (-Xmx) for Minecraft.",
        Key::SettingsNoInstance => "Create an instance first to adjust its memory.",
        Key::SettingsRamRecommended => "Recommended: {gb} GB",
        Key::SettingsAutoConsole => "Auto-open Logs on launch",
        Key::SettingsVerifyEveryLaunch => "Re-verify game files every launch",
        Key::SettingsJavaPath => "Java path",
        Key::SettingsAutoDetect => "Detect",
        Key::SettingsAutoDetectToast => "Auto-detected Java",
        Key::SettingsJavaDetectNotFound => "No Java {major} installation found",
        Key::SettingsJreTitle => "Download JRE",
        Key::SettingsJreHint => {
            "No Java installation was found. Pick a major version to download from Adoptium:"
        }
        Key::SettingsJreVersion => "Version",
        Key::SettingsJreUrl => "Download URL",
        Key::SettingsJreDownload => "Download",
        Key::SettingsJreDownloading => "Downloading JRE {major} from Adoptium...",
        Key::SettingsJreDownloaded => "Installed JRE {major}",
        Key::SettingsJreDownloadFailed => "Failed to download JRE {major}: {error}",
        Key::SettingsJavaProfilesTitle => "Java profiles",
        Key::SettingsJavaProfilesHint => {
            "Select a Java profile to download a runtime or edit JVM arguments."
        }
        Key::SettingsJavaProfileAdd => "Add Java profile",
        Key::SettingsJavaProfileInstalled => "Installed",
        Key::SettingsJavaProfileMissing => "Not installed",
        Key::SettingsJavaAvailableTitle => "Downloaded runtimes",
        Key::SettingsJavaProfileActive => "Active",
        Key::SettingsJavaProfileUse => "Use",
        Key::SettingsJavaProfileSave => "Save",
        Key::SettingsJavaProfileDelete => "Delete",
        Key::SettingsJavaProfileName => "Profile name",
        Key::SettingsJavaProfileBrowse => "Choose Java executable",
        Key::SettingsJavaProfileBrowseFailed => "Could not open file picker: {error}",
        Key::SettingsJavaProfileMajor => "Java version",
        Key::SettingsJavaProfilePath => "Java executable path",
        Key::SettingsJavaProfilesEmpty => {
            "No Java profiles yet. Add one to download or select a runtime."
        }
        Key::SettingsJvmArgs => "JVM arguments",
        Key::SettingsJvmAuto => "-Xmx is added automatically",
        Key::SettingsWindowSize => "Game window size",
        Key::SettingsWindowSizeHint => "Minecraft window resolution at launch.",
        Key::SettingsWidth => "Width",
        Key::SettingsHeight => "Height",
        Key::SettingsAutoConsoleHint => "Switch to the Logs tab to follow mod download progress.",
        Key::SettingsVerifyEveryLaunchHint => {
            "Hash cached assets, libraries and runtime files again before launching. Slower startup; leave off for faster launches."
        }
        Key::SettingsTitle => "Settings",
        Key::SettingsSubtitle => "Default configuration for Java, memory and launch behaviour.",
        Key::SettingsGroupAppearance => "Appearance",
        Key::SettingsThemeTitle => "App theme",
        Key::SettingsThemeHint => "Choose how Less Launcher looks. Changes apply immediately.",
        Key::SettingsGroupPerformance => "Performance",
        Key::SettingsGroupJava => "Java",
        Key::SettingsGroupDisplay => "Display",
        Key::SettingsGroupLaunch => "Launch",
        Key::SettingsGroupLanguage => "Language",
        Key::SettingsLanguageTitle => "Interface language",
        Key::SettingsLanguageHint => "Choose the display language for Less Launcher.",
        Key::ThemeDark => "Dark",
        Key::ThemeOled => "OLED",
        Key::ThemeLight => "Light",
        Key::InstanceSettingsTitle => "Instance settings",
        Key::InstanceSettingsSubtitle => {
            "Memory, Java, display and launch options for this instance."
        }
        Key::InstanceSettingsBack => "Back",
        Key::InstanceSettingsCrumbInstances => "Instances",
        Key::InstanceSettingsCrumbSettings => "Settings",
        Key::InstanceSettingsMenu => "Instance settings",
        Key::GeneralSettingsTitle => "Settings",
        Key::GeneralSettingsSubtitle => "Launcher-wide preferences.",
        Key::GeneralSectionGeneral => "General",
        Key::GeneralSectionInstances => "Instances",
        Key::GeneralSectionJava => "Java",
        Key::GeneralSectionUpdates => "Updates",
        Key::GeneralSectionAbout => "About",
        Key::GeneralAboutRepository => "GitHub repository",
        Key::GeneralInstancesDefaultRamTitle => "Default memory for new instances",
        Key::GeneralInstancesDefaultRamHint => {
            "Applied when creating a new instance. Existing instances keep their own memory."
        }
        Key::GeneralInstancesWindowSizeTitle => "Default game window size",
        Key::GeneralInstancesWindowSizeHint => "Default resolution for new player profiles.",
        Key::GeneralJavaPathTitle => "Default Java path",
        Key::GeneralJavaPathHint => {
            "Used for new player profiles. Leave empty to detect Java automatically."
        }
        Key::GeneralJavaPathPlaceholder => "Path to java executable",
        Key::GeneralJavaJvmArgsTitle => "Default JVM arguments",
        Key::GeneralJavaJvmArgsHint => {
            "Used for new player profiles. Leave empty to use the recommended defaults."
        }
        Key::GeneralJavaJvmArgsPlaceholder => "-XX:+UseG1GC ...",
        Key::GeneralJavaDetectNotFound => "No Java installation found",
        Key::UpdatesTitle => "Launcher updates",
        Key::UpdatesSubtitle => "Check GitHub Releases for a newer launcher build.",
        Key::UpdatesAutoCheck => "Check for updates automatically",
        Key::UpdatesAutoCheckHint => {
            "Checks on startup and every 24 hours. Updates are never downloaded automatically."
        }
        Key::UpdatesCheckNow => "Check for updates",
        Key::UpdatesChecking => "Checking for updates...",
        Key::UpdatesUpToDate => "You're on the latest version.",
        Key::UpdatesAvailable => {
            "Update {version} is available. Click the update indicator in the title bar to download and install it."
        }
        Key::UpdatesDownloading => "Downloading update... {percent}%",
        Key::UpdatesVerifying => "Verifying update...",
        Key::UpdatesInstalling => "Installing update...",
        Key::UpdatesRestarting => "Restarting to finish the update...",
        Key::UpdatesFailed => "Update check failed: {error}",
        Key::UpdatesIdle => "Not checked yet.",
        Key::UpdatesLastChecked => "Last checked: {time}",
        Key::UpdatesUnavailableDev => "Updates are only available in production builds.",
        Key::UpdatesUnsupported => "Auto-update is not supported on this build.",
        Key::UpdatesFailedToast => "Update failed: {error}",
        Key::UpdateAvailable => "Update available",
        Key::UpdateDownloadingPercent => "Downloading update... {percent}%",
        Key::ReleaseNotesTitle => "What's new in {version}",
        Key::ReleaseNotesSubtitle => "Release notes from the update you just installed.",
        Key::ReleaseNotesGotIt => "Got it",
        Key::ReleaseNotesEmpty => "No release notes were provided for this version.",

        Key::DialogClose => "Close",
        Key::AboutTitle => "About Less Launcher",
        Key::AboutSubtitle => "Version and build information.",
        Key::AboutVersion => "Version",
        Key::AboutBuildEnvironment => "Build environment",
        Key::LogoutConfirmTitle => "Log out?",
        Key::LogoutConfirmSubtitle => "Log out of {name}?",
        Key::LogoutConfirmBody => {
            "You can sign back in to this profile from the onboarding screen. Its instances and settings stay on this device."
        }
        Key::LogoutConfirmAction => "Log out",
        Key::CreateInstanceTitle => "New instance",
        Key::WizardNameLabel => "Name",
        Key::WizardGroupAvailable => "Available",
        Key::WizardGroupComingSoon => "Coming soon",
        Key::WizardComingSoonBadge => "Soon",
        Key::WizardVanillaName => "Vanilla Minecraft",
        Key::WizardFabricName => "Fabric",
        Key::WizardForgeName => "Forge",
        Key::WizardNeoForgeName => "NeoForge",
        Key::WizardOptiFineName => "OptiFine",
        Key::WizardNameRandomize => "Random name",
        Key::WizardLatest => "Latest",
        Key::WizardManifestLoadingShort => "Loading...",
        Key::WizardManifestOfflineShort => "{count} offline",
        Key::WizardManifestOfflineHelp => {
            "No internet connection. Using built-in Minecraft versions."
        }
        Key::WizardPreviewLabel => "Instance preview",
        Key::FieldInstanceName => "Instance name",
        Key::PlaceholderInstanceName => "e.g. Survival 1.21",
        Key::FieldMcVersion => "Minecraft version",
        Key::FieldFabricLoader => "Fabric Loader",
        Key::PlaceholderFabricLoader => "Latest stable (leave empty for auto)",
        Key::FieldForgeLoader => "Forge Loader",
        Key::PlaceholderForgeLoader => "Latest stable (leave empty for auto)",
        Key::FieldNeoForgeLoader => "NeoForge Loader",
        Key::PlaceholderNeoForgeLoader => "Latest stable (leave empty for auto)",
        Key::FieldModLoader => "Mod loader",
        Key::Cancel => "Cancel",
        Key::CreateInstanceSubmit => "Create instance",
        Key::InstanceEdit => "Edit",
        Key::InstanceDelete => "Delete",
        Key::InstanceOpenFolder => "Open folder",
        Key::InstanceMore => "More actions",
        Key::InstanceActions => "Instance actions",
        Key::EditInstanceTitle => "Edit instance",
        Key::EditInstanceSubmit => "Save changes",
        Key::EditInstanceAdvanced => "Advanced",
        Key::EditInstanceAdvancedDefault => "Default",
        Key::FieldInstanceDescription => "Description",
        Key::PlaceholderInstanceDescription => "What is this instance for?",
        Key::FieldAllocatedRam => "Allocated RAM",
        Key::FieldJvmArgsOverride => "Extra JVM arguments",
        Key::PlaceholderJvmArgsOverride => "e.g. -XX:+UseG1GC ...",
        Key::FieldGameArgs => "Extra game arguments",
        Key::PlaceholderGameArgs => "e.g. --fullscreen ...",
        Key::FieldLoaderCurrentUnsupported => "Current loader: {loader} (read-only)",
        Key::EditInstanceVersionLoaderWarning => "Files will be re-verified on next launch.",
        Key::EditInstanceLoaderUnsupported => "Loader {loader} is not supported yet.",
        Key::DeleteInstanceTitle => "Delete instance?",
        Key::DeleteInstanceSubtitle => "This removes the instance record from the active profile.",
        Key::DeleteInstanceBody => "Delete \"{name}\" from this profile?",
        Key::DeleteInstanceFolderToggle => "Also delete game folder",
        Key::DeleteInstanceFolderHint => {
            "Deletes saves, mods, configs and other files in this instance's folder. Shared assets, libraries, versions and runtimes are kept."
        }
        Key::DeleteInstanceConfirm => "Delete instance",
        Key::ToastInstanceUpdated => "Updated instance {name}",
        Key::ToastInstanceDeleted => "Deleted instance {name}",
        Key::ToastInstanceFolderCleanupFailed => {
            "Deleted {name}, but could not remove its folder: {error}"
        }
        Key::ErrInstanceDeleteNotFound => "Instance not found in the active profile.",
        Key::ToastLoggedOut => "Logged out {name}",
        Key::AddAccountTitle => "Add account",
        Key::AddAccountSubtitle => "Create a new profile or connect a Microsoft account.",
        Key::FieldUsername => "Account name",
        Key::PlaceholderUsername => "e.g. Steve_VN",
        Key::AddAccountNoteOffline => "Offline profiles are stored on this device only.",
        Key::AddAccountNoteMicrosoft => {
            "Microsoft sign-in uses the device-code flow; launching shows a code and verification link in Logs."
        }
        Key::AccountKindSwitchHint => "{kind} · click to switch",
        Key::FieldAccountKind => "Account type",

        Key::ErrUsernameEmpty => "Please enter a username.",
        Key::ErrUsernameLength => "Username must be 3 to 16 characters long.",
        Key::ErrUsernameCharacters => "Username may only contain letters, digits and underscores.",
        Key::ErrInstanceNameEmpty => "Enter an instance name.",
        Key::ErrInstanceVersionRequired => "Choose a Minecraft version.",
        Key::ErrInstanceVersionUnsupported => {
            "This Minecraft version isn't supported by the selected provider."
        }
        Key::ErrInstanceProviderUnsupported => "This instance provider isn't available.",
        Key::ErrInstanceWizardArgument => "Please fill in {field}.",
        Key::ErrAccountNameEmpty => "Account name cannot be empty.",
        Key::ToastWelcome => "Welcome {name}!",
        Key::ToastSelected => "Selected: {name}",
        Key::ToastSettingsSaved => "Settings saved",
        Key::ToastLaunched => "Launched {name}",
        Key::ToastStopped => "Game stopped",
        Key::ToastPackQueued => "{name} is already in the download queue",
        Key::ToastPackAdding => "Adding {name} to the download queue...",
        Key::ToastResourceInstalled => "Installed {name}",
        Key::ToastResourceInstallFailed => "Couldn't install {name}: {error}",
        Key::ToastAccountSwitched => "Switched to account {name}",
        Key::ToastInstanceCreated => "Created instance {name}",
        Key::ToastAccountAdded => "Added account {name}",
        Key::ToastLanguageChanged => "Interface language changed",
        Key::InstanceNeverPlayed => "Never played",
        Key::InstanceNewDescription => {
            "New instance created in Less Launcher. You can tune RAM and JVM arguments in Settings."
        }
        Key::NewsTagNew => "NEW",
    }
}
