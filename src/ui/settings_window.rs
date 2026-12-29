use crate::config::{AppSettings, ThemeMode, TranslationWindowLayout, TranslatorProvider};
use crate::error::{AppError, Result};
#[cfg(windows)]
use std::sync::{Mutex, OnceLock};

const SETTINGS_CLIENT_WIDTH: i32 = 704;
const SETTINGS_CLIENT_HEIGHT: i32 = 506;
const SETTINGS_MARGIN: i32 = 18;
const SETTINGS_FOOTER_BUTTON_Y: i32 =
    SETTINGS_CLIENT_HEIGHT - SETTINGS_MARGIN - crate::ui::theme::CONTROL_HEIGHT;
const GOOGLE_NOTICE_TEXT: &str = "Google 使用内置免 Key 翻译，无需填写 Base URL、模型或 API Key。";
const API_KEY_PLACEHOLDER_TEXT: &str = "********";

#[cfg(windows)]
const ID_PROFILE_LIST: i32 = 3101;
#[cfg(windows)]
const ID_NAME: i32 = 3102;
#[cfg(windows)]
const ID_BASE_URL: i32 = 3104;
#[cfg(windows)]
const ID_MODEL: i32 = 3105;
#[cfg(windows)]
const ID_API_KEY: i32 = 3106;
#[cfg(windows)]
const ID_TIMEOUT: i32 = 3107;
#[cfg(windows)]
const ID_HOTKEY: i32 = 3108;
#[cfg(windows)]
const ID_GOOGLE_NOTICE: i32 = 3110;
#[cfg(windows)]
const ID_BASE_URL_LABEL: i32 = 3111;
#[cfg(windows)]
const ID_MODEL_LABEL: i32 = 3112;
#[cfg(windows)]
const ID_API_KEY_LABEL: i32 = 3113;
#[cfg(windows)]
const ID_TIMEOUT_LABEL: i32 = 3114;
#[cfg(windows)]
const ID_NAME_LABEL: i32 = 3115;
#[cfg(windows)]
const ID_API_KEY_VISIBILITY: isize = 3116;
#[cfg(windows)]
const ID_AUTO_START: i32 = 3117;
#[cfg(windows)]
const ID_VERSION_LABEL: i32 = 3118;
#[cfg(windows)]
const ID_CHECK_UPDATE: isize = 3119;
#[cfg(windows)]
const ID_TEST_STATUS: i32 = 3120;
#[cfg(windows)]
const ID_TEST_PROFILE: isize = 3121;
#[cfg(windows)]
const ID_DICTIONARY_ENABLED: i32 = 3122;
#[cfg(windows)]
const ID_DICTIONARY_STATUS: i32 = 3123;
#[cfg(windows)]
const ID_WINDOW_LAYOUT: i32 = 3125;
#[cfg(windows)]
const ID_DOWNLOAD_DICTIONARY: isize = 3124;
#[cfg(windows)]
const ID_GENERAL_TAB: i32 = 3126;
#[cfg(windows)]
const ID_SERVICE_TAB: i32 = 3135;
#[cfg(windows)]
mod outbound;
#[cfg(windows)]
const ID_OUTBOUND_TAB: i32 = 3138;
#[cfg(windows)]
const TABS: [i32; 3] = [ID_GENERAL_TAB, ID_SERVICE_TAB, ID_OUTBOUND_TAB];
#[cfg(windows)]
const ID_THEME: i32 = 3136;
#[cfg(windows)]
const ID_THEME_LABEL: i32 = 3137;
#[cfg(windows)]
const SETTINGS_PAGE_SLOT: windows::Win32::UI::WindowsAndMessaging::WINDOW_LONG_PTR_INDEX =
    windows::Win32::UI::WindowsAndMessaging::WINDOW_LONG_PTR_INDEX(0);
