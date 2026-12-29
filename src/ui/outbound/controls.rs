use super::*;
use theme::RgbColor;

pub(super) const INPUT: i32 = 4101;
pub(super) const OUTPUT: i32 = 4102;
pub(super) const SUBMIT: i32 = 4104;
pub(super) const CLEAR: i32 = 4105;
pub(super) const COPY: i32 = 4106;
// These local IDs select the shared owner-drawn combo renderer.
pub(super) const LANGUAGE: i32 = 3125;
pub(super) const PROFILE: i32 = 2106;
const MARGIN: i32 = 8;
const GAP: i32 = 6;
const SPLITTER: i32 = 10;
const PANE_TOP: i32 = MARGIN + theme::CONTROL_HEIGHT + GAP;

pub(super) fn placement(draft: &Draft) -> (i32, i32, i32, i32) {
    let mut point = POINT::default();
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    unsafe {
        if let Some((x, y)) = draft.position {
            point = POINT { x, y };
        } else {
            let _ = GetCursorPos(&mut point);
        }
        let monitor = MonitorFromPoint(point, MONITOR_DEFAULTTONEAREST);
        if !GetMonitorInfoW(monitor, &mut info).as_bool() {
            info.rcWork.right = GetSystemMetrics(SM_CXSCREEN);
            info.rcWork.bottom = GetSystemMetrics(SM_CYSCREEN);
        }
    }
    let r = info.rcWork;
    // Saved window rectangles are physical pixels; scale only first-run defaults.
    let (width, height) = if draft.position.is_none() {
        (scale(draft.width), scale(draft.height))
    } else {
        (draft.width, draft.height)
    };
    let width = width.max(scale(MIN_WIDTH)).min(r.right - r.left);
    let height = height.max(scale(MIN_HEIGHT)).min(r.bottom - r.top);
    let (x, y) = draft.position.unwrap_or((
        r.left + (r.right - r.left - width) / 2,
        r.top + (r.bottom - r.top - height) / 2,
    ));
    (
        x.clamp(r.left, r.right - width),
        y.clamp(r.top, r.bottom - height),
        width,
        height,
    )
}

impl State {
    pub(super) fn child(&self, id: i32) -> HWND {
        unsafe { GetDlgItem(Some(self.hwnd), id).unwrap_or_default() }
    }

    pub(super) fn create_controls(&self) -> Result<()> {
        let create = |id: i32, class: PCWSTR, text: &str, style: WINDOW_STYLE| -> Result<HWND> {
            let hwnd = unsafe {
                CreateWindowExW(
                    WINDOW_EX_STYLE::default(),
                    class,
                    &HSTRING::from(text),
                    WS_CHILD | WS_VISIBLE | style,
                    0,
                    0,
                    scale(100),
                    scale(32),
                    Some(self.hwnd),
                    Some(HMENU(id as _)),
                    None,
                    None,
                )
                .map_err(|e| AppError::Windows(e.to_string()))?
            };
            font::apply_ui_font(hwnd)?;
            Ok(hwnd)
        };
        let edit = WS_TABSTOP
            | WS_VSCROLL
            | WINDOW_STYLE((ES_MULTILINE | ES_AUTOVSCROLL | ES_WANTRETURN) as u32);
        let input = create(INPUT, w!("EDIT"), "", edit)?;
        unsafe {
            SendMessageW(input, EM_LIMITTEXT, Some(WPARAM(0x7ffffffe)), None);
        }
        for id in [LANGUAGE, PROFILE] {
            let style = WS_TABSTOP
                | WS_VSCROLL
                | WINDOW_STYLE((CBS_DROPDOWNLIST | CBS_HASSTRINGS | CBS_OWNERDRAWFIXED) as u32);
            let hwnd = create(id, w!("COMBOBOX"), "", style)?;
            combo::install_modern_combo_tracking(hwnd)?;
        }
        for (id, text) in [(CLEAR, "清空"), (COPY, "复制"), (SUBMIT, "翻译")] {
            let hwnd = create(
                id,
                w!("BUTTON"),
                text,
                WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
            )?;
            let role = if id == SUBMIT {
                button::ButtonRole::OutboundPrimary
            } else {
                button::ButtonRole::Secondary
            };
            button::install_owner_draw_button_hover(hwnd, role)?;
        }
        create(
            OUTPUT,
            w!("EDIT"),
            "",
            edit | WINDOW_STYLE(ES_READONLY as u32),
        )?;
        Ok(())
    }

    pub(super) fn populate(&self, settings: &AppSettings) {
        let mut languages = settings.outbound_languages.clone();
        if languages.is_empty() {
            languages = crate::languages::defaults();
        }
        let profiles = settings.translator_profiles.clone();
        let (lang, profile) = {
            let d = self.draft.borrow();
            (
                languages.iter().position(|c| *c == d.language),
                profiles.iter().position(|p| p.id == d.profile),
            )
        };
        fill_combo(
            self.child(LANGUAGE),
            languages.iter().map(|c| crate::languages::name(c)),
            lang,
        );
        fill_combo(
            self.child(PROFILE),
            profiles.iter().map(|p| p.name.as_str()),
            profile,
        );
        self.languages.replace(languages);
        self.profiles.replace(profiles);
    }

