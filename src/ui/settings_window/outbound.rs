use super::*;
use crate::languages;
use crate::ui::theme::{self, CONTROL_HEIGHT, scale};
use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::w;

pub(super) const PAGE: i32 = 3140;
const DISABLE: usize = 3141;
const ADD: usize = 3142;
const UP: usize = 3143;
const DOWN: usize = 3144;
const REMOVE: usize = 3145;
const RESET: usize = 3146;

// Dialog-local IDs reuse the existing themed list and single-line edit renderers.
const LIST: i32 = ID_PROFILE_LIST;
const EDIT: i32 = ID_HOTKEY;

pub(super) fn is_action(id: usize) -> bool {
    (DISABLE..=RESET).contains(&id)
}

// Win32 requires a DWORD-aligned template followed by menu, class and title.
#[repr(C, align(4))]
#[derive(Default)]
struct EmptyDialog {
    header: DLGTEMPLATE,
    menu: u16,
    class: u16,
    title: u16,
}

pub(super) fn create_page(parent: HWND, settings: &AppSettings, hotkey_issue: bool) -> Result<()> {
    let mut template = EmptyDialog::default();
    template.header.style = WS_CHILD.0 | DS_CONTROL as u32;
    template.header.dwExtendedStyle = WS_EX_CONTROLPARENT.0;
    let page = unsafe {
        let page = CreateDialogIndirectParamW(
            None,
            &template.header,
            Some(parent),
            Some(page_proc),
            LPARAM(0),
        )
        .map_err(|err| AppError::Windows(format!("创建外译页面失败: {err}")))?;
        SetWindowLongPtrW(page, GWLP_ID, PAGE as isize);
        MoveWindow(page, scale(18), scale(70), scale(668), scale(360), false)
            .map_err(|err| AppError::Windows(format!("设置外译页面尺寸失败: {err}")))?;
        page
    };
    let title = if hotkey_issue {
        "外译快捷键不可用，请更换组合键或点击「禁用」后保存"
    } else {
        "外译快捷键"
    };
    create_section_title(page, title, 0, 4, 668, 0)?;
    let edit = create_edit(
        page,
        &settings.outbound_hotkey,
        0,
        34,
        228,
        CONTROL_HEIGHT,
        false,
        EDIT,
    )?;
    set_hotkey_capture_mode(edit)?;
    create_button(page, "禁用", 240, 34, 84, CONTROL_HEIGHT, DISABLE as isize)?;
    create_static_with_id(
        page,
        "按组合键设置，默认 Ctrl+Alt+W，留空禁用。",
        338,
        40,
        330,
        24,
        0,
    )?;
    create_section_title(page, "目标语言（按显示顺序排列）", 0, 88, 400, 0)?;
    create_listbox(page, 0, 120, 484, 240, LIST)?;
    for (id, label, y) in [
        (ADD, "添加", 120),
        (UP, "上移", 164),
        (DOWN, "下移", 208),
        (REMOVE, "删除", 252),
        (RESET, "恢复默认语言列表", 306),
    ] {
        create_button(page, label, 500, y, 168, CONTROL_HEIGHT, id as isize)?;
    }
    refresh(page, &settings.outbound_languages, 0)
}

pub(super) fn validated_hotkey(parent: HWND, main: &str) -> Result<String> {
    let text = read_control_text(control(parent, PAGE)?, EDIT)?;
    if text.is_empty() {
        return Ok(text);
    }
    let key = text.parse::<crate::hotkey::Hotkey>()?;
    if key == main.parse::<crate::hotkey::Hotkey>()? {
        return Err(AppError::Config(
            "外译快捷键不能与常规翻译快捷键相同".into(),
        ));
    }
    Ok(key.to_string())
}

fn list_message(list: HWND, msg: u32, w: usize, l: isize) -> isize {
    unsafe { SendMessageW(list, msg, Some(WPARAM(w)), Some(LPARAM(l))).0 }
}

fn append(list: HWND, label: &str) -> Result<()> {
    let label = wide(label);
    if list_message(list, LB_ADDSTRING, 0, label.as_ptr() as isize) < 0 {
        return Err(AppError::Windows("添加语言条目失败".into()));
    }
    Ok(())
}

fn refresh(page: HWND, codes: &[String], selected: usize) -> Result<()> {
    let list = control(page, LIST)?;
    list_message(list, LB_RESETCONTENT, 0, 0);
    for code in codes {
        append(list, &format!("{}    {code}", languages::name(code)))?;
    }
    list_message(
        list,
        LB_SETCURSEL,
        selected.min(codes.len().saturating_sub(1)),
        0,
    );
    update_actions(page)
}