#[cfg(windows)]
const ID_STARTUP_TITLE: i32 = 3127;
#[cfg(windows)]
const ID_WINDOW_TITLE: i32 = 3128;
#[cfg(windows)]
const ID_DICTIONARY_TITLE: i32 = 3129;
#[cfg(windows)]
const ID_HOTKEY_LABEL: i32 = 3130;
#[cfg(windows)]
const ID_WINDOW_LAYOUT_LABEL: i32 = 3131;
#[cfg(windows)]
const ID_WINDOW_LAYOUT_HINT: i32 = 3132;
#[cfg(windows)]
const ID_PROFILE_TITLE: i32 = 3133;
#[cfg(windows)]
const ID_DETAIL_TITLE: i32 = 3134;
#[cfg(windows)]
const DICTIONARY_STATUS_TIMER: usize = 1;
#[cfg(windows)]
const EM_SET_PASSWORD_CHAR: u32 = 0x00CC;
#[cfg(windows)]
const EM_SETREADONLY: u32 = 0x00CF;
#[cfg(windows)]
const ID_NEW_PROFILE: isize = 3001;
#[cfg(windows)]
const ID_DELETE_PROFILE: isize = 3002;
#[cfg(windows)]
const ID_SET_DEFAULT: isize = 3003;
#[cfg(windows)]
const ID_SAVE: isize = 3004;
#[cfg(windows)]
const ID_CANCEL: isize = 3005;
#[cfg(windows)]
pub const WM_SETTINGS_SAVED: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 40;
#[cfg(windows)]
const WM_PROFILE_TEST_FINISHED: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 41;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsViewModel {
    pub profiles: Vec<SettingsProfileListItem>,
    pub selected_profile: SettingsProfileDetail,
    pub hotkey: String,
    pub clipboard_capture_enabled: bool,
    pub copy_wait_ms: u64,
    pub auto_start_enabled: bool,
    pub version_text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsProfileListItem {
    pub id: String,
    pub label: String,
    pub selected: bool,
    pub default: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsProfileDetail {
    pub id: String,
    pub name: String,
    pub provider: TranslatorProvider,
    pub base_url: String,
    pub model: String,
    pub has_api_key: bool,
    pub timeout_secs: u64,
    pub can_delete: bool,
    pub name_editable: bool,
    pub network_fields_visible: bool,
    pub network_fields_enabled: bool,
    pub google_notice_visible: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsProfileDetailUpdate {
    pub id: String,
    pub name: String,
    pub provider: TranslatorProvider,
    pub base_url: String,
    pub model: String,
    pub api_key: SettingsApiKeyUpdate,
    pub timeout_secs: u64,
    pub hotkey: String,
    pub copy_wait_ms: u64,
    pub auto_start_enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsApiKeyUpdate {
    Preserve,
    Clear,
    Replace(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsProfileDetailControl {
    NameLabel,
    NameInput,
    BaseUrlLabel,
    BaseUrlInput,
    ModelLabel,
    ModelInput,
    ApiKeyLabel,
    ApiKeyInput,
    TimeoutLabel,
    TimeoutInput,
    GoogleNotice,
    TestStatus,
    TestAction,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsProfileTestState {
    Idle,
    Testing,
    Success { latency_ms: u128 },
    Failure,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettingsProfileDetailControlState {
    pub control: SettingsProfileDetailControl,
    pub visible: bool,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsEditAction {
    NewProfile,
    DeleteProfile(String),
    SetDefault(String),
    SelectProfile(String),
}

pub fn app_version_text() -> String {
    format!("ait v{}", env!("CARGO_PKG_VERSION"))
}

pub fn settings_api_key_input_text(has_api_key: bool) -> &'static str {
    if has_api_key {
        API_KEY_PLACEHOLDER_TEXT
    } else {
        ""
    }
}

pub fn settings_api_key_update_from_input(
    existing_encrypted_api_key: Option<String>,
    input: &str,
) -> SettingsApiKeyUpdate {
    if input == API_KEY_PLACEHOLDER_TEXT && existing_encrypted_api_key.is_some() {
        SettingsApiKeyUpdate::Preserve
    } else if input.trim().is_empty() {
        SettingsApiKeyUpdate::Clear
    } else {
        SettingsApiKeyUpdate::Replace(input.to_string())
    }
}

pub fn hotkey_capture_text(vk: u32, modifiers: crate::hotkey::Modifiers) -> Option<String> {
    if !modifiers.any() {
        return None;
    }

    let key = match vk {
        0x30..=0x39 => crate::hotkey::KeyCode::Char(char::from_u32(vk)?),
        0x41..=0x5A => crate::hotkey::KeyCode::Char(char::from_u32(vk)?),
        0x70..=0x87 => crate::hotkey::KeyCode::Function((vk - 0x70 + 1) as u8),
        0x10 | 0x11 | 0x12 | 0x1B | 0x5B | 0x5C => return None,
        _ => return None,
    };

    Some(crate::hotkey::Hotkey { modifiers, key }.to_string())
}

pub fn settings_profile_test_status_text(state: SettingsProfileTestState) -> String {
    match state {
        SettingsProfileTestState::Idle => String::new(),
        SettingsProfileTestState::Testing => "正在测试…".to_string(),
        SettingsProfileTestState::Success { latency_ms } => {
            format!("连接成功 ({latency_ms} ms)")
        }
        SettingsProfileTestState::Failure => "测试失败，请查看提示".to_string(),
    }
}

pub fn settings_profile_test_button_text(state: SettingsProfileTestState) -> &'static str {
    if state == SettingsProfileTestState::Testing {
        "测试中…"
    } else {
        "测试连接"
    }
}

pub fn settings_profile_test_api_key(input: &str, saved_api_key: Option<&str>) -> Result<String> {
    let api_key = if input == API_KEY_PLACEHOLDER_TEXT {
        saved_api_key.unwrap_or_default()
    } else {
        input
    };
    if api_key.trim().is_empty() {
        return Err(AppError::Config("请填写 API Key".to_string()));
    }
    Ok(api_key.to_string())
}

pub fn validate_settings_profile_test_fields(
    base_url: &str,
    model: &str,
    timeout_secs: u64,
) -> Result<()> {
    if base_url.trim().is_empty() {
        return Err(AppError::Config("请填写 Base URL".to_string()));
    }
    if model.trim().is_empty() {
        return Err(AppError::Config("请填写模型".to_string()));
    }
    if timeout_secs == 0 {
        return Err(AppError::Config("超时秒数必须大于 0".to_string()));
    }
    Ok(())
}

pub fn settings_profile_detail_control_states(
    profile: &SettingsProfileDetail,
) -> Vec<SettingsProfileDetailControlState> {
    let network_visible = profile.network_fields_visible;
    let network_enabled = profile.network_fields_enabled;
    vec![
        SettingsProfileDetailControlState {
            control: SettingsProfileDetailControl::NameLabel,
            visible: profile.name_editable,
            enabled: profile.name_editable,
        },
        SettingsProfileDetailControlState {
            control: SettingsProfileDetailControl::NameInput,
            visible: profile.name_editable,
            enabled: profile.name_editable,
        },
        SettingsProfileDetailControlState {
            control: SettingsProfileDetailControl::BaseUrlLabel,
            visible: network_visible,
            enabled: network_enabled,
        },
        SettingsProfileDetailControlState {
            control: SettingsProfileDetailControl::BaseUrlInput,
            visible: network_visible,
            enabled: network_enabled,
        },
        SettingsProfileDetailControlState {
            control: SettingsProfileDetailControl::ModelLabel,
            visible: network_visible,
            enabled: network_enabled,
        },
        SettingsProfileDetailControlState {
            control: SettingsProfileDetailControl::ModelInput,
            visible: network_visible,
            enabled: network_enabled,
        },
        SettingsProfileDetailControlState {
            control: SettingsProfileDetailControl::ApiKeyLabel,
            visible: network_visible,
            enabled: network_enabled,
        },
        SettingsProfileDetailControlState {
            control: SettingsProfileDetailControl::ApiKeyInput,
            visible: network_visible,
            enabled: network_enabled,
        },
        SettingsProfileDetailControlState {
            control: SettingsProfileDetailControl::TimeoutLabel,
            visible: network_visible,
            enabled: network_enabled,
        },
        SettingsProfileDetailControlState {
            control: SettingsProfileDetailControl::TimeoutInput,
            visible: network_visible,
            enabled: network_enabled,
        },
        SettingsProfileDetailControlState {
            control: SettingsProfileDetailControl::GoogleNotice,
            visible: profile.google_notice_visible,
            enabled: true,
        },
        SettingsProfileDetailControlState {
            control: SettingsProfileDetailControl::TestStatus,
            visible: network_visible,
            enabled: true,
        },
        SettingsProfileDetailControlState {
            control: SettingsProfileDetailControl::TestAction,
            visible: network_visible,
            enabled: network_enabled,
        },
    ]
}

pub fn settings_profile_detail_control_rect(
    control: SettingsProfileDetailControl,
) -> SettingsControlRect {
    const DETAIL_INPUT_X: i32 = 370;
    const DETAIL_INPUT_WIDTH: i32 = 316;
    const API_KEY_VISIBILITY_GAP: i32 = 12;
    const API_KEY_VISIBILITY_WIDTH: i32 = 52;
    const API_KEY_INPUT_WIDTH: i32 =
        DETAIL_INPUT_WIDTH - API_KEY_VISIBILITY_GAP - API_KEY_VISIBILITY_WIDTH;

    match control {
        SettingsProfileDetailControl::NameLabel => SettingsControlRect {
            x: 266,
            y: 110,
            width: 90,
            height: 24,
        },
        SettingsProfileDetailControl::NameInput => SettingsControlRect {
            x: DETAIL_INPUT_X,
            y: 104,
            width: DETAIL_INPUT_WIDTH,
            height: crate::ui::theme::CONTROL_HEIGHT,
        },
        SettingsProfileDetailControl::BaseUrlLabel => SettingsControlRect {
            x: 266,
            y: 156,
            width: 90,
            height: 24,
        },
        SettingsProfileDetailControl::BaseUrlInput => SettingsControlRect {
            x: DETAIL_INPUT_X,
            y: 150,
            width: DETAIL_INPUT_WIDTH,
            height: crate::ui::theme::CONTROL_HEIGHT,
        },
        SettingsProfileDetailControl::ModelLabel => SettingsControlRect {
            x: 266,
            y: 202,
            width: 90,
            height: 24,
        },
        SettingsProfileDetailControl::ModelInput => SettingsControlRect {
            x: DETAIL_INPUT_X,
            y: 196,
            width: DETAIL_INPUT_WIDTH,
            height: crate::ui::theme::CONTROL_HEIGHT,
        },
        SettingsProfileDetailControl::ApiKeyLabel => SettingsControlRect {
            x: 266,
            y: 248,
            width: 90,
            height: 24,
        },
        SettingsProfileDetailControl::ApiKeyInput => SettingsControlRect {
            x: DETAIL_INPUT_X,
            y: 242,
            width: API_KEY_INPUT_WIDTH,
            height: crate::ui::theme::CONTROL_HEIGHT,
        },
        SettingsProfileDetailControl::TimeoutLabel => SettingsControlRect {
            x: 266,
            y: 294,
            width: 90,
            height: 24,
        },
        SettingsProfileDetailControl::TimeoutInput => SettingsControlRect {
            x: DETAIL_INPUT_X,
            y: 288,
            width: DETAIL_INPUT_WIDTH,
            height: crate::ui::theme::CONTROL_HEIGHT,
        },
        SettingsProfileDetailControl::GoogleNotice => SettingsControlRect {
            x: 266,
            y: 104,
            width: 420,
            height: 60,
        },
        SettingsProfileDetailControl::TestStatus => SettingsControlRect {
            x: 266,
            y: 340,
            width: 286,
            height: 24,
        },
        SettingsProfileDetailControl::TestAction => SettingsControlRect {
            x: 574,
            y: 334,
            width: 112,
            height: crate::ui::theme::CONTROL_HEIGHT,
        },
    }
}

pub fn settings_profile_detail_hidden_rect() -> SettingsControlRect {
    SettingsControlRect {
        x: -32000,
        y: -32000,
        width: 0,
        height: 0,
    }
}

pub fn settings_edit_child_rect(
    id: usize,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
) -> SettingsControlRect {
    if crate::ui::edit::is_modern_edit(id) {
        let rect = crate::ui::edit::modern_edit_child_rect(x, y, width, height);
        SettingsControlRect {
            x: rect.x,
            y: rect.y,
            width: rect.width,
            height: rect.height,
        }
    } else {
        SettingsControlRect {
            x,
            y,
            width,
            height,
        }
    }
}

pub fn apply_settings_edit_action(
    settings: &mut AppSettings,
    action: SettingsEditAction,
) -> Result<String> {
    match action {
        SettingsEditAction::NewProfile => Ok(settings.add_custom_profile().id),
        SettingsEditAction::DeleteProfile(id) => {
            settings.delete_profile(&id)?;
            Ok(settings.default_profile_id.clone())
        }
        SettingsEditAction::SetDefault(id) => {
            settings.set_default_profile(&id)?;
            Ok(id)
        }
        SettingsEditAction::SelectProfile(id) => {
            if settings.profile_by_id(&id).is_none() {
                return Err(AppError::Config("翻译配置不存在".to_string()));
            }
            Ok(id)
        }
    }
}

pub fn apply_settings_detail_update(
    settings: &mut AppSettings,
    update: SettingsProfileDetailUpdate,
) -> Result<()> {
    let hotkey = update.hotkey.parse::<crate::hotkey::Hotkey>()?.to_string();
    settings.hotkey = hotkey;

    let profile = settings
        .profile_by_id_mut(&update.id)
        .ok_or_else(|| AppError::Config("翻译配置不存在".to_string()))?;
    profile.name = update.name.trim().to_string();
    if profile.name.is_empty() {
        profile.name = profile.provider.display_name().to_string();
    }
    if profile.provider == TranslatorProvider::Google {
        profile.base_url.clear();
        profile.model.clear();
        profile.set_api_key(None)?;
        profile.timeout_secs = 0;
    } else {
        profile.base_url = update.base_url;
        profile.model = update.model;
        match update.api_key {
            SettingsApiKeyUpdate::Preserve => {}
            SettingsApiKeyUpdate::Clear => profile.set_api_key(None)?,
            SettingsApiKeyUpdate::Replace(api_key) => profile.set_api_key(Some(&api_key))?,
        }
        profile.timeout_secs = update.timeout_secs.max(1);
    }
    Ok(())
}

impl SettingsViewModel {
    pub fn from_settings_with_selected_and_auto_start(
        settings: &AppSettings,
        selected_profile_id: &str,
        auto_start_enabled: bool,
    ) -> Self {
        let selected = settings
            .profile_by_id(selected_profile_id)
            .or_else(|| settings.profile_by_id(&settings.default_profile_id))
            .or_else(|| settings.translator_profiles.first())
            .expect("settings always contain profiles after normalization");
        let is_google = selected.provider == TranslatorProvider::Google;
        let (base_url, model, has_api_key, timeout_secs) = if is_google {
            (String::new(), String::new(), false, 0)
        } else {
            (
                selected.base_url.clone(),
                selected.model.clone(),
                selected.has_api_key(),
                selected.timeout_secs,
            )
        };
        Self {
            profiles: settings
                .translator_profiles
                .iter()
                .map(|profile| SettingsProfileListItem {
                    id: profile.id.clone(),
                    label: profile_list_label(profile, profile.id == settings.default_profile_id),
                    selected: profile.id == selected.id,
                    default: profile.id == settings.default_profile_id,
                })
                .collect(),
            selected_profile: SettingsProfileDetail {
                id: selected.id.clone(),
                name: selected.name.clone(),
                provider: selected.provider,
                base_url,
                model,
                has_api_key,
                timeout_secs,
                can_delete: !is_google,
                name_editable: !is_google,
                network_fields_visible: !is_google,
                network_fields_enabled: !is_google,
                google_notice_visible: is_google,
            },
            hotkey: settings.hotkey.clone(),
            clipboard_capture_enabled: settings.clipboard_capture.enabled,
            copy_wait_ms: settings.clipboard_capture.copy_wait_ms,
            auto_start_enabled,
            version_text: app_version_text(),
        }
    }

    pub fn from_settings_with_selected(settings: &AppSettings, selected_profile_id: &str) -> Self {
        Self::from_settings_with_selected_and_auto_start(settings, selected_profile_id, false)
    }
}

fn profile_list_label(profile: &crate::config::TranslatorProfile, is_default: bool) -> String {
    if is_default {
        format!("{}（默认）", profile.name)
    } else {
        profile.name.clone()
    }
}

impl From<&AppSettings> for SettingsViewModel {
    fn from(settings: &AppSettings) -> Self {
        Self::from_settings_with_selected(settings, &settings.default_profile_id)
    }
}

#[cfg(windows)]
pub struct SettingsWindow;

#[cfg(windows)]
impl SettingsWindow {
    pub fn open(
        settings: &AppSettings,
        owner_hwnd: windows::Win32::Foundation::HWND,
    ) -> Result<()> {
        Self::open_with_hotkey_issues(settings, owner_hwnd, Default::default())
    }

    pub(crate) fn open_with_hotkey_issues(
        settings: &AppSettings,
        owner_hwnd: windows::Win32::Foundation::HWND,
        issues: crate::hotkey::HotkeyIssues,
    ) -> Result<()> {
        use windows::Win32::Foundation::GetLastError;
        use windows::Win32::Graphics::Gdi::{
            GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint,
        };
        use windows::Win32::UI::WindowsAndMessaging::{
            CreateWindowExW, GWLP_USERDATA, GetCursorPos, GetSystemMetrics, IDC_ARROW, IsWindow,
            LoadCursorW, RegisterClassW, SM_CXICON, SM_CYICON, SW_RESTORE, SW_SHOW,
            SetForegroundWindow, SetWindowLongPtrW, ShowWindow, WINDOW_EX_STYLE, WNDCLASSW,
            WS_CAPTION, WS_OVERLAPPED, WS_SYSMENU,
        };
        use windows::core::PCWSTR;

        if let Some(existing_hwnd) = {
            let registry = settings_window_registry().lock().unwrap();
            registry.existing_if_alive()
        } {
            let hwnd = windows::Win32::Foundation::HWND(existing_hwnd as *mut core::ffi::c_void);
            if unsafe { IsWindow(Some(hwnd)).as_bool() } {
                unsafe {
                    let _ = ShowWindow(hwnd, SW_RESTORE);
                    let _ = ShowWindow(hwnd, SW_SHOW);
                    let _ = SetForegroundWindow(hwnd);
                }
                return Ok(());
            }
        }

        let auto_start_enabled = crate::startup::is_auto_start_enabled().unwrap_or_else(|err| {
            tracing::warn!(error = %err, "read startup setting failed");
            false
        });
        let view_model = SettingsViewModel::from_settings_with_selected_and_auto_start(
            settings,
            &settings.default_profile_id,
            auto_start_enabled,
        );
        let layout = settings_window_layout();
        let class_name = wide("ait_settings_window");
        unsafe {
            let class = WNDCLASSW {
                lpfnWndProc: Some(default_wnd_proc),
                cbWndExtra: std::mem::size_of::<isize>() as i32,
                lpszClassName: PCWSTR(class_name.as_ptr()),
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                hIcon: crate::ui::icon::load_app_icon(
                    GetSystemMetrics(SM_CXICON),
                    GetSystemMetrics(SM_CYICON),
                ),
                hbrBackground: Default::default(),
                ..Default::default()
            };
            let atom = RegisterClassW(&class);
            if !can_continue_after_register_class(atom, GetLastError()) {
                return Err(AppError::Windows("注册设置窗口类失败".to_string()));
            }

            let mut cursor = windows::Win32::Foundation::POINT::default();
            let _ = GetCursorPos(&mut cursor);
            let monitor = MonitorFromPoint(cursor, MONITOR_DEFAULTTONEAREST);
            let mut monitor_info = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            let _ = GetMonitorInfoW(monitor, &mut monitor_info);
            let work = monitor_info.rcWork;
            // Size the client area explicitly so the title bar and window frame
            // cannot consume the footer's bottom padding.
            let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU;
            let mut window_rect = windows::Win32::Foundation::RECT {
                right: crate::ui::theme::scale(SETTINGS_CLIENT_WIDTH),
                bottom: crate::ui::theme::scale(SETTINGS_CLIENT_HEIGHT),
                ..Default::default()
            };
            windows::Win32::UI::WindowsAndMessaging::AdjustWindowRectEx(
                &mut window_rect,
                style,
                false,
                WINDOW_EX_STYLE::default(),
            )
            .map_err(|err| AppError::Windows(format!("计算设置窗口尺寸失败: {err}")))?;
            let window_width = window_rect.right - window_rect.left;
            let window_height = window_rect.bottom - window_rect.top;
            let (x, y) = settings_window_center_position(
                (work.left, work.top, work.right, work.bottom),
                (window_width, window_height),
            );

            let hwnd = CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                PCWSTR(class_name.as_ptr()),
                PCWSTR(
                    wide(if crate::paths::is_portable() {
                        "ait 设置（便携模式：API Key 明文保存）"
                    } else {
                        "ait 设置"
                    })
                    .as_ptr(),
                ),
                style,
                x,
                y,
                window_width,
                window_height,
                Some(owner_hwnd),
                None,
                None,
                None,
            )
            .map_err(|err| AppError::Windows(format!("创建设置窗口失败: {err}")))?;
            struct SettingsWindowInitGuard(windows::Win32::Foundation::HWND);
            impl Drop for SettingsWindowInitGuard {
                fn drop(&mut self) {
                    unsafe {
                        let _ = windows::Win32::UI::WindowsAndMessaging::DestroyWindow(self.0);
                    }
                }
            }
            let init_guard = SettingsWindowInitGuard(hwnd);
            let settings_ptr = Box::into_raw(Box::new(settings.clone()));
            let _ = SetWindowLongPtrW(hwnd, GWLP_USERDATA, settings_ptr as isize);

            create_settings_tabs(hwnd)?;
            let startup_title = match (issues.selection, issues.outbound) {
                (true, true) => "选区翻译和外译快捷键均不可用，请在「常规」和「外译」中分别更换",
                (true, false) => "选区翻译快捷键不可用，请更换组合键或解除占用后保存",
                _ => "启动与快捷键",
            };
            create_section_title(hwnd, startup_title, 18, 74, 668, ID_STARTUP_TITLE)?;
            create_section_title(hwnd, "翻译窗口", 18, 154, 240, ID_WINDOW_TITLE)?;
            create_section_title(hwnd, "本地词典", 18, 320, 240, ID_DICTIONARY_TITLE)?;
            create_static_with_id(
                hwnd,
                "快捷键",
                layout.hotkey_label.x,
                layout.hotkey_label.y,
                layout.hotkey_label.width,
                layout.hotkey_label.height,
                ID_HOTKEY_LABEL,
            )?;
            let hotkey_edit = create_edit(
                hwnd,
                &view_model.hotkey,
                layout.hotkey.x,
                layout.hotkey.y,
                layout.hotkey.width,
                layout.hotkey.height,
                false,
                ID_HOTKEY,
            )?;
            set_hotkey_capture_mode(hotkey_edit)?;
            create_checkbox(
                hwnd,
                "开机自动启动",
                layout.auto_start.x,
                layout.auto_start.y,
                layout.auto_start.width,
                layout.auto_start.height,
                ID_AUTO_START,
            )?;
            set_checkbox_checked(hwnd, ID_AUTO_START, view_model.auto_start_enabled)?;
            create_static_with_id(
                hwnd,
                "窗口布局",
                layout.window_layout_label.x,
                layout.window_layout_label.y,
                layout.window_layout_label.width,
                layout.window_layout_label.height,
                ID_WINDOW_LAYOUT_LABEL,
            )?;
            create_window_layout_combo(hwnd, layout.window_layout, settings.window.layout)?;
            let layout_hint = create_static_with_id(
                hwnd,
                "拖动分隔条调整，双击恢复 1:1",
                layout.window_layout.x,
                226,
                480,
                24,
                ID_WINDOW_LAYOUT_HINT,
            )?;
            crate::ui::font::apply_secondary_font(layout_hint)?;
            create_static_with_id(hwnd, "外观主题", 18, 270, 90, 24, ID_THEME_LABEL)?;
            create_choice_combo(
                hwnd,
                SettingsControlRect {
                    x: 128,
                    y: 264,
                    width: 300,
                    height: 180,
                },
                ID_THEME,
                ThemeMode::OPTIONS.iter().map(|mode| mode.label()),
                settings.theme.index(),
            )?;

            create_section_title(
                hwnd,
                "翻译配置",
                layout.profile_title.x,
                layout.profile_title.y,
                layout.profile_title.width,
                ID_PROFILE_TITLE,
            )?;
            create_section_title(
                hwnd,
                "配置详情",
                layout.detail_title.x,
                layout.detail_title.y,
                layout.detail_title.width,
                ID_DETAIL_TITLE,
            )?;
            let profile_list = create_listbox(
                hwnd,
                layout.profile_list.x,
                layout.profile_list.y,
                layout.profile_list.width,
                layout.profile_list.height,
                ID_PROFILE_LIST,
            )?;
            reset_profile_list(profile_list, &view_model)?;
            create_button(
                hwnd,
                "新增",
                layout.new_profile.x,
                layout.new_profile.y,
                layout.new_profile.width,
                layout.new_profile.height,
                ID_NEW_PROFILE,
            )?;
            let delete_button = create_button(
                hwnd,
                "删除",
                layout.delete_profile.x,
                layout.delete_profile.y,
                layout.delete_profile.width,
                layout.delete_profile.height,
                ID_DELETE_PROFILE,
            )?;
            create_button(
                hwnd,
                "设为默认",
                layout.set_default_profile.x,
                layout.set_default_profile.y,
                layout.set_default_profile.width,
                layout.set_default_profile.height,
                ID_SET_DEFAULT,
            )?;

            create_checkbox(
                hwnd,
                "优先使用本地英汉词典",
                layout.dictionary_switch.x,
                layout.dictionary_switch.y,
                layout.dictionary_switch.width,
                layout.dictionary_switch.height,
                ID_DICTIONARY_ENABLED,
            )?;
            set_checkbox_checked(hwnd, ID_DICTIONARY_ENABLED, settings.dictionary_enabled)?;
            let dictionary_status = create_static_with_id(
                hwnd,
                "",
                layout.dictionary_status.x,
                layout.dictionary_status.y,
                layout.dictionary_status.width,
                layout.dictionary_status.height,
                ID_DICTIONARY_STATUS,
            )?;
            crate::ui::font::apply_secondary_font(dictionary_status)?;
            create_button(
                hwnd,
                "下载词典",
                layout.dictionary_download.x,
                layout.dictionary_download.y,
                layout.dictionary_download.width,
                layout.dictionary_download.height,
                ID_DOWNLOAD_DICTIONARY,
            )?;
            refresh_dictionary_status(hwnd)?;
            if windows::Win32::UI::WindowsAndMessaging::SetTimer(
                Some(hwnd),
                DICTIONARY_STATUS_TIMER,
                500,
                None,
            ) == 0
            {
                return Err(AppError::Windows("创建词典状态计时器失败".to_string()));
            }

            let name_label_rect =
                settings_profile_detail_control_rect(SettingsProfileDetailControl::NameLabel);
            create_static_with_id(
                hwnd,
                "名称",
                name_label_rect.x,
                name_label_rect.y,
                name_label_rect.width,
                name_label_rect.height,
                ID_NAME_LABEL,
            )?;
            let name_rect =
                settings_profile_detail_control_rect(SettingsProfileDetailControl::NameInput);
            create_edit(
                hwnd,
                &view_model.selected_profile.name,
                name_rect.x,
                name_rect.y,
                name_rect.width,
                name_rect.height,
                false,
                ID_NAME,
            )?;
            let base_url_label_rect =
                settings_profile_detail_control_rect(SettingsProfileDetailControl::BaseUrlLabel);
            create_static_with_id(
                hwnd,
                "Base URL",
                base_url_label_rect.x,
                base_url_label_rect.y,
                base_url_label_rect.width,
                base_url_label_rect.height,
                ID_BASE_URL_LABEL,
            )?;
            let base_url_rect =
                settings_profile_detail_control_rect(SettingsProfileDetailControl::BaseUrlInput);
            create_edit(
                hwnd,
                &view_model.selected_profile.base_url,
                base_url_rect.x,
                base_url_rect.y,
                base_url_rect.width,
                base_url_rect.height,
                false,
                ID_BASE_URL,
            )?;
            let model_label_rect =
                settings_profile_detail_control_rect(SettingsProfileDetailControl::ModelLabel);
            create_static_with_id(
                hwnd,
                "模型",
                model_label_rect.x,
                model_label_rect.y,
                model_label_rect.width,
                model_label_rect.height,
                ID_MODEL_LABEL,
            )?;
            let model_rect =
                settings_profile_detail_control_rect(SettingsProfileDetailControl::ModelInput);
            create_edit(
                hwnd,
                &view_model.selected_profile.model,
                model_rect.x,
                model_rect.y,
                model_rect.width,
                model_rect.height,
                false,
                ID_MODEL,
            )?;
            let api_key_label_rect =
                settings_profile_detail_control_rect(SettingsProfileDetailControl::ApiKeyLabel);
            create_static_with_id(
                hwnd,
                "API Key",
                api_key_label_rect.x,
                api_key_label_rect.y,
                api_key_label_rect.width,
                api_key_label_rect.height,
                ID_API_KEY_LABEL,
            )?;
            let api_key_rect =
                settings_profile_detail_control_rect(SettingsProfileDetailControl::ApiKeyInput);
            create_edit(
                hwnd,
                settings_api_key_input_text(view_model.selected_profile.has_api_key),
                api_key_rect.x,
                api_key_rect.y,
                api_key_rect.width,
                api_key_rect.height,
                true,
                ID_API_KEY,
            )?;
            let api_key_visibility_button = create_button(
                hwnd,
                "显示",
                api_key_rect.x + api_key_rect.width + 12,
                api_key_rect.y,
                52,
                api_key_rect.height,
                ID_API_KEY_VISIBILITY,
            )?;
            let timeout_label_rect =
                settings_profile_detail_control_rect(SettingsProfileDetailControl::TimeoutLabel);
            create_static_with_id(
                hwnd,
                "超时（秒）",
                timeout_label_rect.x,
                timeout_label_rect.y,
                timeout_label_rect.width,
                timeout_label_rect.height,
                ID_TIMEOUT_LABEL,
            )?;
            let timeout_rect =
                settings_profile_detail_control_rect(SettingsProfileDetailControl::TimeoutInput);
            create_edit(
                hwnd,
                &view_model.selected_profile.timeout_secs.to_string(),
                timeout_rect.x,
                timeout_rect.y,
                timeout_rect.width,
                timeout_rect.height,
                false,
                ID_TIMEOUT,
            )?;
            let google_notice_rect =
                settings_profile_detail_control_rect(SettingsProfileDetailControl::GoogleNotice);
            create_static_with_id(
                hwnd,
                GOOGLE_NOTICE_TEXT,
                google_notice_rect.x,
                google_notice_rect.y,
                google_notice_rect.width,
                google_notice_rect.height,
                ID_GOOGLE_NOTICE,
            )?;
            let test_status_rect =
                settings_profile_detail_control_rect(SettingsProfileDetailControl::TestStatus);
            create_static_with_id(
                hwnd,
                &settings_profile_test_status_text(SettingsProfileTestState::Idle),
                test_status_rect.x,
                test_status_rect.y,
                test_status_rect.width,
                test_status_rect.height,
                ID_TEST_STATUS,
            )?;
            let test_action_rect =
                settings_profile_detail_control_rect(SettingsProfileDetailControl::TestAction);
            create_button(
                hwnd,
                settings_profile_test_button_text(SettingsProfileTestState::Idle),
                test_action_rect.x,
                test_action_rect.y,
                test_action_rect.width,
                test_action_rect.height,
                ID_TEST_PROFILE,
            )?;
            apply_profile_detail_ui_state(hwnd, &view_model.selected_profile);
            let _ = windows::Win32::UI::Input::KeyboardAndMouse::EnableWindow(
                delete_button,
                view_model.selected_profile.can_delete,
            );
            let _ = windows::Win32::UI::Input::KeyboardAndMouse::EnableWindow(
                api_key_visibility_button,
                view_model.selected_profile.has_api_key,
            );
            let version_label = create_static_with_id(
                hwnd,
                &view_model.version_text,
                layout.version.x,
                layout.version.y,
                layout.version.width,
                layout.version.height,
                ID_VERSION_LABEL,
            )?;
            crate::ui::font::apply_secondary_font(version_label)?;
            create_button(
                hwnd,
                "检查更新",
                layout.update_action.x,
                layout.update_action.y,
                layout.update_action.width,
                layout.update_action.height,
                ID_CHECK_UPDATE,
            )?;
            outbound::create_page(hwnd, settings, issues.outbound)?;
            create_button(
                hwnd,
                "保存",
                layout.save_action.x,
                layout.save_action.y,
                layout.save_action.width,
                layout.save_action.height,
                ID_SAVE,
            )?;
            create_button(
                hwnd,
                "取消",
                layout.cancel_action.x,
                layout.cancel_action.y,
                layout.cancel_action.width,
                layout.cancel_action.height,
                ID_CANCEL,
            )?;
            let focus = if issues.selection {
                Some(hotkey_edit)
            } else if issues.outbound {
                SetWindowLongPtrW(hwnd, SETTINGS_PAGE_SLOT, 2);
                Some(control(control(hwnd, outbound::PAGE)?, ID_HOTKEY)?)
            } else {
                None
            };
            refresh_settings_page(hwnd)?;
            {
                let mut registry = settings_window_registry().lock().unwrap();
                registry.set(hwnd.0 as isize);
            }
            std::mem::forget(init_guard);
            crate::ui::theme::initialize_window(hwnd);
            let _ = ShowWindow(hwnd, SW_SHOW);
            if let Some(edit) = focus {
                let _ = SetForegroundWindow(hwnd);
                let _ = windows::Win32::UI::Input::KeyboardAndMouse::SetFocus(Some(edit));
            }
        }

        tracing::info!(?view_model, "open settings window");
        Ok(())
    }
}

pub fn settings_window_center_position(
    work_area: (i32, i32, i32, i32),
    window_size: (i32, i32),
) -> (i32, i32) {
    let (left, top, right, bottom) = work_area;
    let (width, height) = window_size;
    let x = left + ((right - left - width) / 2).max(0);
    let y = top + ((bottom - top - height) / 2).max(0);
    (x, y)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettingsControlRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettingsWindowLayout {
    pub hotkey_label: SettingsControlRect,
    pub hotkey: SettingsControlRect,
    pub auto_start: SettingsControlRect,
    pub window_layout_label: SettingsControlRect,
    pub window_layout: SettingsControlRect,
    pub separator: SettingsControlRect,
    pub profile_title: SettingsControlRect,
    pub detail_title: SettingsControlRect,
    pub profile_list: SettingsControlRect,
    pub new_profile: SettingsControlRect,
    pub delete_profile: SettingsControlRect,
    pub set_default_profile: SettingsControlRect,
    pub name: SettingsControlRect,
    pub dictionary_switch: SettingsControlRect,
    pub dictionary_status: SettingsControlRect,
    pub dictionary_download: SettingsControlRect,
    pub version: SettingsControlRect,
    pub update_action: SettingsControlRect,
    pub save_action: SettingsControlRect,
    pub cancel_action: SettingsControlRect,
}

pub fn settings_window_layout() -> SettingsWindowLayout {
    SettingsWindowLayout {
        hotkey_label: SettingsControlRect {
            x: 18,
            y: 110,
            width: 90,
            height: 24,
        },
        hotkey: SettingsControlRect {
            x: 128,
            y: 104,
            width: 220,
            height: crate::ui::theme::CONTROL_HEIGHT,
        },
        auto_start: SettingsControlRect {
            x: 380,
            y: 104,
            width: 180,
            height: crate::ui::theme::CONTROL_HEIGHT,
        },
        window_layout_label: SettingsControlRect {
            x: 18,
            y: 190,
            width: 90,
            height: 24,
        },
        window_layout: SettingsControlRect {
            x: 128,
            y: 184,
            width: 300,
            height: 180,
        },
        separator: SettingsControlRect {
            x: SETTINGS_MARGIN,
            y: SETTINGS_FOOTER_BUTTON_Y - SETTINGS_MARGIN - 1,
            width: SETTINGS_CLIENT_WIDTH - 2 * SETTINGS_MARGIN,
            height: 1,
        },
        profile_title: SettingsControlRect {
            x: 18,
            y: 74,
            width: 120,
            height: 22,
        },
        detail_title: SettingsControlRect {
            x: 266,
            y: 74,
            width: 420,
            height: 22,
        },
        profile_list: SettingsControlRect {
            x: 18,
            y: 104,
            width: 220,
            height: 218,
        },
        new_profile: SettingsControlRect {
            x: 18,
            y: 334,
            width: 64,
            height: crate::ui::theme::CONTROL_HEIGHT,
        },
        delete_profile: SettingsControlRect {
            x: 90,
            y: 334,
            width: 68,
            height: crate::ui::theme::CONTROL_HEIGHT,
        },
        set_default_profile: SettingsControlRect {
            x: 166,
            y: 334,
            width: 72,
            height: crate::ui::theme::CONTROL_HEIGHT,
        },
        name: SettingsControlRect {
            x: 370,
            y: 104,
            width: 316,
            height: crate::ui::theme::CONTROL_HEIGHT,
        },
        dictionary_switch: SettingsControlRect {
            x: 128,
            y: 350,
            width: 280,
            height: crate::ui::theme::CONTROL_HEIGHT,
        },
        dictionary_status: SettingsControlRect {
            x: 128,
            y: 393,
            width: 160,
            height: 24,
        },
        dictionary_download: SettingsControlRect {
            x: 304,
            y: 388,
            width: 112,
            height: crate::ui::theme::CONTROL_HEIGHT,
        },
        version: SettingsControlRect {
            x: SETTINGS_MARGIN,
            y: SETTINGS_FOOTER_BUTTON_Y + (crate::ui::theme::CONTROL_HEIGHT - 24) / 2,
            width: 96,
            height: 24,
        },
        update_action: SettingsControlRect {
            x: 130,
            y: SETTINGS_FOOTER_BUTTON_Y,
            width: 88,
            height: crate::ui::theme::CONTROL_HEIGHT,
        },
        save_action: SettingsControlRect {
            x: SETTINGS_CLIENT_WIDTH - SETTINGS_MARGIN - 2 * 72 - 8,
            y: SETTINGS_FOOTER_BUTTON_Y,
            width: 72,
            height: crate::ui::theme::CONTROL_HEIGHT,
        },
        cancel_action: SettingsControlRect {
            x: SETTINGS_CLIENT_WIDTH - SETTINGS_MARGIN - 72,
            y: SETTINGS_FOOTER_BUTTON_Y,
            width: 72,
            height: crate::ui::theme::CONTROL_HEIGHT,
        },
    }
}

#[cfg(windows)]
fn create_settings_tabs(hwnd: windows::Win32::Foundation::HWND) -> Result<()> {
    create_button(
        hwnd,
        "常规",
        SETTINGS_MARGIN,
        SETTINGS_MARGIN,
        104,
        crate::ui::theme::CONTROL_HEIGHT,
        ID_GENERAL_TAB as isize,
    )?;
    create_button(
        hwnd,
        "翻译服务",
        130,
        SETTINGS_MARGIN,
        128,
        crate::ui::theme::CONTROL_HEIGHT,
        ID_SERVICE_TAB as isize,
    )?;
    create_button(
        hwnd,
        "外译",
        266,
        SETTINGS_MARGIN,
        104,
        crate::ui::theme::CONTROL_HEIGHT,
        ID_OUTBOUND_TAB as isize,
    )?;
    Ok(())
}

#[cfg(windows)]
fn service_page_selected(hwnd: windows::Win32::Foundation::HWND) -> bool {
    unsafe {
        windows::Win32::UI::WindowsAndMessaging::GetWindowLongPtrW(hwnd, SETTINGS_PAGE_SLOT) == 1
    }
}

#[cfg(windows)]
fn refresh_settings_page(hwnd: windows::Win32::Foundation::HWND) -> Result<()> {
    use windows::Win32::UI::WindowsAndMessaging::{
        GWLP_USERDATA, GetWindowLongPtrW, SW_HIDE, SW_SHOW, ShowWindow,
    };

    let page = unsafe { GetWindowLongPtrW(hwnd, SETTINGS_PAGE_SLOT) } as usize;
    for (index, id) in TABS.into_iter().enumerate() {
        let role = if index == page {
            crate::ui::button::ButtonRole::SelectedTab
        } else {
            crate::ui::button::ButtonRole::Ghost
        };
        crate::ui::button::set_button_role(control(hwnd, id)?, role);
    }
    let general_controls = [
        ID_STARTUP_TITLE,
        ID_HOTKEY_LABEL,
        ID_HOTKEY,
        ID_AUTO_START,
        ID_WINDOW_TITLE,
        ID_WINDOW_LAYOUT_LABEL,
        ID_WINDOW_LAYOUT,
        ID_WINDOW_LAYOUT_HINT,
        ID_THEME,
        ID_THEME_LABEL,
        ID_DICTIONARY_TITLE,
        ID_DICTIONARY_ENABLED,
        ID_DICTIONARY_STATUS,
        ID_DOWNLOAD_DICTIONARY as i32,
    ];
    let service_controls = [
        ID_PROFILE_TITLE,
        ID_DETAIL_TITLE,
        ID_PROFILE_LIST,
        ID_NEW_PROFILE as i32,
        ID_DELETE_PROFILE as i32,
        ID_SET_DEFAULT as i32,
    ];
    for (ids, visible) in [
        (&general_controls[..], page == 0),
        (&service_controls[..], page == 1),
        (&[outbound::PAGE][..], page == 2),
    ] {
        for &id in ids {
            unsafe {
                let _ = ShowWindow(control(hwnd, id)?, if visible { SW_SHOW } else { SW_HIDE });
            }
        }
    }
    let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *const AppSettings;
    if ptr.is_null() {
        return Err(AppError::Config("设置窗口状态缺失".to_string()));
    }
    let profile_id = selected_profile_id(hwnd)?;
    let vm = SettingsViewModel::from_settings_with_selected(unsafe { &*ptr }, &profile_id);
    // Keep current edits intact; switching pages must not reload field text.
    apply_profile_detail_ui_state(hwnd, &vm.selected_profile);
    Ok(())
}

#[cfg(windows)]
fn create_section_title(
    hwnd: windows::Win32::Foundation::HWND,
    text: &str,
    x: i32,
    y: i32,
    width: i32,
    id: i32,
) -> Result<()> {
    let title = create_static_with_id(hwnd, text, x, y, width, 24, id)?;
    crate::ui::font::apply_heading_font(title)
}

#[cfg(windows)]
fn scaled_settings_rect(rect: SettingsControlRect) -> SettingsControlRect {
    SettingsControlRect {
        x: crate::ui::theme::scale(rect.x),
        y: crate::ui::theme::scale(rect.y),
        width: crate::ui::theme::scale(rect.width),
        height: crate::ui::theme::scale(rect.height),
    }
}

pub fn settings_static_text_uses_window_background(control_id: usize) -> bool {
    matches!(control_id, 0 | 3110..=3115 | 3118 | 3120 | 3123 | 3127..=3134 | 3137)
}

#[cfg(windows)]
struct ProfileTestMessage {
    profile_id: String,
    result: Result<u128>,
}

#[cfg(windows)]
#[derive(Default)]
struct SettingsWindowRegistry {
    hwnd: Option<isize>,
}

#[cfg(windows)]
impl SettingsWindowRegistry {
    fn existing_if_alive(&self) -> Option<isize> {
        let hwnd = self.hwnd?;
        if is_window_alive(hwnd) {
            Some(hwnd)
        } else {
            None
        }
    }

    fn set(&mut self, hwnd: isize) {
        self.hwnd = Some(hwnd);
    }

    fn clear_if_current(&mut self, hwnd: isize) {
        if self.hwnd == Some(hwnd) {
            self.hwnd = None;
        }
    }
}

#[cfg(windows)]
fn settings_window_registry() -> &'static Mutex<SettingsWindowRegistry> {
    static REGISTRY: OnceLock<Mutex<SettingsWindowRegistry>> = OnceLock::new();
    REGISTRY.get_or_init(|| Mutex::new(SettingsWindowRegistry::default()))
}

#[cfg(windows)]
pub(crate) fn handle_dialog_message(
    msg: &mut windows::Win32::UI::WindowsAndMessaging::MSG,
) -> bool {
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        GetFocus, IsWindowEnabled, SetFocus, VK_END, VK_ESCAPE, VK_HOME, VK_LEFT, VK_RETURN,
        VK_RIGHT,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        IsChild, IsDialogMessageW, PostMessageW, WM_COMMAND, WM_KEYDOWN,
    };

    let hwnd = settings_window_registry()
        .lock()
        .unwrap()
        .existing_if_alive()
        .map(|raw| windows::Win32::Foundation::HWND(raw as *mut core::ffi::c_void));
    let Some(hwnd) = hwnd else { return false };
    let belongs_to_window = msg.hwnd == hwnd || unsafe { IsChild(hwnd, msg.hwnd).as_bool() };
    if belongs_to_window && msg.message == WM_KEYDOWN {
        let focused = unsafe { GetFocus() };
        let focused_id = unsafe { windows::Win32::UI::WindowsAndMessaging::GetDlgCtrlID(focused) };
        let key = msg.wParam.0 as u16;
        if let Some(index) = TABS.iter().position(|&id| id == focused_id)
            && [VK_LEFT.0, VK_RIGHT.0, VK_HOME.0, VK_END.0].contains(&key)
        {
            let target = match key {
                k if k == VK_HOME.0 => ID_GENERAL_TAB,
                k if k == VK_END.0 => ID_OUTBOUND_TAB,
                k if k == VK_LEFT.0 => TABS[index.saturating_sub(1)],
                _ => TABS[(index + 1).min(TABS.len() - 1)],
            };
            if let Ok(button) = control(hwnd, target) {
                unsafe {
                    let _ = SetFocus(Some(button));
                    let _ =
                        PostMessageW(Some(hwnd), WM_COMMAND, WPARAM(target as usize), LPARAM(0));
                }
            }
            return true;
        }
        let command = match key {
            key if key == VK_RETURN.0 => {
                let id = focused_id;
                if settings_button_role(id as usize).is_some()
                    || crate::ui::checkbox::is_modern_checkbox(id as usize)
                {
                    if !unsafe { IsWindowEnabled(focused).as_bool() } {
                        return true;
                    }
                    Some(id as isize)
                } else {
                    Some(ID_SAVE)
                }
            }
            key if key == VK_ESCAPE.0 => Some(ID_CANCEL),
            _ => None,
        };
        if let Some(command) = command {
            unsafe {
                let target = if outbound::is_action(command as usize) {
                    control(hwnd, outbound::PAGE).unwrap_or(hwnd)
                } else {
                    hwnd
                };
                let _ = PostMessageW(
                    Some(target),
                    WM_COMMAND,
                    WPARAM(command as usize),
                    LPARAM(0),
                );
            }
            return true;
        }
    }
    unsafe { IsDialogMessageW(hwnd, msg).as_bool() }
}

#[cfg(windows)]
pub fn can_continue_after_register_class(
    atom: u16,
    last_error: windows::Win32::Foundation::WIN32_ERROR,
) -> bool {
    use windows::Win32::Foundation::ERROR_CLASS_ALREADY_EXISTS;

    atom != 0 || last_error == ERROR_CLASS_ALREADY_EXISTS
}

#[cfg(windows)]
unsafe extern "system" fn default_wnd_proc(
    hwnd: windows::Win32::Foundation::HWND,
    msg: u32,
    wparam: windows::Win32::Foundation::WPARAM,
    lparam: windows::Win32::Foundation::LPARAM,
) -> windows::Win32::Foundation::LRESULT {
    use windows::Win32::Foundation::LRESULT;
    use windows::Win32::UI::WindowsAndMessaging::{
        DefWindowProcW, DestroyWindow, GWLP_USERDATA, GetWindowLongPtrW, SetWindowLongPtrW,
        WM_CLOSE, WM_COMMAND, WM_CTLCOLOREDIT, WM_CTLCOLORSTATIC, WM_DRAWITEM, WM_MEASUREITEM,
        WM_NCDESTROY, WM_PAINT,
    };

    if let Some(result) = crate::ui::theme::handle_message(hwnd, msg, wparam) {
        return result;
    }
    if msg == windows::Win32::UI::WindowsAndMessaging::WM_TIMER
        && wparam.0 == DICTIONARY_STATUS_TIMER
    {
        if let Err(err) = refresh_dictionary_status(hwnd) {
            tracing::warn!(error = %err, "refresh dictionary status failed");
        }
        return LRESULT(0);
    }
    if msg == WM_PROFILE_TEST_FINISHED {
        let ptr = lparam.0 as *mut ProfileTestMessage;
        if !ptr.is_null() {
            let message = unsafe { Box::from_raw(ptr) };
            if let Err(err) = unsafe { finish_profile_test(hwnd, &message) } {
                tracing::warn!(error = %err, "finish profile test failed");
            }
        }
        return LRESULT(0);
    }
    if msg == WM_CLOSE {
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
        return LRESULT(0);
    }
    if msg == WM_COMMAND {
        let command = wparam.0 & 0xffff;
        let notification = (wparam.0 >> 16) & 0xffff;
        if let Some(index) = TABS.iter().position(|&id| id == command as i32)
            && notification == windows::Win32::UI::WindowsAndMessaging::BN_CLICKED as usize
        {
            unsafe {
                SetWindowLongPtrW(hwnd, SETTINGS_PAGE_SLOT, index as isize);
            }
            if let Err(err) = refresh_settings_page(hwnd) {
                tracing::warn!(error = %err, "switch settings page failed");
            }
            return LRESULT(0);
        }
        if matches!(command as i32, ID_WINDOW_LAYOUT | ID_THEME) {
            use windows::Win32::UI::WindowsAndMessaging::{CBN_CLOSEUP, CBN_DROPDOWN};
            if notification == CBN_DROPDOWN as usize || notification == CBN_CLOSEUP as usize {
                let combo = windows::Win32::Foundation::HWND(lparam.0 as _);
                crate::ui::combo::set_combo_dropped(combo, notification == CBN_DROPDOWN as usize);
                unsafe {
                    if notification == CBN_DROPDOWN as usize {
                        crate::ui::combo::prepare_modern_combo_dropdown(combo);
                    }
                    crate::ui::combo::invalidate_modern_combo_for_child(hwnd, combo);
                }
            }
            return LRESULT(0);
        }
        if command == ID_PROFILE_LIST as usize
            && notification == windows::Win32::UI::WindowsAndMessaging::LBN_SELCHANGE as usize
        {
            if let Err(err) = unsafe { load_selected_profile_into_window(hwnd) } {
                tracing::warn!(error = %err, "select settings profile failed");
            }
            return LRESULT(0);
        }
        if (command == ID_AUTO_START as usize || command == ID_DICTIONARY_ENABLED as usize)
            && notification == windows::Win32::UI::WindowsAndMessaging::BN_CLICKED as usize
        {
            if let Err(err) = toggle_checkbox_checked(hwnd, command as i32) {
                tracing::warn!(error = %err, "toggle settings checkbox failed");
            }
            return LRESULT(0);
        }
        if command == ID_NEW_PROFILE as usize {
            if let Err(err) =
                unsafe { edit_settings_profiles(hwnd, SettingsEditAction::NewProfile) }
            {
                tracing::warn!(error = %err, "create settings profile failed");
            }
            return LRESULT(0);
        }
        if command == ID_DELETE_PROFILE as usize {
            match selected_profile_id(hwnd).and_then(|id| unsafe {
                edit_settings_profiles(hwnd, SettingsEditAction::DeleteProfile(id))
            }) {
                Ok(_) => {}
                Err(err) => unsafe {
                    show_message(hwnd, "删除失败", &err.to_string());
                },
            }
            return LRESULT(0);
        }
        if command == ID_SET_DEFAULT as usize {
            match selected_profile_id(hwnd).and_then(|id| unsafe {
                edit_settings_profiles(hwnd, SettingsEditAction::SetDefault(id))
            }) {
                Ok(_) => {}
                Err(err) => unsafe {
                    show_message(hwnd, "设置失败", &err.to_string());
                },
            }
            return LRESULT(0);
        }
        if command == ID_API_KEY_VISIBILITY as usize {
            if let Err(err) = unsafe { toggle_api_key_visibility(hwnd) } {
                tracing::warn!(error = %err, "toggle api key visibility failed");
                unsafe {
                    show_message(hwnd, "读取失败", &err.user_summary());
                }
            }
            return LRESULT(0);
        }
        if command == ID_TEST_PROFILE as usize {
            if let Err(err) = unsafe { start_profile_test(hwnd) } {
                tracing::warn!(error = %err, "start profile test failed");
                let _ = set_profile_test_state(hwnd, SettingsProfileTestState::Failure);
                unsafe {
                    show_message(hwnd, "测试连接失败", &err.to_string());
                }
            }
            return LRESULT(0);
        }
        if command == ID_DOWNLOAD_DICTIONARY as usize {
            crate::dictionary::start_download();
            let _ = refresh_dictionary_status(hwnd);
            return LRESULT(0);
        }
        if command == ID_CHECK_UPDATE as usize {
            crate::app::spawn_update_check_task(
                hwnd,
                env!("CARGO_PKG_VERSION").to_string(),
                crate::app::UpdateCheckDisplayMode::ShowAll,
            );
            return LRESULT(0);
        }
        if command == ID_SAVE as usize {
            match unsafe { save_settings_from_window(hwnd) } {
                Ok(_) => unsafe {
                    if let Some(owner) = get_owner_hwnd(hwnd) {
                        let _ = windows::Win32::UI::WindowsAndMessaging::PostMessageW(
                            Some(owner),
                            WM_SETTINGS_SAVED,
                            windows::Win32::Foundation::WPARAM(0),
                            windows::Win32::Foundation::LPARAM(0),
                        );
                    }
                    let _ = DestroyWindow(hwnd);
                },
                Err(err) => {
                    tracing::warn!(error = %err, "save settings failed");
                    unsafe {
                        show_message(hwnd, "保存失败", &err.to_string());
                    }
                }
            }
            return LRESULT(0);
        }
        if command == ID_CANCEL as usize {
            unsafe {
                let _ = DestroyWindow(hwnd);
            }
            return LRESULT(0);
        }
    }
    if msg == WM_CTLCOLOREDIT
        && let Some(result) =
            unsafe { crate::ui::edit::handle_modern_edit_color(hwnd, wparam, lparam, false) }
    {
        return result;
    }
    if msg == WM_CTLCOLORSTATIC {
        if let Some(result) = crate::ui::combo::handle_modern_combo_color(wparam, lparam) {
            return result;
        }
        let child = windows::Win32::Foundation::HWND(lparam.0 as *mut core::ffi::c_void);
        let id = unsafe { windows::Win32::UI::WindowsAndMessaging::GetDlgCtrlID(child) };
        if crate::ui::edit::is_modern_edit(id as usize)
            && let Some(result) =
                unsafe { crate::ui::edit::handle_modern_edit_color(hwnd, wparam, lparam, true) }
        {
            return result;
        }
        if settings_static_text_uses_window_background(id as usize) {
            return unsafe { handle_static_text_color(wparam, id) };
        }
    }
    if msg == WM_PAINT {
        let result = unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) };
        unsafe {
            paint_settings_edit_borders(hwnd);
            paint_settings_footer_separator(hwnd);
        }
        return result;
    }
    if msg == WM_DRAWITEM {
        if unsafe { crate::ui::listbox::draw_owner_draw_listbox_item(lparam.0 as _) } {
            return LRESULT(1);
        }
        if unsafe { crate::ui::combo::draw_owner_draw_combo_item(lparam.0 as _) } {
            return LRESULT(1);
        }
        if unsafe { crate::ui::checkbox::draw_owner_draw_checkbox(lparam.0 as _) } {
            return LRESULT(1);
        }
        if unsafe { crate::ui::button::draw_owner_draw_button(lparam.0 as _) } {
            return LRESULT(1);
        }
    }
    if msg == WM_MEASUREITEM
        && (unsafe { crate::ui::listbox::measure_owner_draw_listbox_item(lparam.0 as _) }
            || unsafe { crate::ui::combo::measure_owner_draw_combo_item(lparam.0 as _) })
    {
        return LRESULT(1);
    }
    if msg == WM_NCDESTROY {
        {
            let mut registry = settings_window_registry().lock().unwrap();
            registry.clear_if_current(hwnd.0 as isize);
        }
        let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) };
        if ptr != 0 {
            unsafe {
                drop(Box::from_raw(ptr as *mut AppSettings));
                let _ = SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            }
        }
    }

    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

#[cfg(windows)]
unsafe fn paint_settings_edit_borders(hwnd: windows::Win32::Foundation::HWND) {
    for id in [
        ID_NAME,
        ID_BASE_URL,
        ID_MODEL,
        ID_API_KEY,
        ID_TIMEOUT,
        ID_HOTKEY,
    ] {
        unsafe {
            use windows::Win32::UI::WindowsAndMessaging::{GetDlgItem, IsWindowVisible};
            if let Ok(child) = GetDlgItem(Some(hwnd), id)
                && IsWindowVisible(child).as_bool()
            {
                crate::ui::edit::paint_modern_edit_border(hwnd, id);
            }
        }
    }
}

#[cfg(windows)]
unsafe fn paint_settings_footer_separator(hwnd: windows::Win32::Foundation::HWND) {
    use windows::Win32::Foundation::RECT;
    use windows::Win32::Graphics::Gdi::{
        CreateSolidBrush, DeleteObject, FillRect, GetDC, ReleaseDC,
    };

    unsafe {
        let hdc = GetDC(Some(hwnd));
        if hdc.is_invalid() {
            return;
        }
        let line = scaled_settings_rect(settings_window_layout().separator);
        let rect = RECT {
            left: line.x,
            top: line.y,
            right: line.x + line.width,
            bottom: line.y + line.height,
        };
        let brush = CreateSolidBrush(crate::ui::theme::colors().border.colorref());
        FillRect(hdc, &rect, brush);
        let _ = DeleteObject(brush.into());
        let _ = ReleaseDC(Some(hwnd), hdc);
    }
}

#[cfg(windows)]
unsafe fn save_settings_from_window(hwnd: windows::Win32::Foundation::HWND) -> Result<()> {
    use windows::Win32::UI::WindowsAndMessaging::{GWLP_USERDATA, GetWindowLongPtrW};

    let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) };
    if ptr == 0 {
        return Err(AppError::Config("设置窗口状态缺失".to_string()));
    }
    let settings = unsafe { &mut *(ptr as *mut AppSettings) };
    let profile_id = selected_profile_id(hwnd)?;
    let existing_provider = settings
        .profile_by_id(&profile_id)
        .map(|profile| profile.provider)
        .ok_or_else(|| AppError::Config("翻译配置不存在".to_string()))?;
    let existing_encrypted_api_key = settings.profile_by_id(&profile_id).and_then(|profile| {
        profile
            .api_key
            .clone()
            .or_else(|| profile.encrypted_api_key.clone())
    });
    let api_key = read_control_text(hwnd, ID_API_KEY)?;
    let api_key_update = settings_api_key_update_from_input(existing_encrypted_api_key, &api_key);
    let hotkey = read_control_text(hwnd, ID_HOTKEY)?;
    settings.outbound_hotkey = outbound::validated_hotkey(hwnd, &hotkey)?;
    let auto_start_enabled = is_checkbox_checked(hwnd, ID_AUTO_START)?;
    apply_settings_detail_update(
        settings,
        SettingsProfileDetailUpdate {
            id: profile_id,
            name: read_control_text(hwnd, ID_NAME)?,
            provider: existing_provider,
            base_url: read_control_text(hwnd, ID_BASE_URL)?,
            model: read_control_text(hwnd, ID_MODEL)?,
            api_key: api_key_update,
            timeout_secs: read_control_text(hwnd, ID_TIMEOUT)?
                .parse::<u64>()
                .unwrap_or(30),
            hotkey,
            copy_wait_ms: settings.clipboard_capture.copy_wait_ms,
            auto_start_enabled,
        },
    )?;
    settings.dictionary_enabled = is_checkbox_checked(hwnd, ID_DICTIONARY_ENABLED)?;
    let layout_combo = control(hwnd, ID_WINDOW_LAYOUT)?;
    let selected_layout = unsafe {
        windows::Win32::UI::WindowsAndMessaging::SendMessageW(
            layout_combo,
            windows::Win32::UI::WindowsAndMessaging::CB_GETCURSEL,
            None,
            None,
        )
        .0
    };
    settings.window.layout = TranslationWindowLayout::from_index(selected_layout as usize);
    let selected_theme = unsafe {
        windows::Win32::UI::WindowsAndMessaging::SendMessageW(
            control(hwnd, ID_THEME)?,
            windows::Win32::UI::WindowsAndMessaging::CB_GETCURSEL,
            None,
            None,
        )
        .0
    };
    settings.theme = ThemeMode::from_index(selected_theme as usize);
    crate::startup::set_auto_start_enabled(auto_start_enabled)?;
    refresh_profile_list(hwnd, settings)?;

    let dir = crate::config::SettingsStore::default_dir()?;
    let store = crate::config::SettingsStore::new(dir);
    // The splitter may have moved while this settings window was open.
    settings.window.source_ratio = store.load()?.window.source_ratio;
    store.save(settings)?;
    tracing::info!(
        default_profile_id = %settings.default_profile_id,
        "settings saved"
    );
    Ok(())
}

