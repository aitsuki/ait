use super::*;
use std::cell::RefCell;
use std::collections::HashSet;

struct Picker {
    available: Vec<(&'static str, &'static str, &'static str)>,
    visible: Vec<&'static str>,
    selected: HashSet<&'static str>,
    error: Option<AppError>,
}

pub(super) fn choose(parent: HWND, existing: &[String]) -> Result<Vec<String>> {
    let state = RefCell::new(Picker {
        available: languages::ALL
            .iter()
            .copied()
            .filter(|(code, _, _)| !existing.iter().any(|added| added == code))
            .collect(),
        visible: Vec::new(),
        selected: HashSet::new(),
        error: None,
    });
    let mut template = EmptyDialog::default();
    template.header.style = (WS_POPUP | WS_CAPTION | WS_SYSMENU).0 | DS_MODALFRAME as u32;
    // The modal call owns the message loop until the dialog is destroyed.
    let result = unsafe {
        DialogBoxIndirectParamW(
            None,
            &template.header,
            Some(parent),
            Some(dialog_proc),
            LPARAM(&state as *const _ as isize),
        )
    };
    let state = state.into_inner();
    if let Some(err) = state.error {
        return Err(err);
    }
    if result == -1 {
        return Err(AppError::Windows("创建添加语言对话框失败".into()));
    }
    if result != IDOK.0 as isize {
        return Ok(Vec::new());
    }
    Ok(state
        .available
        .into_iter()
        .filter(|(code, _, _)| state.selected.contains(code))
        .map(|(code, _, _)| code.to_owned())
        .collect())
}

impl Picker {
    fn position(hwnd: HWND) -> windows::core::Result<()> {
        let mut bounds = RECT {
            right: scale(492),
            bottom: scale(450),
            ..Default::default()
        };
        let mut owner = RECT::default();
        unsafe {
            SetWindowTextW(hwnd, w!("添加语言"))?;
            GetWindowRect(GetParent(hwnd)?, &mut owner)?;
            AdjustWindowRectEx(
                &mut bounds,
                WINDOW_STYLE(GetWindowLongW(hwnd, GWL_STYLE) as u32),
                false,
                WINDOW_EX_STYLE(GetWindowLongW(hwnd, GWL_EXSTYLE) as u32),
            )?;
            let width = bounds.right - bounds.left;
            let height = bounds.bottom - bounds.top;
            let (x, y) = settings_window_center_position(
                (owner.left, owner.top, owner.right, owner.bottom),
                (width, height),
            );
            MoveWindow(hwnd, x, y, width, height, false)
        }
    }

    fn init(&mut self, hwnd: HWND) -> Result<()> {
        Self::position(hwnd)
            .map_err(|err| AppError::Windows(format!("初始化添加语言对话框失败: {err}")))?;
        create_static_with_id(
            hwnd,
            "搜索中文名、英文名或语言代码（可多选）",
            18,
            16,
            456,
            24,
            0,
        )?;
        let search = create_edit(hwnd, "", 18, 46, 456, CONTROL_HEIGHT, false, EDIT)?;
        let list = create_control(
            hwnd,
            "LISTBOX",
            "",
            18,
            94,
            456,
            288,
            LIST as isize,
            WS_VSCROLL
                | WINDOW_STYLE(
                    (LBS_NOTIFY
                        | LBS_MULTIPLESEL
                        | LBS_OWNERDRAWFIXED
                        | LBS_HASSTRINGS
                        | LBS_NOINTEGRALHEIGHT) as u32,
                ),
            false,
        )?;
        crate::ui::listbox::install_modern_listbox_tracking(list)?;
        create_button(hwnd, "添加", 254, 398, 112, CONTROL_HEIGHT, ID_SAVE)?;
        create_button(hwnd, "取消", 378, 398, 96, CONTROL_HEIGHT, ID_CANCEL)?;
        self.filter(hwnd)?;
        theme::initialize_window(hwnd);
        unsafe {
            let _ = windows::Win32::UI::Input::KeyboardAndMouse::SetFocus(Some(search));
        }
        Ok(())
    }

    fn filter(&mut self, hwnd: HWND) -> Result<()> {
        let query = read_control_text(hwnd, EDIT)?.trim().to_lowercase();
        let list = control(hwnd, LIST)?;
        list_message(list, LB_RESETCONTENT, 0, 0);
        self.visible.clear();
        for &(code, chinese, english) in &self.available {
            let label = format!("{chinese}    {english}    {code}");
            if !label.to_lowercase().contains(&query) {
                continue;
            }
            append(list, &label)?;
            if self.selected.contains(code) {
                list_message(list, LB_SETSEL, 1, self.visible.len() as isize);
            }
            self.visible.push(code);
        }
        self.update_button(hwnd)
    }

    fn selection_changed(&mut self, hwnd: HWND) -> Result<()> {
        let list = control(hwnd, LIST)?;
        // Only update visible rows: selections survive changes to the query.
        for (index, &code) in self.visible.iter().enumerate() {
            if list_message(list, LB_GETSEL, index, 0) > 0 {
                self.selected.insert(code);
            } else {
                self.selected.remove(code);
            }
        }
        self.update_button(hwnd)
    }

    fn update_button(&self, hwnd: HWND) -> Result<()> {
        let count = self.selected.len();
        set_control_text(hwnd, ID_SAVE as i32, &format!("添加 ({count})"))?;
        unsafe {
            let _ = EnableWindow(control(hwnd, ID_SAVE as i32)?, count > 0);
        }
        Ok(())
    }
}

unsafe extern "system" fn dialog_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> isize {
    if msg == WM_INITDIALOG {
        unsafe {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, lp.0);
        }
    } else if msg != WM_COMMAND && msg != WM_CLOSE {
        return dialog_style(hwnd, msg, wp, lp);
    }
    let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *const RefCell<Picker>;
    let Some(state) = (unsafe { ptr.as_ref() }) else {
        return 0;
    };
    let Ok(mut state) = state.try_borrow_mut() else {
        return 0;
    };
    let id = (wp.0 & 0xffff) as isize;
    let notification = (wp.0 >> 16) as u32;
    let result = if msg == WM_INITDIALOG {
        state.init(hwnd)
    } else if msg == WM_CLOSE || id == ID_CANCEL || id == IDCANCEL.0 as isize {
        unsafe {
            let _ = EndDialog(hwnd, IDCANCEL.0 as isize);
        }
        return 1;
    } else if id == ID_SAVE || id == IDOK.0 as isize {
        if !state.selected.is_empty() {
            unsafe {
                let _ = EndDialog(hwnd, IDOK.0 as isize);
            }
        }
        return 1;
    } else if id == EDIT as isize && notification == EN_CHANGE {
        state.filter(hwnd)
    } else if id == LIST as isize && notification == LBN_SELCHANGE {
        state.selection_changed(hwnd)
    } else {
        return 0;
    };
    if let Err(err) = result {
        state.error = Some(err);
        unsafe {
            let _ = EndDialog(hwnd, IDCANCEL.0 as isize);
        }
    }
    // WM_INITDIALOG returns FALSE when focus was assigned explicitly.
    isize::from(msg != WM_INITDIALOG)
}
