use std::cell::{Cell, RefCell};
use std::sync::mpsc::{self, Receiver, TryRecvError};

use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::{EM_LIMITTEXT, EM_SETRECTNP, EM_SETSEL};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, w};

use crate::config::{AppSettings, TranslatorProfile};
use crate::error::{AppError, Result};
use crate::outbound::{Draft, translate};
use crate::ui::{button, combo, font, icon, theme};
use theme::scale;

mod controls;
use controls::*;

const SAVE: usize = 1;
const POLL: usize = 2;
const COPIED: usize = 3;
const PIN_COMMAND: usize = 0x1010;
const MIN_WIDTH: i32 = 320;
const MIN_HEIGHT: i32 = 220;

pub struct OutboundWindow {
    // The allocation stays fixed until after DestroyWindow returns. The window
    // procedure only ever gets shared references, including during SendMessage.
    state: Box<State>,
}

struct State {
    hwnd: HWND,
    draft: RefCell<Draft>,
    languages: RefCell<Vec<String>>,
    profiles: RefCell<Vec<TranslatorProfile>>,
    undo: RefCell<Option<Draft>>,
    worker: RefCell<Option<Receiver<Result<String>>>>,
    invalidated: Cell<bool>,
    pinned: Cell<bool>,
    save_failed: Cell<bool>,
    dragging: Cell<bool>,
    grip: Cell<i32>,
}

impl OutboundWindow {
    pub fn new(settings: &AppSettings) -> Result<Self> {
        let mut draft = Draft::load()?;
        draft.reconcile(settings);
        let hwnd = create_window(&draft).map_err(|e| AppError::Windows(e.to_string()))?;
        unsafe {
            let menu = GetSystemMenu(hwnd, false);
            let _ = InsertMenuW(
                menu,
                SC_CLOSE,
                MF_BYCOMMAND | MF_STRING,
                PIN_COMMAND,
                w!("窗口置顶"),
            );
        }
        let window = Self {
            state: Box::new(State {
                hwnd,
                draft: RefCell::new(draft),
                languages: RefCell::default(),
                profiles: RefCell::default(),
                undo: RefCell::default(),
                worker: RefCell::default(),
                invalidated: Cell::default(),
                pinned: Cell::default(),
                save_failed: Cell::default(),
                dragging: Cell::default(),
                grip: Cell::default(),
            }),
        };
        let state = window.state.as_ref();
        state.create_controls()?;
        state.populate(settings);
        state.render_text();
        unsafe {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, state as *const State as isize);
        }
        state.layout();
        theme::initialize_window(hwnd);
        Ok(window)
    }

    pub fn show(&mut self) {
        let s = self.state.as_ref();
        unsafe {
            if !IsWindowVisible(s.hwnd).as_bool()
                && !IsIconic(s.hwnd).as_bool()
                && !IsZoomed(s.hwnd).as_bool()
            {
                let (x, y, w, h) = placement(&s.draft.borrow());
                let _ = SetWindowPos(s.hwnd, None, x, y, w, h, SWP_NOACTIVATE | SWP_NOZORDER);
            }
            let mode = if IsIconic(s.hwnd).as_bool() {
                SW_RESTORE
            } else {
                SW_SHOW
            };
            let _ = ShowWindow(s.hwnd, mode);
            let _ = SetForegroundWindow(s.hwnd);
            let _ = SetFocus(Some(s.child(INPUT)));
        }
    }

    pub fn refresh(&mut self, settings: &AppSettings) {
        let s = self.state.as_ref();
        let old = s.selected_profile();
        let changed = s.draft.borrow_mut().reconcile(settings);
        s.populate(settings);
        if changed || old != s.selected_profile() {
            s.edited();
            s.save();
        }
        theme::initialize_window(s.hwnd);
    }

    pub fn handle_dialog_message(&mut self, msg: &mut MSG) -> bool {
        let s = self.state.as_ref();
        unsafe {
            if msg.hwnd != s.hwnd && !IsChild(s.hwnd, msg.hwnd).as_bool() {
                return false;
            }
            if msg.message == WM_KEYDOWN {
                let key = msg.wParam.0 as u16;
                if key == VK_ESCAPE.0 {
                    s.hide();
                    return true;
                }
                if GetKeyState(VK_CONTROL.0 as i32) < 0 {
                    if key == VK_RETURN.0 {
                        s.submit();
                        return true;
                    }
                    if key == VK_Z.0 && s.undo_clear() {
                        return true;
                    }
                    if key == VK_A.0 && matches!(GetDlgCtrlID(msg.hwnd), INPUT | OUTPUT) {
                        SendMessageW(msg.hwnd, EM_SETSEL, Some(WPARAM(0)), Some(LPARAM(-1)));
                        return true;
                    }
                }
            }
            IsDialogMessageW(s.hwnd, msg).as_bool()
        }
    }

    pub fn flush(&mut self) {
        self.state.save();
    }
}