#[cfg(windows)]
fn refresh_dictionary_status(hwnd: windows::Win32::Foundation::HWND) -> Result<()> {
    use crate::dictionary::DownloadStatus;
    let status = crate::dictionary::download_status();
    let (message, caption, busy) = match &status {
        DownloadStatus::NotInstalled => ("未下载 · 63 MiB", "下载词典", false),
        DownloadStatus::Downloading(progress) => (progress.as_str(), "下载中", true),
        DownloadStatus::Ready => ("已就绪 · ECDICT", "重新下载", false),
        DownloadStatus::Failed(_) => ("下载失败", "重试", false),
    };
    let previous_caption = read_control_text(hwnd, ID_DOWNLOAD_DICTIONARY as i32)?;
    if read_control_text(hwnd, ID_DICTIONARY_STATUS)? != message {
        set_control_text(hwnd, ID_DICTIONARY_STATUS, message)?;
    }
    if previous_caption != caption {
        set_control_text(hwnd, ID_DOWNLOAD_DICTIONARY as i32, caption)?;
    }
    unsafe {
        let button = windows::Win32::UI::WindowsAndMessaging::GetDlgItem(
            Some(hwnd),
            ID_DOWNLOAD_DICTIONARY as i32,
        )
        .map_err(|err| AppError::Windows(format!("获取词典下载按钮失败: {err}")))?;
        let _ = windows::Win32::UI::Input::KeyboardAndMouse::EnableWindow(button, !busy);
        if previous_caption == "下载中"
            && let DownloadStatus::Failed(error) = status
        {
            show_message(hwnd, "词典下载失败", &error);
        }
    }
    Ok(())
}