fn update_actions(page: HWND) -> Result<()> {
    let list = control(page, LIST)?;
    let index = list_message(list, LB_GETCURSEL, 0, 0);
    let count = list_message(list, LB_GETCOUNT, 0, 0);
    for (id, enabled) in [
        (UP, index > 0),
        (DOWN, index >= 0 && index + 1 < count),
        (REMOVE, index >= 0 && count > 1),
        (ADD, count < languages::ALL.len() as isize),
    ] {
        unsafe {
            let _ = EnableWindow(control(page, id as i32)?, enabled);
        }
    }
    Ok(())
}

fn action(page: HWND, id: usize) -> Result<()> {
    if id == DISABLE {
        return set_control_text(page, EDIT, "");
    }
    let parent = unsafe { GetParent(page) }.map_err(|e| AppError::Windows(e.to_string()))?;
    let ptr = unsafe { GetWindowLongPtrW(parent, GWLP_USERDATA) } as *mut AppSettings;
    if ptr.is_null() {
        return Err(AppError::Config("设置窗口状态缺失".into()));
    }
    // Work on a copy: modal dialogs pump messages and may reenter the settings window.
    let mut codes = unsafe { (*ptr).outbound_languages.clone() };
    let mut index = list_message(control(page, LIST)?, LB_GETCURSEL, 0, 0) as usize;
    match id {
        ADD => {
            let added = picker::choose(parent, &codes)?;
            if added.is_empty() {
                return Ok(());
            }
            index = codes.len();
            codes.extend(added);
        }
        RESET => {
            let answer = unsafe {
                MessageBoxW(
                    Some(parent),
                    w!("恢复默认语言列表将替换当前语言及顺序，是否继续？"),
                    w!("恢复默认语言列表"),
                    MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2,
                )
            };
            if answer != IDYES {
                return Ok(());
            }
            codes = languages::defaults();
            index = 0;
        }
        _ if index >= codes.len() => return Ok(()),
        UP if index > 0 => {
            codes.swap(index, index - 1);
            index -= 1;
        }
        DOWN if index + 1 < codes.len() => {
            codes.swap(index, index + 1);
            index += 1;
        }
        REMOVE if codes.len() > 1 => {
            codes.remove(index);
        }
        _ => return Ok(()),
    }
    if unsafe { GetWindowLongPtrW(parent, GWLP_USERDATA) } == ptr as isize {
        unsafe {
            (*ptr).outbound_languages = codes.clone();
        }
        refresh(page, &codes, index)?;
    }
    Ok(())
}

unsafe extern "system" fn page_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> isize {
    if msg == WM_COMMAND {
        let id = wp.0 & 0xffff;
        let notification = wp.0 >> 16;
        let result = if is_action(id) && notification == BN_CLICKED as usize {
            action(hwnd, id)
        } else if id == LIST as usize && notification == LBN_SELCHANGE as usize {
            update_actions(hwnd)
        } else {
            return 0;
        };
        if let Err(err) = result {
            unsafe {
                show_message(hwnd, "外译设置失败", &err.to_string());
            }
        }
        return 1;
    }
    dialog_style(hwnd, msg, wp, lp)
}

fn dialog_style(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> isize {
    if let Some(result) = theme::handle_message(hwnd, msg, wp) {
        return result.0;
    }
    unsafe {
        match msg {
            WM_CTLCOLORDLG => theme::surface_brush().0 as isize,
            WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT => {
                crate::ui::edit::handle_modern_edit_color(hwnd, wp, lp, msg == WM_CTLCOLORSTATIC)
                    .unwrap_or_else(|| theme::control_background(wp))
                    .0
            }
            WM_DRAWITEM => isize::from(
                crate::ui::listbox::draw_owner_draw_listbox_item(lp.0 as _)
                    || crate::ui::button::draw_owner_draw_button(lp.0 as _),
            ),
            WM_MEASUREITEM => isize::from(crate::ui::listbox::measure_owner_draw_listbox_item(
                lp.0 as _,
            )),
            WM_PAINT => {
                use windows::Win32::Graphics::Gdi::{BeginPaint, EndPaint, PAINTSTRUCT};
                let mut info = PAINTSTRUCT::default();
                let _ = BeginPaint(hwnd, &mut info);
                let _ = EndPaint(hwnd, &info);
                crate::ui::edit::paint_modern_edit_border(hwnd, EDIT);
                1
            }
            _ => 0,
        }
    }
}

mod picker;