    pub(super) fn label(&self, id: i32, text: &str) {
        unsafe {
            let _ = SetWindowTextW(self.child(id), &HSTRING::from(text));
        }
        if matches!(id, INPUT | OUTPUT) {
            update_scrollbar(self.child(id));
        }
    }

    pub(super) fn render_text(&self) {
        let input = self.draft.borrow().input.clone();
        self.label(INPUT, &input);
        self.render_output();
    }

    pub(super) fn render_output(&self) {
        let result = self.draft.borrow().result.clone();
        self.label(OUTPUT, &windows_lines(&result));
        unsafe {
            let _ = KillTimer(Some(self.hwnd), COPIED);
            let _ = EnableWindow(self.child(COPY), !result.is_empty());
        }
        self.label(COPY, "复制");
    }

    pub(super) fn copy(&self) {
        let text = windows_lines(&self.draft.borrow().result);
        if text.is_empty() {
            return;
        }
        let copied = copy_text(self.hwnd, &text).is_ok();
        self.label(COPY, if copied { "已复制" } else { "复制失败" });
        unsafe {
            SetTimer(Some(self.hwnd), COPIED, 1500, None);
        }
    }

    fn pane_space(&self) -> (i32, i32) {
        let mut r = RECT::default();
        unsafe {
            let _ = GetClientRect(self.hwnd, &mut r);
        }
        let reserved = 2 * scale(PANE_TOP) + scale(SPLITTER);
        (r.right, (r.bottom - reserved).max(2 * scale(30)))
    }

    pub(super) fn layout(&self) {
        let (width, space) = self.pane_space();
        let margin = scale(MARGIN);
        let gap = scale(GAP);
        let button = scale(theme::CONTROL_HEIGHT);
        let inner = width - 2 * margin;
        let top = scale(PANE_TOP);
        let input_h =
            ((space as f32 * self.draft.borrow().ratio) as i32).clamp(scale(30), space - scale(30));
        let output_y = top + input_h + scale(SPLITTER);
        let footer = output_y + space - input_h + gap;
        let place = |id, x, y, w, h| unsafe {
            let hwnd = self.child(id);
            let _ = MoveWindow(hwnd, x, y, w, h, true);
            if matches!(id, INPUT | OUTPUT) {
                let mut rect = RECT::default();
                let _ = GetClientRect(hwnd, &mut rect);
                rect.left += gap;
                rect.right -= gap;
                rect.top += scale(5);
                rect.bottom -= scale(5);
                SendMessageW(
                    hwnd,
                    EM_SETRECTNP,
                    None,
                    Some(LPARAM(&rect as *const _ as isize)),
                );
                update_scrollbar(hwnd);
                let _ = InvalidateRect(Some(hwnd), None, true);
            }
        };
        let right = width - margin;
        let language = scale(132).min((inner - gap) * 2 / 5);
        let profile = scale(180).min(inner - language - gap);
        place(LANGUAGE, margin, margin, language, scale(220));
        place(PROFILE, right - profile, margin, profile, scale(220));
        place(INPUT, margin, top, inner, input_h);
        self.grip.set(top + input_h + scale(SPLITTER) / 2);
        place(OUTPUT, margin, output_y, inner, space - input_h);
        let action = scale(theme::BUTTON_MIN_WIDTH);
        place(CLEAR, margin, footer, action, button);
        place(COPY, right - 2 * action - margin, footer, action, button);
        place(SUBMIT, right - action, footer, action, button);
        unsafe {
            let _ = InvalidateRect(Some(self.hwnd), None, true);
        }
    }

    pub(super) fn drag(&self, msg: u32, y: i32) {
        let hit = (y - self.grip.get()).abs() <= scale(SPLITTER) / 2;
        unsafe {
            match msg {
                WM_LBUTTONDOWN if hit => {
                    self.dragging.set(true);
                    SetCapture(self.hwnd);
                }
                WM_MOUSEMOVE if hit || self.dragging.get() => {
                    if let Ok(cursor) = LoadCursorW(None, IDC_SIZENS) {
                        SetCursor(Some(cursor));
                    }
                    if self.dragging.get() {
                        let (_, space) = self.pane_space();
                        self.draft.borrow_mut().ratio =
                            ((y - scale(PANE_TOP) - scale(SPLITTER) / 2) as f32 / space as f32)
                                .clamp(0.1, 0.9);
                        self.layout();
                    }
                }
                WM_LBUTTONUP | WM_CAPTURECHANGED | WM_CANCELMODE
                    if self.dragging.replace(false) =>
                {
                    if msg != WM_CAPTURECHANGED {
                        let _ = ReleaseCapture();
                    }
                    self.save();
                }
                _ => {}
            }
        }
    }
}