#[cfg(windows)]
unsafe fn start_profile_test(hwnd: windows::Win32::Foundation::HWND) -> Result<()> {
    let (profile_id, config) = unsafe { profile_test_config_from_window(hwnd) }?;
    set_profile_test_busy(hwnd, true)?;
    set_profile_test_state(hwnd, SettingsProfileTestState::Testing)?;
    let hwnd_raw = hwnd.0 as isize;

    std::thread::spawn(move || {
        let started_at = std::time::Instant::now();
        let result = (|| {
            let translator =
                crate::translator::openai_compatible::OpenAiCompatibleTranslator::new(config)?;
            crate::translator::translate_blocking(
                &translator,
                crate::translator::TranslationRequest {
                    text: "Hello".to_string(),
                    source_lang: "auto".to_string(),
                    target_lang: "zh-CN".to_string(),
                },
            )?;
            Ok(started_at.elapsed().as_millis())
        })();
        let message = Box::new(ProfileTestMessage { profile_id, result });
        let ptr = Box::into_raw(message);
        let hwnd = windows::Win32::Foundation::HWND(hwnd_raw as *mut core::ffi::c_void);
        let posted = unsafe {
            windows::Win32::UI::WindowsAndMessaging::PostMessageW(
                Some(hwnd),
                WM_PROFILE_TEST_FINISHED,
                windows::Win32::Foundation::WPARAM(0),
                windows::Win32::Foundation::LPARAM(ptr as isize),
            )
        };
        if posted.is_err() {
            unsafe {
                drop(Box::from_raw(ptr));
            }
        }
    });
    Ok(())
}

