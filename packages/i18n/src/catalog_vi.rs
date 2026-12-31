use crate::Key;

/// Returns the Vietnamese translation for an i18n key.
///
/// # Arguments
///
/// * `key` - Translation key to look up.
///
/// # Returns
///
/// The static Vietnamese string for `key`.
///
/// # Examples
///
/// ```rust,ignore
/// let text = catalog_vi::get(Key::NavSettings);
/// ```
pub fn get(key: Key) -> &'static str {
    match key {
        Key::WinMinimize => "Thu nhỏ",
        Key::WinMaximize => "Phóng to",
        Key::WinRestore => "Khôi phục",
        Key::WinClose => "Đóng",

        Key::SidebarWorkspace => "Không gian",
        Key::SidebarCollapse => "Thu gọn thanh bên",
        Key::SidebarExpand => "Mở rộng thanh bên",
        Key::NavHome => "Chơi",
        Key::NavInstances => "Phiên bản",
        Key::NavDiscover => "Khám phá",
        Key::NavAccounts => "Tài khoản",
        Key::NavConsole => "Nhật ký",
        Key::NavSettings => "Cài đặt",
        Key::SidebarAccountLabel => "Tài khoản: {name}",
        Key::SidebarAccountAbout => "Giới thiệu",
        Key::SidebarAccountLogout => "Đăng xuất",

        Key::LaunchSelectInstance => "Chọn phiên bản",
        Key::LaunchInstanceCaption => "Phiên bản",
        Key::LaunchNoInstance => "Chưa có phiên bản",
        Key::LaunchStatusIdle => "Sẵn sàng",
        Key::LaunchStatusPreparing => "Đang chuẩn bị...",
        Key::LaunchStatusResources => "Đang tải tài nguyên...",
        Key::LaunchStatusStartingJvm => "Đang khởi chạy JVM...",
        Key::LaunchStatusRunning => "Đang chạy",
        Key::LaunchButtonIdle => "Khởi chạy",
        Key::LaunchButtonPreparing => "Đang chuẩn bị...",
        Key::LaunchButtonResources => "Đang tải...",
        Key::LaunchButtonStartingJvm => "Đang khởi chạy...",
        Key::LaunchButtonRunning => "Dừng",
        Key::LaunchStageIdle => "Sẵn sàng",
        Key::LaunchStagePreparing => "Đang chuẩn bị",
        Key::LaunchStageDownloading => "Đang tải",
        Key::LaunchStageVerifying => "Đang xác minh",
        Key::LaunchStageExtracting => "Đang giải nén",
        Key::LaunchStageInstalling => "Đang cài đặt",
        Key::LaunchStageStarting => "Đang khởi chạy JVM",
        Key::LaunchStageRunning => "Đang chạy",
        Key::LaunchProgressEta => "còn ~{eta}",

        Key::OnboardingUnnamed => "Chưa đặt tên",
        Key::OnboardingSetupBadge => "Thiết lập hồ sơ",
        Key::OnboardingHeadline1 => "Một cái tên.",
        Key::OnboardingHeadline2 => "Một thế giới mới.",
        Key::OnboardingIntro => {
            "Chọn username để tạo hồ sơ người chơi. Bạn có thể thêm tài khoản Microsoft hoặc đổi phiên bản bất cứ lúc nào."
        }
        Key::OnboardingFooter => "Viết bằng Rust · Rune UI",
        Key::OnboardingProfileMeta => "Hồ sơ Offline  ·  Lưu trên máy này",
        Key::OnboardingUsernameLabel => "Username",
        Key::OnboardingUsernamePlaceholder => "Ví dụ: Steve_VN",
        Key::OnboardingUsernameHint => "3–16 ký tự, chỉ gồm chữ cái, chữ số và dấu gạch dưới.",
        Key::OnboardingSubmitLabel => "Tạo hồ sơ và bắt đầu",
        Key::OnboardingSubmitText => "Tạo hồ sơ & bắt đầu",
        Key::OnboardingTitle => "Tạo hồ sơ",
        Key::OnboardingSubtitle => "Nhập username của bạn để bắt đầu.",
        Key::OnboardingFootnote => {
            "Bạn có thể thêm tài khoản Microsoft trong mục Tài khoản sau khi vào ứng dụng."
        }
        Key::OnboardingProfilesTitle => "Hồ sơ đã lưu",
        Key::OnboardingProfilesEmpty => "Chưa có hồ sơ nào. Tạo hồ sơ mới bên dưới.",
        Key::OnboardingProfileOpenLabel => "Mở hồ sơ {name}",
        Key::OnboardingProfileMore => "Thao tác hồ sơ",
        Key::ProfileDeletePermanently => "Xóa vĩnh viễn",
        Key::DeleteProfileTitle => "Xóa vĩnh viễn hồ sơ?",
        Key::DeleteProfileSubtitle => {
            "Hồ sơ này và toàn bộ phiên bản của nó sẽ bị xóa khỏi thiết bị."
        }
        Key::DeleteProfileBody => {
            "Xóa \"{name}\" cùng toàn bộ phiên bản và dữ liệu trên ổ đĩa? Không thể hoàn tác. Assets, thư viện, phiên bản và runtime dùng chung với hồ sơ khác vẫn được giữ lại."
        }
        Key::DeleteProfileConfirm => "Xóa vĩnh viễn",
        Key::ToastProfileDeleted => "Đã xóa hồ sơ {name}",
        Key::ToastProfileCleanupFailed => {
            "Đã xóa hồ sơ {name}, nhưng không thể xóa một số dữ liệu: {error}"
        }
        Key::ErrProfileDeleteNotFound => "Không tìm thấy hồ sơ.",

        Key::HomeNoInstancesTitle => "Hồ sơ này chưa có phiên bản nào",
        Key::HomeNoInstancesBody => "Tạo phiên bản bằng wizard để bắt đầu chơi.",
        Key::HomeCreateInstance => "Tạo phiên bản",
        Key::HomeLastPlayed => "Chơi lần cuối: {when}",
        Key::HomeFolder => "Thư mục",
        Key::HomeCustomize => "Tùy chỉnh",
        Key::HomeFolderToast => "Đang mở thư mục phiên bản...",
        Key::HomeFolderFailed => "Không thể mở thư mục phiên bản: {error}",
        Key::StatRam => "RAM cấp phát",
        Key::StatLoader => "Mod Loader",
        Key::StatPlaytime => "Thời gian chơi",
        Key::StatJava => "Môi trường Java",
        Key::FeedTitle => "Cập nhật & ghi chú",
        Key::FeedCount => "{count} mục",
        Key::QuickTitle => "Chuyển nhanh",
        Key::QuickSeeAll => "Xem tất cả",
        Key::QuickEmpty => "Chưa có phiên bản nào.",
        Key::SelectInstanceLabel => "Chọn {name}",

        Key::InstancesEmpty => "Không tìm thấy phiên bản nào khớp với từ khóa.",
        Key::InstancesEmptyNone => "Hồ sơ này chưa có phiên bản nào. Nhấn Tạo mới để bắt đầu.",
        Key::InstancesTitle => "Phiên bản",
        Key::InstancesSubtitle => "Các phiên bản thuộc hồ sơ {name}.",
        Key::InstancesSearchLabel => "Tìm phiên bản",
        Key::InstancesSearchPlaceholder => "Tìm phiên bản...",
        Key::InstancesCreate => "Tạo mới",
        Key::InstancesSelected => "Đang chọn",
        Key::InstancesChoose => "Chọn",

        Key::DiscoverEmpty => "Không có tài nguyên nào khớp bộ lọc hiện tại.",
        Key::DiscoverTitle => "Khám phá",
        Key::DiscoverSubtitle => "Tài nguyên cho {name} (Minecraft {version} · {loader}).",
        Key::DiscoverNoInstance => "Chọn một phiên bản để xem tài nguyên tương thích.",
        Key::DiscoverSearchLabel => "Tìm tài nguyên",
        Key::DiscoverSearchPlaceholder => "Tìm tài nguyên theo tên...",
        Key::DiscoverInstalled => "Đã cài",
        Key::DiscoverInstall => "Cài đặt",
        Key::DiscoverInstalling => "Đang cài...",
        Key::DiscoverDownloads => "{count} lượt tải",
        Key::DiscoverFollows => "{count} theo dõi",
        Key::DiscoverAuthor => "bởi {author}",
        Key::DiscoverUpdated => "Cập nhật {date}",
        Key::DiscoverProviderLabel => "Nhà cung cấp",
        Key::DiscoverSortLabel => "Sắp xếp",
        Key::DiscoverSortRelevance => "Liên quan",
        Key::DiscoverSortDownloads => "Lượt tải",
        Key::DiscoverSortDatePublished => "Ngày xuất bản",
        Key::DiscoverSortDateUpdated => "Ngày cập nhật",
        Key::DiscoverTypeMod => "Mod",
        Key::DiscoverTypeResourcepack => "Resource pack",
        Key::DiscoverTypeDatapack => "Data pack",
        Key::DiscoverTypeShader => "Shader",
        Key::DiscoverLoading => "Đang tải tài nguyên...",
        Key::DiscoverError => "Không thể tải tài nguyên: {error}",
        Key::DiscoverRetry => "Thử lại",
        Key::DiscoverCurseForgeSoon => {
            "Tích hợp CurseForge sắp ra mắt. Chọn Modrinth để xem tài nguyên."
        }
        Key::DiscoverComingSoon => "Sắp có",
        Key::DiscoverPageInfo => "Trang {page}/{pages}",
        Key::DiscoverResultsRange => "Hiển thị {from}-{to} trong {total}",
        Key::DiscoverSupported => "Hỗ trợ",
        Key::DiscoverNotSupported => "Không hỗ trợ",
        Key::DiscoverPrevious => "Trước",
        Key::DiscoverNext => "Tiếp",
        Key::DiscoverViewGrid => "Lưới",
        Key::DiscoverViewList => "Danh sách",

        Key::AccountsEmpty => "Chưa có tài khoản nào.",
        Key::AccountsTitle => "Tài khoản",
        Key::AccountsSubtitle => "Chuyển đổi giữa tài khoản Microsoft và hồ sơ Offline.",
        Key::AccountsAdd => "Thêm tài khoản",
        Key::AccountsActive => "Đang dùng",
        Key::AccountsChoose => "Chọn",
        Key::AccountsUseLabel => "Dùng tài khoản {name}",

        Key::ConsoleEmpty => "Không có dòng nhật ký nào khớp bộ lọc.",
        Key::ConsoleFilterLabel => "Lọc {level}",
        Key::ConsoleLines => "{count} dòng",
        Key::ConsoleTitle => "Nhật ký",
        Key::ConsoleSubtitle => "Đầu ra terminal thời gian thực từ JVM và Minecraft client.",
        Key::ConsoleClear => "Xóa",

        Key::SettingsRamTitle => "Bộ nhớ cấp cho trò chơi",
        Key::SettingsRamHint => "Dung lượng tối đa (-Xmx) dành cho Minecraft.",
        Key::SettingsNoInstance => "Hãy tạo phiên bản trước để chỉnh bộ nhớ.",
        Key::SettingsRamRecommended => "Khuyên dùng: {gb} GB",
        Key::SettingsAutoConsole => "Tự động mở Nhật ký khi khởi chạy",
        Key::SettingsVerifyEveryLaunch => "Xác minh lại file game mỗi lần khởi chạy",
        Key::SettingsJavaPath => "Đường dẫn Java",
        Key::SettingsAutoDetect => "Tự tìm",
        Key::SettingsAutoDetectToast => "Đã tự động phát hiện Java",
        Key::SettingsJavaDetectNotFound => "Không tìm thấy Java {major}",
        Key::SettingsJreTitle => "Tải JRE",
        Key::SettingsJreHint => "Không tìm thấy Java. Chọn phiên bản major để tải từ Adoptium:",
        Key::SettingsJreVersion => "Phiên bản",
        Key::SettingsJreUrl => "URL tải về",
        Key::SettingsJreDownload => "Tải về",
        Key::SettingsJreDownloading => "Đang tải JRE {major} từ Adoptium...",
        Key::SettingsJreDownloaded => "Đã cài JRE {major}",
        Key::SettingsJreDownloadFailed => "Tải JRE {major} thất bại: {error}",
        Key::SettingsJavaProfilesTitle => "Hồ sơ Java",
        Key::SettingsJavaProfilesHint => "Chọn hồ sơ Java để tải runtime hoặc chỉnh tham số JVM.",
        Key::SettingsJavaProfileAdd => "Thêm hồ sơ Java",
        Key::SettingsJavaProfileInstalled => "Đã cài",
        Key::SettingsJavaProfileMissing => "Chưa cài",
        Key::SettingsJavaAvailableTitle => "Java đã tải sẵn",
        Key::SettingsJavaProfileActive => "Đang dùng",
        Key::SettingsJavaProfileUse => "Sử dụng",
        Key::SettingsJavaProfileSave => "Lưu",
        Key::SettingsJavaProfileDelete => "Xoá",
        Key::SettingsJavaProfileName => "Tên hồ sơ",
        Key::SettingsJavaProfileBrowse => "Chọn file Java",
        Key::SettingsJavaProfileBrowseFailed => "Không mở được hộp thoại chọn file: {error}",
        Key::SettingsJavaProfileMajor => "Phiên bản Java",
        Key::SettingsJavaProfilePath => "Đường dẫn Java",
        Key::SettingsJavaProfilesEmpty => "Chưa có hồ sơ Java. Thêm mới để tải hoặc chọn runtime.",
        Key::SettingsJvmArgs => "Tham số JVM",
        Key::SettingsJvmAuto => "-Xmx được thêm tự động",
        Key::SettingsWindowSize => "Kích thước cửa sổ trò chơi",
        Key::SettingsWindowSizeHint => "Độ phân giải cửa sổ Minecraft khi khởi chạy.",
        Key::SettingsWidth => "Chiều rộng",
        Key::SettingsHeight => "Chiều cao",
        Key::SettingsAutoConsoleHint => "Chuyển sang tab Nhật ký để theo dõi tiến trình tải mod.",
        Key::SettingsVerifyEveryLaunchHint => {
            "Băm lại assets, thư viện và runtime đã cache trước khi chạy. Khởi động chậm hơn; tắt để khởi động nhanh."
        }
        Key::SettingsTitle => "Cài đặt",
        Key::SettingsSubtitle => "Cấu hình mặc định cho Java, bộ nhớ và trải nghiệm khởi chạy.",
        Key::SettingsGroupAppearance => "Giao diện",
        Key::SettingsThemeTitle => "Giao diện ứng dụng",
        Key::SettingsThemeHint => "Chọn giao diện hiển thị của Less Launcher. Thay đổi áp dụng ngay.",
        Key::SettingsGroupPerformance => "Hiệu năng",
        Key::SettingsGroupJava => "Java",
        Key::SettingsGroupDisplay => "Hiển thị",
        Key::SettingsGroupLaunch => "Khởi chạy",
        Key::SettingsGroupLanguage => "Ngôn ngữ",
        Key::SettingsLanguageTitle => "Ngôn ngữ giao diện",
        Key::SettingsLanguageHint => "Chọn ngôn ngữ hiển thị của Less Launcher.",
        Key::ThemeDark => "Tối",
        Key::ThemeOled => "OLED",
        Key::ThemeLight => "Sáng",
        Key::InstanceSettingsTitle => "Cài đặt phiên bản",
        Key::InstanceSettingsSubtitle => "Bộ nhớ, Java, hiển thị và khởi chạy cho phiên bản này.",
        Key::InstanceSettingsBack => "Quay lại",
        Key::InstanceSettingsCrumbInstances => "Phiên bản",
        Key::InstanceSettingsCrumbSettings => "Cài đặt",
        Key::InstanceSettingsMenu => "Cài đặt phiên bản",
        Key::GeneralSettingsTitle => "Cài đặt",
        Key::GeneralSettingsSubtitle => "Cài đặt chung cho toàn bộ launcher.",
        Key::GeneralSectionGeneral => "Chung",
        Key::GeneralSectionInstances => "Phiên bản",
        Key::GeneralSectionJava => "Java",
        Key::GeneralSectionUpdates => "Cập nhật",
        Key::GeneralSectionAbout => "Giới thiệu",
        Key::GeneralAboutRepository => "Kho GitHub",
        Key::GeneralInstancesDefaultRamTitle => "Bộ nhớ mặc định cho phiên bản mới",
        Key::GeneralInstancesDefaultRamHint => {
            "Áp dụng khi tạo phiên bản mới. Các phiên bản hiện có giữ nguyên bộ nhớ riêng."
        }
        Key::GeneralInstancesWindowSizeTitle => "Kích thước cửa sổ trò chơi mặc định",
        Key::GeneralInstancesWindowSizeHint => "Độ phân giải mặc định cho hồ sơ người chơi mới.",
        Key::GeneralJavaPathTitle => "Đường dẫn Java mặc định",
        Key::GeneralJavaPathHint => {
            "Dùng cho hồ sơ người chơi mới. Để trống để tự động phát hiện Java."
        }
        Key::GeneralJavaPathPlaceholder => "Đường dẫn tới tệp java",
        Key::GeneralJavaJvmArgsTitle => "Tham số JVM mặc định",
        Key::GeneralJavaJvmArgsHint => {
            "Dùng cho hồ sơ người chơi mới. Để trống để dùng giá trị mặc định khuyến nghị."
        }
        Key::GeneralJavaJvmArgsPlaceholder => "-XX:+UseG1GC ...",
        Key::GeneralJavaDetectNotFound => "Không tìm thấy bản cài Java",
        Key::UpdatesTitle => "Cập nhật launcher",
        Key::UpdatesSubtitle => "Kiểm tra GitHub Releases để tìm bản launcher mới hơn.",
        Key::UpdatesAutoCheck => "Tự động kiểm tra cập nhật",
        Key::UpdatesAutoCheckHint => {
            "Kiểm tra khi khởi động và mỗi 24 giờ. Bản cập nhật không bao giờ được tự động tải."
        }
        Key::UpdatesCheckNow => "Kiểm tra cập nhật",
        Key::UpdatesChecking => "Đang kiểm tra cập nhật...",
        Key::UpdatesUpToDate => "Bạn đang dùng phiên bản mới nhất.",
        Key::UpdatesAvailable => {
            "Đã có bản cập nhật {version}. Bấm biểu tượng cập nhật trên thanh tiêu đề để tải về và cài đặt."
        }
        Key::UpdatesDownloading => "Đang tải bản cập nhật... {percent}%",
        Key::UpdatesVerifying => "Đang xác minh bản cập nhật...",
        Key::UpdatesInstalling => "Đang cài đặt bản cập nhật...",
        Key::UpdatesRestarting => "Đang khởi động lại để hoàn tất cập nhật...",
        Key::UpdatesFailed => "Kiểm tra cập nhật thất bại: {error}",
        Key::UpdatesIdle => "Chưa kiểm tra.",
        Key::UpdatesLastChecked => "Kiểm tra lần cuối: {time}",
        Key::UpdatesUnavailableDev => "Cập nhật chỉ khả dụng trên bản build production.",
        Key::UpdatesUnsupported => "Tự động cập nhật không được hỗ trợ trên bản build này.",
        Key::UpdatesFailedToast => "Cập nhật thất bại: {error}",
        Key::UpdateAvailable => "Có cập nhật mới",
        Key::UpdateDownloadingPercent => "Đang tải cập nhật... {percent}%",
        Key::ReleaseNotesTitle => "Có gì mới trong {version}",
        Key::ReleaseNotesSubtitle => "Ghi chú phát hành của bản cập nhật bạn vừa cài.",
        Key::ReleaseNotesGotIt => "Đã hiểu",
        Key::ReleaseNotesEmpty => "Không có ghi chú phát hành cho phiên bản này.",

        Key::DialogClose => "Đóng",
        Key::AboutTitle => "Giới thiệu Less Launcher",
        Key::AboutSubtitle => "Thông tin phiên bản và bản build.",
        Key::AboutVersion => "Phiên bản",
        Key::AboutBuildEnvironment => "Môi trường build",
        Key::LogoutConfirmTitle => "Đăng xuất?",
        Key::LogoutConfirmSubtitle => "Đăng xuất khỏi {name}?",
        Key::LogoutConfirmBody => {
            "Bạn có thể đăng nhập lại hồ sơ này từ màn hình bắt đầu. Các phiên bản và cài đặt của hồ sơ vẫn được giữ trên thiết bị."
        }
        Key::LogoutConfirmAction => "Đăng xuất",
        Key::CreateInstanceTitle => "Tạo phiên bản mới",
        Key::WizardNameLabel => "Tên",
        Key::WizardGroupAvailable => "Có sẵn",
        Key::WizardGroupComingSoon => "Sắp có",
        Key::WizardComingSoonBadge => "Sắp có",
        Key::WizardVanillaName => "Minecraft Vanilla",
        Key::WizardFabricName => "Fabric",
        Key::WizardForgeName => "Forge",
        Key::WizardNeoForgeName => "NeoForge",
        Key::WizardOptiFineName => "OptiFine",
        Key::WizardNameRandomize => "Tên ngẫu nhiên",
        Key::WizardLatest => "Mới nhất",
        Key::WizardManifestLoadingShort => "Đang tải...",
        Key::WizardManifestOfflineShort => "{count} bản offline",
        Key::WizardManifestOfflineHelp => {
            "Không có kết nối mạng. Đang dùng danh sách phiên bản Minecraft có sẵn."
        }
        Key::WizardPreviewLabel => "Xem trước phiên bản",
        Key::FieldInstanceName => "Tên phiên bản",
        Key::PlaceholderInstanceName => "Ví dụ: Survival 1.21",
        Key::FieldMcVersion => "Phiên bản Minecraft",
        Key::FieldFabricLoader => "Fabric Loader",
        Key::PlaceholderFabricLoader => "Bản ổn định mới nhất (để trống để tự động)",
        Key::FieldForgeLoader => "Forge Loader",
        Key::PlaceholderForgeLoader => "Bản ổn định mới nhất (để trống để tự động)",
        Key::FieldNeoForgeLoader => "NeoForge Loader",
        Key::PlaceholderNeoForgeLoader => "Bản ổn định mới nhất (để trống để tự động)",
        Key::FieldModLoader => "Mod loader",
        Key::Cancel => "Hủy",
        Key::CreateInstanceSubmit => "Tạo phiên bản",
        Key::InstanceEdit => "Sửa",
        Key::InstanceDelete => "Xóa",
        Key::InstanceOpenFolder => "Mở thư mục",
        Key::InstanceMore => "Thêm thao tác",
        Key::InstanceActions => "Thao tác phiên bản",
        Key::EditInstanceTitle => "Sửa phiên bản",
        Key::EditInstanceSubmit => "Lưu thay đổi",
        Key::EditInstanceAdvanced => "Nâng cao",
        Key::EditInstanceAdvancedDefault => "Mặc định",
        Key::FieldInstanceDescription => "Mô tả",
        Key::PlaceholderInstanceDescription => "Phiên bản này dùng để làm gì?",
        Key::FieldAllocatedRam => "RAM cấp phát",
        Key::FieldJvmArgsOverride => "Tham số JVM bổ sung",
        Key::PlaceholderJvmArgsOverride => "Ví dụ: -XX:+UseG1GC ...",
        Key::FieldGameArgs => "Tham số game bổ sung",
        Key::PlaceholderGameArgs => "Ví dụ: --fullscreen ...",
        Key::FieldLoaderCurrentUnsupported => "Loader hiện tại: {loader} (chỉ đọc)",
        Key::EditInstanceVersionLoaderWarning => "File sẽ được xác minh lại ở lần chạy tới.",
        Key::EditInstanceLoaderUnsupported => "Loader {loader} chưa được hỗ trợ.",
        Key::DeleteInstanceTitle => "Xóa phiên bản?",
        Key::DeleteInstanceSubtitle => "Thao tác này xóa phiên bản khỏi hồ sơ đang dùng.",
        Key::DeleteInstanceBody => "Xóa \"{name}\" khỏi hồ sơ này?",
        Key::DeleteInstanceFolderToggle => "Xóa cả thư mục game",
        Key::DeleteInstanceFolderHint => {
            "Xóa saves, mods, cấu hình và các file khác trong thư mục phiên bản này. Assets, thư viện, phiên bản và runtime dùng chung vẫn được giữ lại."
        }
        Key::DeleteInstanceConfirm => "Xóa phiên bản",
        Key::ToastInstanceUpdated => "Đã cập nhật phiên bản {name}",
        Key::ToastInstanceDeleted => "Đã xóa phiên bản {name}",
        Key::ToastInstanceFolderCleanupFailed => {
            "Đã xóa {name}, nhưng không thể xóa thư mục: {error}"
        }
        Key::ErrInstanceDeleteNotFound => "Không tìm thấy phiên bản trong hồ sơ đang dùng.",
        Key::ToastLoggedOut => "Đã đăng xuất {name}",
        Key::AddAccountTitle => "Thêm tài khoản",
        Key::AddAccountSubtitle => "Tạo hồ sơ mới hoặc kết nối tài khoản Microsoft.",
        Key::FieldUsername => "Tên tài khoản",
        Key::PlaceholderUsername => "Ví dụ: Steve_VN",
        Key::AddAccountNoteOffline => "Hồ sơ Offline chỉ lưu trên thiết bị này.",
        Key::AddAccountNoteMicrosoft => {
            "Đăng nhập Microsoft dùng luồng device-code; khi khởi chạy, mã và liên kết xác minh sẽ hiện trong Nhật ký."
        }
        Key::AccountKindSwitchHint => "{kind} · nhấn để chuyển",
        Key::FieldAccountKind => "Loại tài khoản",

        Key::ErrUsernameEmpty => "Vui lòng nhập username.",
        Key::ErrUsernameLength => "Username phải có từ 3 đến 16 ký tự.",
        Key::ErrUsernameCharacters => "Username chỉ được gồm chữ cái, chữ số và dấu gạch dưới.",
        Key::ErrInstanceNameEmpty => "Nhập tên phiên bản.",
        Key::ErrInstanceVersionRequired => "Vui lòng chọn phiên bản Minecraft.",
        Key::ErrInstanceVersionUnsupported => {
            "Phiên bản Minecraft này không được nhà cung cấp hỗ trợ."
        }
        Key::ErrInstanceProviderUnsupported => "Nhà cung cấp phiên bản này không khả dụng.",
        Key::ErrInstanceWizardArgument => "Vui lòng nhập {field}.",
        Key::ErrAccountNameEmpty => "Tên tài khoản không được để trống.",
        Key::ToastWelcome => "Chào mừng {name}!",
        Key::ToastSelected => "Đã chọn: {name}",
        Key::ToastSettingsSaved => "Đã lưu cài đặt",
        Key::ToastLaunched => "Đã khởi chạy {name}",
        Key::ToastStopped => "Đã dừng trò chơi",
        Key::ToastPackQueued => "{name} đã có trong hàng đợi tải",
        Key::ToastPackAdding => "Đang thêm {name} vào hàng đợi tải...",
        Key::ToastResourceInstalled => "Đã cài {name}",
        Key::ToastResourceInstallFailed => "Không thể cài {name}: {error}",
        Key::ToastAccountSwitched => "Đã chuyển sang tài khoản {name}",
        Key::ToastInstanceCreated => "Đã tạo phiên bản {name}",
        Key::ToastAccountAdded => "Đã thêm tài khoản {name}",
        Key::ToastLanguageChanged => "Đã chuyển ngôn ngữ giao diện",
        Key::InstanceNeverPlayed => "Chưa chơi",
        Key::InstanceNewDescription => {
            "Phiên bản mới được tạo trong Less Launcher. Có thể tinh chỉnh RAM và tham số JVM trong Cài đặt."
        }
        Key::NewsTagNew => "MỚI",
    }
}