// Multiline EDIT reports wrapped lines, including a trailing empty line.
pub(super) fn update_scrollbar(hwnd: HWND) {
    use windows::Win32::UI::Controls::{EM_GETLINECOUNT, EM_GETRECT, ShowScrollBar};
    unsafe {
        let mut rect = RECT::default();
        SendMessageW(
            hwnd,
            EM_GETRECT,
            None,
            Some(LPARAM(&mut rect as *mut _ as isize)),
        );
        let lines = SendMessageW(hwnd, EM_GETLINECOUNT, None, None).0 as i32;
        let dc = GetDC(Some(hwnd));
        if dc.is_invalid() {
            return;
        }
        let font = SendMessageW(hwnd, WM_GETFONT, None, None);
        let previous = SelectObject(dc, HGDIOBJ(font.0 as _));
        let mut metrics = TEXTMETRICW::default();
        let _ = GetTextMetricsW(dc, &mut metrics);
        SelectObject(dc, previous);
        ReleaseDC(Some(hwnd), dc);
        let visible = (rect.bottom - rect.top) / metrics.tmHeight.max(1);
        let shown = GetWindowLongW(hwnd, GWL_STYLE) as u32 & WS_VSCROLL.0 != 0;
        if shown != (lines > visible.max(1)) {
            let _ = ShowScrollBar(hwnd, SB_VERT, !shown);
        }
    }
}

fn fill_combo<'a>(hwnd: HWND, items: impl Iterator<Item = &'a str>, selected: Option<usize>) {
    unsafe {
        SendMessageW(hwnd, CB_RESETCONTENT, None, None);
        for item in items {
            let text = HSTRING::from(item);
            SendMessageW(
                hwnd,
                CB_ADDSTRING,
                None,
                Some(LPARAM(text.as_ptr() as isize)),
            );
        }
        if let Some(index) = selected {
            SendMessageW(hwnd, CB_SETCURSEL, Some(WPARAM(index)), None);
        }
        let _ = InvalidateRect(Some(hwnd), None, true);
    }
}

pub(super) fn get_text(hwnd: HWND) -> String {
    unsafe {
        let mut buf = vec![0; GetWindowTextLengthW(hwnd) as usize + 1];
        let len = GetWindowTextW(hwnd, &mut buf) as usize;
        String::from_utf16_lossy(&buf[..len])
    }
}

fn windows_lines(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\n', "\r\n")
}

fn copy_text(owner: HWND, text: &str) -> windows::core::Result<()> {
    use windows::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
    };
    use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};
    let wide: Vec<u16> = text.encode_utf16().chain([0]).collect();
    unsafe {
        let block = GlobalAlloc(GMEM_MOVEABLE, wide.len() * 2)?;
        let ptr = GlobalLock(block);
        if ptr.is_null() {
            let error = windows::core::Error::from_thread();
            let _ = GlobalFree(Some(block));
            return Err(error);
        }
        std::ptr::copy_nonoverlapping(wide.as_ptr(), ptr.cast(), wide.len());
        let _ = GlobalUnlock(block);
        let result = OpenClipboard(Some(owner)).and_then(|_| {
            let write = EmptyClipboard().and_then(|_| SetClipboardData(13, Some(HANDLE(block.0))));
            let _ = CloseClipboard();
            write
        });
        if result.is_err() {
            let _ = GlobalFree(Some(block));
        }
        result.map(|_| ())
    }
}

pub(super) fn canvas() -> HBRUSH {
    use std::sync::OnceLock;
    static BRUSHES: [OnceLock<isize>; 2] = [const { OnceLock::new() }; 2];
    let dark = theme::is_dark();
    let color = if dark {
        RgbColor::new(34, 42, 50)
    } else {
        RgbColor::new(240, 244, 247)
    };
    HBRUSH(
        *BRUSHES[dark as usize]
            .get_or_init(|| unsafe { CreateSolidBrush(color.colorref()).0 as isize }) as _,
    )
}

pub(super) fn colors(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let (editor, divider) = if theme::is_dark() {
        (0x1C232B, 0x35414A)
    } else {
        (0xFAFCFD, 0xDBE3E9)
    };
    let rgb = |v: u32| RgbColor::new((v >> 16) as u8, (v >> 8) as u8, v as u8).colorref();
    unsafe {
        let dc = HDC(wp.0 as _);
        let brush = HBRUSH(GetStockObject(DC_BRUSH).0);
        if msg == WM_ERASEBKGND {
            let mut r = RECT::default();
            let _ = GetClientRect(hwnd, &mut r);
            FillRect(dc, &r, canvas());
            if let Some(state) = (GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const State).as_ref() {
                let y = state.grip.get();
                let grip = RECT {
                    left: scale(MARGIN),
                    right: r.right - scale(MARGIN),
                    top: y,
                    bottom: y + 1,
                };
                SetDCBrushColor(dc, rgb(divider));
                FillRect(dc, &grip, brush);
            }
            return LRESULT(1);
        }
        if let Some(result) = combo::handle_modern_combo_color(wp, lp) {
            return result;
        }
        let fill = rgb(editor);
        SetDCBrushColor(dc, fill);
        SetBkColor(dc, fill);
        SetTextColor(dc, rgb(if theme::is_dark() { 0xDFE9F3 } else { 0x26384A }));
        LRESULT(brush.0 as isize)
    }
}