#[cfg(windows)]
unsafe fn profile_test_config_from_window(
    hwnd: windows::Win32::Foundation::HWND,
) -> Result<(
    String,
    crate::translator::openai_compatible::OpenAiCompatibleConfig,
)> {
    use windows::Win32::UI::WindowsAndMessaging::{GWLP_USERDATA, GetWindowLongPtrW};

    let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) };
    if ptr == 0 {
        return Err(AppError::Config("设置窗口状态缺失".to_string()));
    }
    let settings = unsafe { &*(ptr as *const AppSettings) };
    let profile_id = selected_profile_id(hwnd)?;
    let profile = settings
        .profile_by_id(&profile_id)
        .ok_or_else(|| AppError::Config("翻译配置不存在".to_string()))?;
    if profile.provider == TranslatorProvider::Google {
        return Err(AppError::Config(
            "Google 内置翻译无需测试大模型连接".to_string(),
        ));
    }

    let base_url = read_control_text(hwnd, ID_BASE_URL)?;
    let model = read_control_text(hwnd, ID_MODEL)?;
    let timeout_text = read_control_text(hwnd, ID_TIMEOUT)?;
    let timeout_secs = timeout_text
        .trim()
        .parse::<u64>()
        .map_err(|_| AppError::Config("超时秒数必须是正整数".to_string()))?;
    validate_settings_profile_test_fields(&base_url, &model, timeout_secs)?;

    let api_key_input = read_control_text(hwnd, ID_API_KEY)?;
    let saved_api_key = if api_key_input == API_KEY_PLACEHOLDER_TEXT {
        profile.read_api_key()?
    } else {
        None
    };
    let api_key = settings_profile_test_api_key(&api_key_input, saved_api_key.as_deref())?;

    Ok((
        profile_id,
        crate::translator::openai_compatible::OpenAiCompatibleConfig {
            provider: profile.provider,
            base_url: base_url.trim().to_string(),
            api_key,
            model: model.trim().to_string(),
            timeout_secs,
        },
    ))
}