impl Drop for OutboundWindow {
    fn drop(&mut self) {
        unsafe {
            SetWindowLongPtrW(self.state.hwnd, GWLP_USERDATA, 0);
            let _ = DestroyWindow(self.state.hwnd);
        }
    }
}

impl State {
    fn selected_profile(&self) -> Option<TranslatorProfile> {
        let d = self.draft.borrow();
        self.profiles
            .borrow()
            .iter()
            .find(|p| p.id == d.profile)
            .cloned()
    }

    fn save(&self) {
        unsafe {
            let _ = KillTimer(Some(self.hwnd), SAVE);
            let mut rect = RECT::default();
            if !IsIconic(self.hwnd).as_bool()
                && !IsZoomed(self.hwnd).as_bool()
                && GetWindowRect(self.hwnd, &mut rect).is_ok()
            {
                let mut d = self.draft.borrow_mut();
                d.position = Some((rect.left, rect.top));
                d.width = rect.right - rect.left;
                d.height = rect.bottom - rect.top;
            }
        }
        let failed = match self.draft.borrow().save() {
            Ok(()) => false,
            Err(e) => {
                tracing::warn!(error=%e,"save outbound draft failed");
                true
            }
        };
        if self.save_failed.replace(failed) != failed {
            let title = if failed {
                w!("外译 · 草稿保存失败")
            } else {
                w!("外译")
            };
            unsafe {
                let _ = SetWindowTextW(self.hwnd, title);
            }
        }
    }

