use crate::error::{AppError, Result};
use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Modifiers {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub win: bool,
}

impl Modifiers {
    pub fn any(self) -> bool {
        self.ctrl || self.alt || self.shift || self.win
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyCode {
    Char(char),
    Function(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hotkey {
    pub modifiers: Modifiers,
    pub key: KeyCode,
}

impl FromStr for Hotkey {
    type Err = AppError;

    fn from_str(input: &str) -> Result<Self> {
        let mut modifiers = Modifiers {
            ctrl: false,
            alt: false,
            shift: false,
            win: false,
        };
        let mut key = None;

        for raw in input.split('+') {
            let part = raw.trim().to_ascii_lowercase();
            match part.as_str() {
                "ctrl" | "control" => modifiers.ctrl = true,
                "alt" => modifiers.alt = true,
                "shift" => modifiers.shift = true,
                "win" | "windows" | "super" => modifiers.win = true,
                "" => {}
                value if value.len() == 1 => {
                    key = Some(KeyCode::Char(
                        value.chars().next().unwrap().to_ascii_uppercase(),
                    ));
                }
                value if value.starts_with('f') => {
                    let number = value[1..]
                        .parse::<u8>()
                        .map_err(|_| AppError::Hotkey(format!("不支持的按键: {value}")))?;
                    if !(1..=24).contains(&number) {
                        return Err(AppError::Hotkey(format!("不支持的功能键: F{number}")));
                    }
                    key = Some(KeyCode::Function(number));
                }
                value => return Err(AppError::Hotkey(format!("不支持的按键: {value}"))),
            }
        }

        let key = key.ok_or_else(|| AppError::Hotkey("快捷键必须包含一个普通按键".to_string()))?;
        if !modifiers.any() {
            return Err(AppError::Hotkey("快捷键必须至少包含一个修饰键".to_string()));
        }
        Ok(Self { modifiers, key })
    }
}

impl fmt::Display for Hotkey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut parts = Vec::new();
        if self.modifiers.ctrl {
            parts.push("Ctrl".to_string());
        }
        if self.modifiers.alt {
            parts.push("Alt".to_string());
        }
        if self.modifiers.shift {
            parts.push("Shift".to_string());
        }
        if self.modifiers.win {
            parts.push("Win".to_string());
        }
        parts.push(match self.key {
            KeyCode::Char(ch) => ch.to_string(),
            KeyCode::Function(n) => format!("F{n}"),
        });
        write!(f, "{}", parts.join("+"))
    }
}

#[cfg(windows)]
impl Hotkey {
    pub fn win32_modifiers(self) -> windows::Win32::UI::Input::KeyboardAndMouse::HOT_KEY_MODIFIERS {
        use windows::Win32::UI::Input::KeyboardAndMouse::{
            HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_SHIFT, MOD_WIN,
        };
        let mut bits = HOT_KEY_MODIFIERS(0);
        if self.modifiers.ctrl {
            bits |= MOD_CONTROL;
        }
        if self.modifiers.alt {
            bits |= MOD_ALT;
        }
        if self.modifiers.shift {
            bits |= MOD_SHIFT;
        }
        if self.modifiers.win {
            bits |= MOD_WIN;
        }
        bits
    }

    pub fn win32_vk(self) -> u32 {
        match self.key {
            KeyCode::Char(ch) => ch as u32,
            KeyCode::Function(n) => 0x70 + (n as u32) - 1,
        }
    }
}

#[cfg(windows)]
pub struct RegisteredHotkey {
    id: i32,
    key: Hotkey,
}

#[cfg(windows)]
impl RegisteredHotkey {
    pub fn register(id: i32, hotkey: Hotkey) -> Result<Self> {
        use windows::Win32::UI::Input::KeyboardAndMouse::RegisterHotKey;
        unsafe {
            RegisterHotKey(None, id, hotkey.win32_modifiers(), hotkey.win32_vk())
                .map_err(|err| AppError::Hotkey(format!("注册快捷键失败: {err}")))?;
        }
        Ok(Self { id, key: hotkey })
    }
}

/// IDs stay with the registered combinations, even if the user swaps the actions.
#[cfg(windows)]
#[derive(Default)]
pub struct GlobalHotkeys {
    selection: Option<RegisteredHotkey>,
    outbound: Option<RegisteredHotkey>,
}

#[cfg(windows)]
#[derive(Default, Clone, Copy)]
pub struct HotkeyIssues {
    pub selection: bool,
    pub outbound: bool,
}

#[cfg(windows)]
impl HotkeyIssues {
    fn selection_error(error: AppError) -> Self {
        tracing::warn!(%error, "selection hotkey unavailable");
        Self {
            selection: true,
            outbound: false,
        }
    }

    fn outbound_error(error: AppError) -> Self {
        tracing::warn!(%error, "outbound hotkey unavailable");
        Self {
            selection: false,
            outbound: true,
        }
    }
}

#[cfg(windows)]
impl GlobalHotkeys {
    // Register independently: a conflict must not take the other action offline.
    // Retry missing registrations on save even if the user kept the same keys.
    pub fn register_missing(&mut self, settings: &crate::config::AppSettings) -> HotkeyIssues {
        if self.selection.is_none() {
            let _ = self.replace(Some(&settings.hotkey), None);
        }
        if self.outbound.is_none() && !settings.outbound_hotkey.is_empty() {
            let _ = self.replace(None, Some(&settings.outbound_hotkey));
        }
        HotkeyIssues {
            selection: self.selection.is_none(),
            outbound: self.outbound.is_none() && !settings.outbound_hotkey.is_empty(),
        }
    }

    pub fn is_selection(&self, id: usize) -> bool {
        self.selection.as_ref().is_some_and(|h| h.id as usize == id)
    }

    pub fn is_outbound(&self, id: usize) -> bool {
        self.outbound.as_ref().is_some_and(|h| h.id as usize == id)
    }

    // Reserve new combinations before releasing either old registration. On a
    // conflict the temporary registrations drop and both old keys keep working.
    // None leaves an action alone, including when its startup registration failed.
    pub fn replace(
        &mut self,
        selection: Option<&str>,
        outbound: Option<&str>,
    ) -> std::result::Result<(), HotkeyIssues> {
        let selection = match selection {
            Some(text) => Some(
                text.parse::<Hotkey>()
                    .map_err(HotkeyIssues::selection_error)?,
            ),
            None => self.selection.as_ref().map(|h| h.key),
        };
        let outbound = match outbound {
            Some("") => None,
            Some(text) => Some(
                text.parse::<Hotkey>()
                    .map_err(HotkeyIssues::outbound_error)?,
            ),
            None => self.outbound.as_ref().map(|h| h.key),
        };
        if selection.is_some() && selection == outbound {
            return Err(HotkeyIssues::outbound_error(AppError::Hotkey(
                "外译与选区翻译快捷键重复".into(),
            )));
        }
        let mut free_ids = (1..=4).filter(|&id| !self.is_selection(id) && !self.is_outbound(id));
        let mut reserve = |key: Hotkey| -> Result<Option<RegisteredHotkey>> {
            if self
                .selection
                .iter()
                .chain(&self.outbound)
                .any(|h| h.key == key)
            {
                return Ok(None);
            }
            let id = free_ids.next().expect("two spare hotkey IDs");
            RegisteredHotkey::register(id as i32, key)
                .map(Some)
                .map_err(|e| AppError::Hotkey(format!("{key}: {e}")))
        };
        let new_selection = selection
            .map(&mut reserve)
            .transpose()
            .map_err(HotkeyIssues::selection_error)?
            .flatten();
        let new_outbound = outbound
            .map(reserve)
            .transpose()
            .map_err(HotkeyIssues::outbound_error)?
            .flatten();
        let mut old = [self.selection.take(), self.outbound.take()];
        let mut reuse = |key| {
            old.iter_mut()
                .find(|h| h.as_ref().is_some_and(|h| h.key == key))
                .and_then(Option::take)
        };
        self.selection = new_selection.or_else(|| selection.and_then(&mut reuse));
        self.outbound = new_outbound.or_else(|| outbound.and_then(reuse));
        Ok(())
    }
}

#[cfg(windows)]
impl Drop for RegisteredHotkey {
    fn drop(&mut self) {
        unsafe {
            let _ = windows::Win32::UI::Input::KeyboardAndMouse::UnregisterHotKey(None, self.id);
        }
    }
}