#[cfg(windows)]
unsafe fn finish_profile_test(
    hwnd: windows::Win32::Foundation::HWND,
    message: &ProfileTestMessage,
) -> Result<()> {
    set_profile_test_busy(hwnd, false)?;
    if selected_profile_id(hwnd).ok().as_deref() != Some(message.profile_id.as_str()) {
        set_profile_test_state(hwnd, SettingsProfileTestState::Idle)?;
        return Ok(());
    }

    match &message.result {
        Ok(latency_ms) => set_profile_test_state(
            hwnd,
            SettingsProfileTestState::Success {
                latency_ms: *latency_ms,
            },
        )?,
        Err(err) => {
            set_profile_test_state(hwnd, SettingsProfileTestState::Failure)?;
            unsafe {
                show_message(hwnd, "测试连接失败", &err.user_summary());
            }
        }
    }
    Ok(())
}

#[cfg(windows)]
fn set_profile_test_state(
    hwnd: windows::Win32::Foundation::HWND,
    state: SettingsProfileTestState,
) -> Result<()> {
    set_control_text(
        hwnd,
        ID_TEST_STATUS,
        &settings_profile_test_status_text(state),
    )?;
    set_control_text(
        hwnd,
        ID_TEST_PROFILE as i32,
        settings_profile_test_button_text(state),
    )
}

#[cfg(windows)]
fn set_profile_test_busy(hwnd: windows::Win32::Foundation::HWND, busy: bool) -> Result<()> {
    use windows::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
    use windows::Win32::UI::WindowsAndMessaging::{GWLP_USERDATA, GetWindowLongPtrW};

    for id in [
        ID_PROFILE_LIST,
        ID_NEW_PROFILE as i32,
        ID_SET_DEFAULT as i32,
        ID_TEST_PROFILE as i32,
    ] {
        unsafe {
            let _ = EnableWindow(control(hwnd, id)?, !busy);
        }
    }

    let delete_enabled = if busy {
        false
    } else {
        let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) };
        if ptr == 0 {
            false
        } else {
            let settings = unsafe { &*(ptr as *const AppSettings) };
            selected_profile_id(hwnd)
                .ok()
                .and_then(|id| settings.profile_by_id(&id))
                .is_some_and(|profile| profile.provider != TranslatorProvider::Google)
        }
    };
    unsafe {
        let _ = EnableWindow(control(hwnd, ID_DELETE_PROFILE as i32)?, delete_enabled);
    }
    Ok(())
}

#[cfg(windows)]
unsafe fn edit_settings_profiles(
    hwnd: windows::Win32::Foundation::HWND,
    action: SettingsEditAction,
) -> Result<()> {
    use windows::Win32::UI::WindowsAndMessaging::{GWLP_USERDATA, GetWindowLongPtrW};

    let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) };
    if ptr == 0 {
        return Err(AppError::Config("设置窗口状态缺失".to_string()));
    }
    let settings = unsafe { &mut *(ptr as *mut AppSettings) };
    let selected_id = apply_settings_edit_action(settings, action)?;
    refresh_profile_list_with_selected(hwnd, settings, &selected_id)?;
    load_profile_into_window(hwnd, settings, &selected_id)?;
    Ok(())
}

#[cfg(windows)]
unsafe fn load_selected_profile_into_window(hwnd: windows::Win32::Foundation::HWND) -> Result<()> {
    use windows::Win32::UI::WindowsAndMessaging::{GWLP_USERDATA, GetWindowLongPtrW};

    let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) };
    if ptr == 0 {
        return Err(AppError::Config("设置窗口状态缺失".to_string()));
    }
    let settings = unsafe { &*(ptr as *const AppSettings) };
    let profile_id = selected_profile_id(hwnd)?;
    load_profile_into_window(hwnd, settings, &profile_id)
}

#[cfg(windows)]
fn load_profile_into_window(
    hwnd: windows::Win32::Foundation::HWND,
    settings: &AppSettings,
    profile_id: &str,
) -> Result<()> {
    let vm = SettingsViewModel::from_settings_with_selected(settings, profile_id);
    let profile = &vm.selected_profile;
    set_control_text(hwnd, ID_NAME, &profile.name)?;
    set_control_text(hwnd, ID_BASE_URL, &profile.base_url)?;
    set_control_text(hwnd, ID_MODEL, &profile.model)?;
    set_control_text(
        hwnd,
        ID_API_KEY,
        settings_api_key_input_text(profile.has_api_key),
    )?;
    set_control_text(hwnd, ID_API_KEY_VISIBILITY as i32, "显示")?;
    set_api_key_password_mode(hwnd, true)?;
    set_control_text(hwnd, ID_TIMEOUT, &profile.timeout_secs.to_string())?;
    set_control_text(
        hwnd,
        ID_GOOGLE_NOTICE,
        if profile.google_notice_visible {
            GOOGLE_NOTICE_TEXT
        } else {
            ""
        },
    )?;
    set_profile_test_state(hwnd, SettingsProfileTestState::Idle)?;
    apply_profile_detail_ui_state(hwnd, profile);
    Ok(())
}

#[cfg(windows)]
unsafe fn toggle_api_key_visibility(hwnd: windows::Win32::Foundation::HWND) -> Result<()> {
    use windows::Win32::UI::WindowsAndMessaging::{GWLP_USERDATA, GetWindowLongPtrW};

    let button_text = read_control_text(hwnd, ID_API_KEY_VISIBILITY as i32)?;
    if button_text == "隐藏" {
        set_control_text(hwnd, ID_API_KEY, API_KEY_PLACEHOLDER_TEXT)?;
        set_api_key_password_mode(hwnd, true)?;
        set_control_text(hwnd, ID_API_KEY_VISIBILITY as i32, "显示")?;
        return Ok(());
    }

    let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) };
    if ptr == 0 {
        return Err(AppError::Config("设置窗口状态缺失".to_string()));
    }
    let settings = unsafe { &*(ptr as *const AppSettings) };
    let profile_id = selected_profile_id(hwnd)?;
    let api_key = settings
        .profile_by_id(&profile_id)
        .ok_or_else(|| AppError::Config("翻译配置不存在".to_string()))?
        .read_api_key()?
        .ok_or_else(|| AppError::Secret("API Key 未保存".to_string()))?;

    set_api_key_password_mode(hwnd, false)?;
    set_control_text(hwnd, ID_API_KEY, &api_key)?;
    set_control_text(hwnd, ID_API_KEY_VISIBILITY as i32, "隐藏")?;
    Ok(())
}