    fn hide(&self) {
        unsafe {
            if self.dragging.replace(false) {
                let _ = ReleaseCapture();
            }
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
        self.save();
    }

    fn edited(&self) {
        self.undo.take();
        self.invalidated.set(true);
        // Errors are display-only. Keep any actual translation until the next submit.
        if self.draft.borrow().result.is_empty()
            && unsafe { GetWindowTextLengthW(self.child(OUTPUT)) } > 0
        {
            self.label(OUTPUT, "");
        }
    }

    fn clear(&self) {
        let previous = self.draft.borrow().clone();
        if previous.input.is_empty() && previous.result.is_empty() {
            return;
        }
        self.invalidated.set(true);
        {
            let mut d = self.draft.borrow_mut();
            d.input.clear();
            d.result.clear();
        }
        self.render_text();
        self.undo.replace(Some(previous));
        self.save();
        unsafe {
            let _ = SetFocus(Some(self.child(INPUT)));
        }
    }

    fn undo_clear(&self) -> bool {
        let Some(old) = self.undo.take() else {
            return false;
        };
        {
            let mut d = self.draft.borrow_mut();
            d.input = old.input;
            d.result = old.result;
        }
        self.render_text();
        self.save();
        true
    }

    fn submit(&self) {
        if self.worker.borrow().is_some() {
            return;
        }
        let (text, language) = {
            let d = self.draft.borrow();
            (d.input.clone(), d.language.clone())
        };
        self.draft.borrow_mut().result.clear();
        self.render_output();
        self.save();
        if text.trim().is_empty() {
            unsafe {
                let _ = SetFocus(Some(self.child(INPUT)));
            }
            return;
        }
        let Some(profile) = self.selected_profile() else {
            self.label(OUTPUT, "请选择翻译服务");
            return;
        };
        let (tx, rx) = mpsc::channel();
        if std::thread::Builder::new()
            .name("outbound".into())
            .spawn(move || {
                let _ = tx.send(translate(&profile, text, language));
            })
            .is_err()
        {
            self.label(OUTPUT, "无法启动翻译线程");
            return;
        }
        self.worker.replace(Some(rx));
        self.invalidated.set(false);
        unsafe {
            let _ = EnableWindow(self.child(SUBMIT), false);
            SetTimer(Some(self.hwnd), POLL, 80, None);
        }
        self.label(SUBMIT, "翻译中…");
    }

    fn stop_waiting(&self) {
        // Dropping the receiver keeps a superseded request from updating the panel.
        if self.worker.take().is_none() {
            return;
        }
        self.label(SUBMIT, "翻译");
        unsafe {
            let _ = KillTimer(Some(self.hwnd), POLL);
            let _ = EnableWindow(self.child(SUBMIT), true);
        }
    }

    fn poll(&self) {
        let reply = self.worker.borrow().as_ref().map(Receiver::try_recv);
        let result = match reply {
            None | Some(Err(TryRecvError::Empty)) => return,
            Some(Err(TryRecvError::Disconnected)) => {
                Err(AppError::Translate("翻译线程意外退出".into()))
            }
            Some(Ok(result)) => result,
        };
        self.stop_waiting();
        if self.invalidated.get() {
            return;
        }
        match result {
            Ok(text) => {
                self.draft.borrow_mut().result = text;
                self.render_output();
                self.save();
            }
            Err(e) => self.label(OUTPUT, &e.user_summary()),
        }
    }

    fn toggle_pin(&self) {
        let pinned = !self.pinned.get();
        let order = if pinned { HWND_TOPMOST } else { HWND_NOTOPMOST };
        unsafe {
            if SetWindowPos(
                self.hwnd,
                Some(order),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            )
            .is_ok()
            {
                self.pinned.set(pinned);
                let mark = if pinned { MF_CHECKED } else { MF_UNCHECKED };
                CheckMenuItem(
                    GetSystemMenu(self.hwnd, false),
                    PIN_COMMAND as u32,
                    (MF_BYCOMMAND | mark).0,
                );
            }
        }
    }

    fn command(&self, id: i32, event: u32) {
        match id {
            INPUT if event == EN_CHANGE => {
                let text = get_text(self.child(INPUT));
                let changed = self.draft.borrow().input != text;
                if changed {
                    self.draft.borrow_mut().input = text;
                    update_scrollbar(self.child(INPUT));
                    self.edited();
                    unsafe {
                        SetTimer(Some(self.hwnd), SAVE, 300, None);
                    }
                }
            }
            LANGUAGE | PROFILE => unsafe {
                let hwnd = self.child(id);
                match event {
                    CBN_DROPDOWN | CBN_CLOSEUP => {
                        combo::set_combo_dropped(hwnd, event == CBN_DROPDOWN);
                        if event == CBN_DROPDOWN {
                            combo::prepare_modern_combo_dropdown(hwnd);
                        }
                        combo::invalidate_modern_combo_for_child(self.hwnd, hwnd);
                    }
                    CBN_SELCHANGE => {
                        let index = SendMessageW(hwnd, CB_GETCURSEL, None, None).0 as usize;
                        {
                            let mut d = self.draft.borrow_mut();
                            if id == LANGUAGE {
                                let langs = self.languages.borrow();
                                let Some(code) = langs.get(index) else {
                                    return;
                                };
                                if d.language == *code {
                                    return;
                                }
                                d.language.clone_from(code);
                            } else {
                                let profiles = self.profiles.borrow();
                                let Some(p) = profiles.get(index) else {
                                    return;
                                };
                                if d.profile == p.id {
                                    return;
                                }
                                d.profile.clone_from(&p.id);
                            }
                        }
                        self.edited();
                        if id == LANGUAGE && !self.draft.borrow().input.trim().is_empty() {
                            self.stop_waiting();
                            self.submit();
                        } else {
                            self.save();
                        }
                    }
                    _ => {}
                }
            },
            _ if event != BN_CLICKED => {}
            CLEAR => self.clear(),
            COPY => self.copy(),
            SUBMIT => self.submit(),
            _ => {}
        }
    }
}

fn create_window(draft: &Draft) -> windows::core::Result<HWND> {
    unsafe {
        let instance = HINSTANCE(GetModuleHandleW(None)?.0);
        let class = WNDCLASSW {
            hInstance: instance,
            lpszClassName: w!("AitOutbound"),
            lpfnWndProc: Some(window_proc),
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            hIcon: icon::load_app_icon(32, 32),
            ..Default::default()
        };
        if RegisterClassW(&class) == 0 && GetLastError() != ERROR_CLASS_ALREADY_EXISTS {
            return Err(windows::core::Error::from_thread());
        }
        let (x, y, width, height) = placement(draft);
        CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            class.lpszClassName,
            w!("外译"),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            x,
            y,
            width,
            height,
            None,
            None,
            Some(instance),
            None,
        )
    }
}

unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            crate::ui::theme_windows::WM_CANVAS_BRUSH => return LRESULT(canvas().0 as isize),
            WM_GETMINMAXINFO => {
                (*(lp.0 as *mut MINMAXINFO)).ptMinTrackSize = POINT {
                    x: scale(MIN_WIDTH),
                    y: scale(MIN_HEIGHT),
                };
                return LRESULT(0);
            }
            WM_MEASUREITEM if combo::measure_owner_draw_combo_item(lp.0 as _) => return LRESULT(1),
            WM_DRAWITEM
                if combo::draw_owner_draw_combo_item(lp.0 as _)
                    || button::draw_owner_draw_button(lp.0 as _) =>
            {
                return LRESULT(1);
            }
            WM_ERASEBKGND | WM_CTLCOLOREDIT | WM_CTLCOLORSTATIC => {
                return colors(hwnd, msg, wp, lp);
            }
            _ => {}
        }
        if let Some(result) = theme::handle_message(hwnd, msg, wp) {
            return result;
        }
        let Some(s) = (GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const State).as_ref() else {
            return DefWindowProcW(hwnd, msg, wp, lp);
        };
        match msg {
            WM_CLOSE => s.hide(),
            WM_SYSCOMMAND if wp.0 & 0xfff0 == PIN_COMMAND => s.toggle_pin(),
            WM_ENDSESSION if wp.0 != 0 => s.save(),
            WM_COMMAND => s.command((wp.0 & 0xffff) as i32, (wp.0 >> 16) as u32),
            WM_TIMER => match wp.0 {
                SAVE => s.save(),
                POLL => s.poll(),
                COPIED => {
                    let _ = KillTimer(Some(hwnd), COPIED);
                    s.label(COPY, "复制");
                }
                _ => {}
            },
            WM_SIZE if wp.0 != SIZE_MINIMIZED as usize => s.layout(),
            WM_EXITSIZEMOVE => s.save(),
            WM_LBUTTONDOWN | WM_MOUSEMOVE | WM_LBUTTONUP | WM_CAPTURECHANGED | WM_CANCELMODE => {
                s.drag(msg, (lp.0 >> 16) as i16 as i32)
            }
            _ => return DefWindowProcW(hwnd, msg, wp, lp),
        }
        LRESULT(0)
    }
}