#[cfg(windows)]
fn set_api_key_password_mode(hwnd: windows::Win32::Foundation::HWND, password: bool) -> Result<()> {
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::Graphics::Gdi::InvalidateRect;
    use windows::Win32::UI::WindowsAndMessaging::SendMessageW;

    let edit = control(hwnd, ID_API_KEY)?;
    let password_char = if password { '*' as usize } else { 0 };
    unsafe {
        let _ = SendMessageW(
            edit,
            EM_SET_PASSWORD_CHAR,
            Some(WPARAM(password_char)),
            Some(LPARAM(0)),
        );
        let _ = InvalidateRect(Some(edit), None, true);
    }
    Ok(())
}

#[cfg(windows)]
fn set_hotkey_capture_mode(edit: windows::Win32::Foundation::HWND) -> Result<()> {
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::UI::Shell::SetWindowSubclass;
    use windows::Win32::UI::WindowsAndMessaging::SendMessageW;

    unsafe {
        let _ = SendMessageW(edit, EM_SETREADONLY, Some(WPARAM(1)), Some(LPARAM(0)));
        if !SetWindowSubclass(edit, Some(hotkey_edit_subclass_proc), 1, 0).as_bool() {
            return Err(AppError::Windows("安装快捷键捕获失败".to_string()));
        }
    }
    Ok(())
}

#[cfg(windows)]
unsafe extern "system" fn hotkey_edit_subclass_proc(
    hwnd: windows::Win32::Foundation::HWND,
    msg: u32,
    wparam: windows::Win32::Foundation::WPARAM,
    lparam: windows::Win32::Foundation::LPARAM,
    subclass_id: usize,
    _ref_data: usize,
) -> windows::Win32::Foundation::LRESULT {
    use windows::Win32::Foundation::LRESULT;
    use windows::Win32::UI::Input::KeyboardAndMouse::GetKeyState;
    use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass};
    use windows::Win32::UI::WindowsAndMessaging::{
        WM_CHAR, WM_CLEAR, WM_CUT, WM_KEYDOWN, WM_NCDESTROY, WM_PASTE, WM_SYSKEYDOWN,
    };

    if msg == WM_NCDESTROY {
        unsafe {
            let _ = RemoveWindowSubclass(hwnd, Some(hotkey_edit_subclass_proc), subclass_id);
            return DefSubclassProc(hwnd, msg, wparam, lparam);
        }
    }

    if msg == WM_CHAR || msg == WM_PASTE || msg == WM_CLEAR || msg == WM_CUT {
        return LRESULT(0);
    }

    if msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN {
        let modifiers = crate::hotkey::Modifiers {
            ctrl: unsafe { GetKeyState(0x11) < 0 },
            alt: unsafe { GetKeyState(0x12) < 0 },
            shift: unsafe { GetKeyState(0x10) < 0 },
            win: unsafe { GetKeyState(0x5B) < 0 || GetKeyState(0x5C) < 0 },
        };

        if let Some(text) = hotkey_capture_text(wparam.0 as u32, modifiers) {
            let text = wide(&text);
            unsafe {
                let _ = windows::Win32::UI::WindowsAndMessaging::SetWindowTextW(
                    hwnd,
                    windows::core::PCWSTR(text.as_ptr()),
                );
            }
            return LRESULT(0);
        }
    }

    unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
}

#[cfg(windows)]
fn apply_profile_detail_ui_state(
    hwnd: windows::Win32::Foundation::HWND,
    profile: &SettingsProfileDetail,
) {
    use windows::Win32::Graphics::Gdi::{
        InvalidateRect, RDW_ERASE, RDW_INVALIDATE, RDW_UPDATENOW, RedrawWindow,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
    use windows::Win32::UI::WindowsAndMessaging::{
        MoveWindow, SWP_HIDEWINDOW, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SWP_SHOWWINDOW,
        SetWindowPos,
    };

    let services_visible = service_page_selected(hwnd);
    let _ = set_control_text(
        hwnd,
        ID_DETAIL_TITLE,
        &format!("配置详情 · {}", profile.name),
    );
    let testing = control(hwnd, ID_PROFILE_LIST).is_ok_and(|list| unsafe {
        !windows::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled(list).as_bool()
    });
    if let Ok(delete_button) = control(hwnd, ID_DELETE_PROFILE as i32) {
        unsafe {
            let _ = EnableWindow(delete_button, profile.can_delete && !testing);
        }
    }
    if let Ok(api_key_visibility_button) = control(hwnd, ID_API_KEY_VISIBILITY as i32) {
        unsafe {
            let _ = EnableWindow(api_key_visibility_button, profile.has_api_key);
            let rect = if profile.network_fields_visible {
                let api_key_rect =
                    settings_profile_detail_control_rect(SettingsProfileDetailControl::ApiKeyInput);
                SettingsControlRect {
                    x: api_key_rect.x + api_key_rect.width + 12,
                    y: api_key_rect.y,
                    width: 52,
                    height: api_key_rect.height,
                }
            } else {
                settings_profile_detail_hidden_rect()
            };
            let rect = scaled_settings_rect(rect);
            let _ = MoveWindow(
                api_key_visibility_button,
                rect.x,
                rect.y,
                rect.width,
                rect.height,
                true,
            );
            let visibility_flag = if profile.network_fields_visible && services_visible {
                SWP_SHOWWINDOW
            } else {
                SWP_HIDEWINDOW
            };
            let _ = SetWindowPos(
                api_key_visibility_button,
                None,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | visibility_flag,
            );
        }
    }
    for state in settings_profile_detail_control_states(profile) {
        let visible = state.visible && services_visible;
        let Some(id) = settings_profile_detail_control_id(state.control) else {
            continue;
        };
        if let Ok(child) = control(hwnd, id) {
            unsafe {
                let mut rect = if visible {
                    settings_profile_detail_control_rect(state.control)
                } else {
                    settings_profile_detail_hidden_rect()
                };
                if visible && crate::ui::edit::is_modern_edit(id as usize) {
                    rect = settings_edit_child_rect(
                        id as usize,
                        rect.x,
                        rect.y,
                        rect.width,
                        rect.height,
                    );
                }
                let rect = scaled_settings_rect(rect);
                let _ = MoveWindow(child, rect.x, rect.y, rect.width, rect.height, true);
                let visibility_flag = if visible {
                    SWP_SHOWWINDOW
                } else {
                    SWP_HIDEWINDOW
                };
                let _ = SetWindowPos(
                    child,
                    None,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | visibility_flag,
                );
                let _ = EnableWindow(
                    child,
                    state.enabled && !(testing && id == ID_TEST_PROFILE as i32),
                );
            }
        }
    }

    unsafe {
        let _ = InvalidateRect(Some(hwnd), None, true);
        let _ = RedrawWindow(
            Some(hwnd),
            None,
            None,
            RDW_INVALIDATE | RDW_ERASE | RDW_UPDATENOW,
        );
    }
}

#[cfg(windows)]
fn settings_profile_detail_control_id(control: SettingsProfileDetailControl) -> Option<i32> {
    Some(match control {
        SettingsProfileDetailControl::NameInput => ID_NAME,
        SettingsProfileDetailControl::NameLabel => ID_NAME_LABEL,
        SettingsProfileDetailControl::BaseUrlLabel => ID_BASE_URL_LABEL,
        SettingsProfileDetailControl::BaseUrlInput => ID_BASE_URL,
        SettingsProfileDetailControl::ModelLabel => ID_MODEL_LABEL,
        SettingsProfileDetailControl::ModelInput => ID_MODEL,
        SettingsProfileDetailControl::ApiKeyLabel => ID_API_KEY_LABEL,
        SettingsProfileDetailControl::ApiKeyInput => ID_API_KEY,
        SettingsProfileDetailControl::TimeoutLabel => ID_TIMEOUT_LABEL,
        SettingsProfileDetailControl::TimeoutInput => ID_TIMEOUT,
        SettingsProfileDetailControl::GoogleNotice => ID_GOOGLE_NOTICE,
        SettingsProfileDetailControl::TestStatus => ID_TEST_STATUS,
        SettingsProfileDetailControl::TestAction => ID_TEST_PROFILE as i32,
    })
}

#[cfg(windows)]
fn refresh_profile_list(
    hwnd: windows::Win32::Foundation::HWND,
    settings: &AppSettings,
) -> Result<()> {
    refresh_profile_list_with_selected(hwnd, settings, &settings.default_profile_id)
}

#[cfg(windows)]
fn refresh_profile_list_with_selected(
    hwnd: windows::Win32::Foundation::HWND,
    settings: &AppSettings,
    selected_profile_id: &str,
) -> Result<()> {
    let vm = SettingsViewModel::from_settings_with_selected(settings, selected_profile_id);
    let list = control(hwnd, ID_PROFILE_LIST)?;
    reset_profile_list(list, &vm)
}

#[cfg(windows)]
fn selected_profile_id(hwnd: windows::Win32::Foundation::HWND) -> Result<String> {
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{LB_GETCURSEL, SendMessageW};

    let list = control(hwnd, ID_PROFILE_LIST)?;
    let index = unsafe { SendMessageW(list, LB_GETCURSEL, Some(WPARAM(0)), Some(LPARAM(0))) }.0;
    if index < 0 {
        return Err(AppError::Config("未选择翻译配置".to_string()));
    }
    let ptr = unsafe {
        windows::Win32::UI::WindowsAndMessaging::GetWindowLongPtrW(
            hwnd,
            windows::Win32::UI::WindowsAndMessaging::GWLP_USERDATA,
        )
    };
    if ptr == 0 {
        return Err(AppError::Config("设置窗口状态缺失".to_string()));
    }
    let settings = unsafe { &*(ptr as *const AppSettings) };
    settings
        .translator_profiles
        .get(index as usize)
        .map(|profile| profile.id.clone())
        .ok_or_else(|| AppError::Config("翻译配置不存在".to_string()))
}

#[cfg(windows)]
unsafe fn get_owner_hwnd(
    hwnd: windows::Win32::Foundation::HWND,
) -> Option<windows::Win32::Foundation::HWND> {
    use windows::Win32::UI::WindowsAndMessaging::GW_OWNER;
    use windows::Win32::UI::WindowsAndMessaging::GetWindow;

    unsafe { GetWindow(hwnd, GW_OWNER).ok() }
}

#[cfg(windows)]
fn read_control_text(hwnd: windows::Win32::Foundation::HWND, id: i32) -> Result<String> {
    use windows::Win32::UI::WindowsAndMessaging::GetDlgItemTextW;

    let mut buf = [0u16; 1024];
    let len = unsafe { GetDlgItemTextW(hwnd, id, &mut buf) } as usize;
    Ok(String::from_utf16_lossy(&buf[..len]))
}

#[cfg(windows)]
fn set_control_text(hwnd: windows::Win32::Foundation::HWND, id: i32, text: &str) -> Result<()> {
    use windows::Win32::UI::WindowsAndMessaging::SetDlgItemTextW;

    let text = wide(text);
    unsafe {
        SetDlgItemTextW(hwnd, id, windows::core::PCWSTR(text.as_ptr()))
            .map_err(|err| AppError::Windows(format!("设置控件文本失败: {err}")))?;
    }
    Ok(())
}

#[cfg(windows)]
fn set_checkbox_checked(
    hwnd: windows::Win32::Foundation::HWND,
    id: i32,
    checked: bool,
) -> Result<()> {
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::Graphics::Gdi::InvalidateRect;
    use windows::Win32::UI::Controls::{BST_CHECKED, BST_UNCHECKED};
    use windows::Win32::UI::WindowsAndMessaging::{BM_SETCHECK, SendMessageW};

    let child = control(hwnd, id)?;
    if crate::ui::checkbox::is_modern_checkbox(id as usize) {
        crate::ui::checkbox::set_owner_draw_checkbox_checked(child, checked);
    }
    let state = if checked { BST_CHECKED } else { BST_UNCHECKED };
    unsafe {
        let _ = SendMessageW(
            child,
            BM_SETCHECK,
            Some(WPARAM(state.0 as usize)),
            Some(LPARAM(0)),
        );
        let _ = InvalidateRect(Some(child), None, true);
    }
    Ok(())
}

#[cfg(windows)]
fn toggle_checkbox_checked(hwnd: windows::Win32::Foundation::HWND, id: i32) -> Result<()> {
    let checked = is_checkbox_checked(hwnd, id)?;
    set_checkbox_checked(
        hwnd,
        id,
        crate::ui::checkbox::checkbox_toggled_state(checked),
    )
}

#[cfg(windows)]
fn is_checkbox_checked(hwnd: windows::Win32::Foundation::HWND, id: i32) -> Result<bool> {
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::UI::Controls::BST_CHECKED;
    use windows::Win32::UI::WindowsAndMessaging::{BM_GETCHECK, SendMessageW};

    let child = control(hwnd, id)?;
    if crate::ui::checkbox::is_modern_checkbox(id as usize) {
        return Ok(crate::ui::checkbox::owner_draw_checkbox_checked(child));
    }
    let state = unsafe { SendMessageW(child, BM_GETCHECK, Some(WPARAM(0)), Some(LPARAM(0))) };
    Ok(state.0 as u32 == BST_CHECKED.0)
}

#[cfg(windows)]
fn control(
    hwnd: windows::Win32::Foundation::HWND,
    id: i32,
) -> Result<windows::Win32::Foundation::HWND> {
    use windows::Win32::UI::WindowsAndMessaging::GetDlgItem;

    unsafe { GetDlgItem(Some(hwnd), id) }
        .map_err(|err| AppError::Windows(format!("获取控件失败: {err}")))
}

#[cfg(windows)]
unsafe fn show_message(hwnd: windows::Win32::Foundation::HWND, caption: &str, text: &str) {
    let text = wide(text);
    let caption = wide(caption);
    unsafe {
        let _ = windows::Win32::UI::WindowsAndMessaging::MessageBoxW(
            Some(hwnd),
            windows::core::PCWSTR(text.as_ptr()),
            windows::core::PCWSTR(caption.as_ptr()),
            windows::Win32::UI::WindowsAndMessaging::MB_OK,
        );
    }
}

#[cfg(windows)]
fn reset_profile_list(
    list: windows::Win32::Foundation::HWND,
    view_model: &SettingsViewModel,
) -> Result<()> {
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        LB_ADDSTRING, LB_RESETCONTENT, LB_SETCURSEL, SendMessageW,
    };

    unsafe {
        let _ = SendMessageW(list, LB_RESETCONTENT, Some(WPARAM(0)), Some(LPARAM(0)));
        for item in &view_model.profiles {
            let label = wide(&item.label);
            let _ = SendMessageW(
                list,
                LB_ADDSTRING,
                Some(WPARAM(0)),
                Some(LPARAM(label.as_ptr() as isize)),
            );
        }
        let selected_index = view_model
            .profiles
            .iter()
            .position(|item| item.selected)
            .unwrap_or(0);
        let _ = SendMessageW(
            list,
            LB_SETCURSEL,
            Some(WPARAM(selected_index)),
            Some(LPARAM(0)),
        );
    }
    Ok(())
}

#[cfg(windows)]
unsafe fn handle_static_text_color(
    wparam: windows::Win32::Foundation::WPARAM,
    control_id: i32,
) -> windows::Win32::Foundation::LRESULT {
    use windows::Win32::Graphics::Gdi::{HDC, SetBkMode, SetTextColor, TRANSPARENT};

    let hdc = HDC(wparam.0 as *mut core::ffi::c_void);
    unsafe {
        let _ = SetBkMode(hdc, TRANSPARENT);
        let secondary = matches!(
            control_id,
            ID_VERSION_LABEL | ID_DICTIONARY_STATUS | ID_WINDOW_LAYOUT_HINT | ID_GOOGLE_NOTICE
        );
        let color = if secondary {
            crate::ui::theme::colors().text_secondary
        } else {
            crate::ui::theme::colors().text
        };
        let _ = SetTextColor(hdc, color.colorref());
    }
    windows::Win32::Foundation::LRESULT(crate::ui::theme::surface_brush().0 as isize)
}

#[cfg(windows)]
fn create_static_with_id(
    parent: windows::Win32::Foundation::HWND,
    text: &str,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    id: i32,
) -> Result<windows::Win32::Foundation::HWND> {
    create_control(
        parent,
        "STATIC",
        text,
        x,
        y,
        width,
        height,
        id as isize,
        if matches!(id, ID_VERSION_LABEL | ID_DICTIONARY_STATUS) {
            windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(
                0x0200, // SS_CENTERIMAGE: vertically center single-line status text.
            )
        } else {
            Default::default()
        },
        false,
    )
}

#[cfg(windows)]
fn create_window_layout_combo(
    parent: windows::Win32::Foundation::HWND,
    rect: SettingsControlRect,
    selected: TranslationWindowLayout,
) -> Result<()> {
    create_choice_combo(
        parent,
        rect,
        ID_WINDOW_LAYOUT,
        TranslationWindowLayout::OPTIONS
            .iter()
            .map(|option| option.label()),
        selected.index(),
    )
}

#[cfg(windows)]
fn create_choice_combo(
    parent: windows::Win32::Foundation::HWND,
    rect: SettingsControlRect,
    id: i32,
    labels: impl IntoIterator<Item = &'static str>,
    selected: usize,
) -> Result<()> {
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        CB_ADDSTRING, CB_SETCURSEL, CBS_DROPDOWNLIST, CBS_HASSTRINGS, CBS_OWNERDRAWFIXED,
        SendMessageW, WINDOW_STYLE, WS_VSCROLL,
    };

    let combo = create_control(
        parent,
        "COMBOBOX",
        "",
        rect.x,
        rect.y,
        rect.width,
        rect.height,
        id as isize,
        WINDOW_STYLE(
            (CBS_DROPDOWNLIST | CBS_HASSTRINGS | CBS_OWNERDRAWFIXED) as u32 | WS_VSCROLL.0,
        ),
        false,
    )?;
    crate::ui::combo::install_modern_combo_tracking(combo)?;
    for label in labels {
        let text = wide(label);
        let result = unsafe {
            SendMessageW(
                combo,
                CB_ADDSTRING,
                None,
                Some(LPARAM(text.as_ptr() as isize)),
            )
        };
        if result.0 < 0 {
            return Err(AppError::Windows("添加设置选项失败".to_string()));
        }
    }
    unsafe {
        let _ = SendMessageW(combo, CB_SETCURSEL, Some(WPARAM(selected)), None);
    }
    Ok(())
}

#[cfg(windows)]
fn create_listbox(
    parent: windows::Win32::Foundation::HWND,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    id: i32,
) -> Result<windows::Win32::Foundation::HWND> {
    use windows::Win32::UI::WindowsAndMessaging::{
        LBS_HASSTRINGS, LBS_NOTIFY, LBS_OWNERDRAWFIXED, WINDOW_STYLE, WS_VSCROLL,
    };
    let mut style_bits = LBS_NOTIFY as u32 | WS_VSCROLL.0;
    if crate::ui::listbox::is_modern_listbox(id as usize) {
        style_bits |= (LBS_OWNERDRAWFIXED | LBS_HASSTRINGS) as u32;
    }
    let hwnd = create_control(
        parent,
        "LISTBOX",
        "",
        x,
        y,
        width,
        height,
        id as isize,
        WINDOW_STYLE(style_bits),
        crate::ui::listbox::listbox_uses_native_border(id as usize),
    )?;
    if crate::ui::listbox::is_modern_listbox(id as usize) {
        crate::ui::listbox::install_modern_listbox_tracking(hwnd)?;
    }
    Ok(hwnd)
}

#[cfg(windows)]
fn settings_button_role(id: usize) -> Option<crate::ui::button::ButtonRole> {
    use crate::ui::button::ButtonRole;
    if id == ID_OUTBOUND_TAB as usize {
        Some(ButtonRole::Ghost)
    } else if outbound::is_action(id) {
        Some(ButtonRole::Secondary)
    } else {
        crate::ui::button::button_role_for_control(id)
    }
}

#[cfg(windows)]
fn create_button(
    parent: windows::Win32::Foundation::HWND,
    text: &str,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    id: isize,
) -> Result<windows::Win32::Foundation::HWND> {
    use windows::Win32::UI::WindowsAndMessaging::{BS_OWNERDRAW, BS_PUSHBUTTON, WINDOW_STYLE};
    let role = settings_button_role(id as usize);
    let style = if role.is_some() {
        WINDOW_STYLE((BS_PUSHBUTTON | BS_OWNERDRAW) as u32)
    } else {
        WINDOW_STYLE(BS_PUSHBUTTON as u32)
    };
    let hwnd = create_control(
        parent,
        "BUTTON",
        text,
        x,
        y,
        width,
        height,
        id,
        style,
        role.is_none(),
    )?;
    if let Some(role) = role {
        crate::ui::button::install_owner_draw_button_hover(hwnd, role)?;
    }
    Ok(hwnd)
}

#[cfg(windows)]
fn create_checkbox(
    parent: windows::Win32::Foundation::HWND,
    text: &str,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    id: i32,
) -> Result<windows::Win32::Foundation::HWND> {
    use windows::Win32::UI::WindowsAndMessaging::{BS_AUTOCHECKBOX, BS_OWNERDRAW, WINDOW_STYLE};
    let owner_draw = crate::ui::checkbox::is_modern_checkbox(id as usize);
    let style = if owner_draw {
        WINDOW_STYLE((BS_AUTOCHECKBOX | BS_OWNERDRAW) as u32)
    } else {
        WINDOW_STYLE(BS_AUTOCHECKBOX as u32)
    };
    let hwnd = create_control(
        parent,
        "BUTTON",
        text,
        x,
        y,
        width,
        height,
        id as isize,
        style,
        crate::ui::checkbox::checkbox_uses_native_border(id as usize),
    )?;
    if owner_draw {
        crate::ui::checkbox::install_owner_draw_checkbox_hover(hwnd)?;
    }
    Ok(hwnd)
}

#[cfg(windows)]
// Mirrors the Win32 control parameters directly; grouping them would obscure the API mapping.
#[allow(clippy::too_many_arguments)]
fn create_edit(
    parent: windows::Win32::Foundation::HWND,
    text: &str,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    password: bool,
    id: i32,
) -> Result<windows::Win32::Foundation::HWND> {
    use windows::Win32::UI::WindowsAndMessaging::{ES_AUTOHSCROLL, ES_PASSWORD, WINDOW_STYLE};
    let style = if password {
        ES_AUTOHSCROLL | ES_PASSWORD
    } else {
        ES_AUTOHSCROLL
    };
    let rect = settings_edit_child_rect(id as usize, x, y, width, height);
    let hwnd = create_control(
        parent,
        "EDIT",
        text,
        rect.x,
        rect.y,
        rect.width,
        rect.height,
        id as isize,
        WINDOW_STYLE(style as u32),
        crate::ui::edit::edit_uses_native_border(id as usize),
    )?;
    if crate::ui::edit::is_modern_edit(id as usize) {
        crate::ui::edit::install_modern_edit_focus_tracking(hwnd)?;
    }
    Ok(hwnd)
}

#[cfg(windows)]
// Mirrors CreateWindowExW inputs so call sites remain explicit about control layout and style.
#[allow(clippy::too_many_arguments)]
fn create_control(
    parent: windows::Win32::Foundation::HWND,
    class_name: &str,
    text: &str,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    id: isize,
    extra_style: windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE,
    bordered: bool,
) -> Result<windows::Win32::Foundation::HWND> {
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, HMENU, WINDOW_EX_STYLE, WS_BORDER, WS_CHILD, WS_TABSTOP, WS_VISIBLE,
    };
    use windows::core::PCWSTR;

    let x = crate::ui::theme::scale(x);
    let y = crate::ui::theme::scale(y);
    let width = crate::ui::theme::scale(width);
    let height = crate::ui::theme::scale(height);
    let hwnd = unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            PCWSTR(wide(class_name).as_ptr()),
            PCWSTR(wide(text).as_ptr()),
            WS_CHILD
                | WS_VISIBLE
                | if id != 0 && class_name != "STATIC" {
                    WS_TABSTOP
                } else {
                    windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(0)
                }
                | if bordered {
                    WS_BORDER
                } else {
                    windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(0)
                }
                | extra_style,
            x,
            y,
            width,
            height,
            Some(parent),
            if id == 0 { None } else { Some(HMENU(id as _)) },
            None,
            None,
        )
        .map_err(|err| AppError::Windows(format!("创建控件失败: {err}")))?
    };
    crate::ui::font::apply_ui_font(hwnd)?;
    Ok(hwnd)
}

#[cfg(windows)]
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

#[cfg(windows)]
fn is_window_alive(hwnd: isize) -> bool {
    use windows::Win32::UI::WindowsAndMessaging::IsWindow;

    let hwnd = windows::Win32::Foundation::HWND(hwnd as *mut core::ffi::c_void);
    unsafe { IsWindow(Some(hwnd)).as_bool() }
}
