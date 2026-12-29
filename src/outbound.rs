use crate::config::{AppSettings, TranslatorProfile};
use crate::error::Result;
use crate::translator::{TranslationRequest, translate_blocking};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{ErrorKind, Write};

// Deliberately separate from settings: a settings save must never replace live text.
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Draft {
    pub input: String,
    pub result: String,
    pub language: String,
    pub profile: String,
    pub position: Option<(i32, i32)>,
    pub width: i32,
    pub height: i32,
    pub ratio: f32,
}

impl Default for Draft {
    fn default() -> Self {
        Self {
            input: String::new(),
            result: String::new(),
            language: "en".into(),
            profile: String::new(),
            position: None,
            width: 420,
            height: 300,
            ratio: 0.5,
        }
    }
}

impl Draft {
    pub fn load() -> Result<Self> {
        let path = crate::paths::config_dir()?.join("outbound.json");
        let bytes = match fs::read(path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(e.into()),
        };
        // Don't replace an unreadable draft with an empty one on exit.
        let mut draft: Self = serde_json::from_slice(&bytes)?;
        draft.width = draft.width.clamp(1, 32767);
        draft.height = draft.height.clamp(1, 32767);
        draft.ratio = draft.ratio.clamp(0.1, 0.9);
        Ok(draft)
    }

    // Even before the window is opened, a deleted target or service must not
    // become selected again if it is later added back under the same ID.
    pub fn refresh_saved(settings: &AppSettings) -> Result<()> {
        let mut draft = Self::load()?;
        if !draft.profile.is_empty() && draft.reconcile(settings) {
            draft.save()?;
        }
        Ok(())
    }

    pub fn reconcile(&mut self, settings: &AppSettings) -> bool {
        let missing_language = !settings.outbound_languages.contains(&self.language);
        let missing_profile = settings.profile_by_id(&self.profile).is_none();
        if missing_language {
            self.language = settings
                .outbound_languages
                .first()
                .cloned()
                .unwrap_or_else(|| "en".into());
        }
        if missing_profile {
            self.profile.clone_from(&settings.default_profile_id);
        }
        missing_language || missing_profile
    }

    pub fn save(&self) -> Result<()> {
        let dir = crate::paths::config_dir()?;
        fs::create_dir_all(&dir)?;
        let tmp = dir.join("outbound.json.tmp");
        let path = dir.join("outbound.json");
        let bytes = serde_json::to_vec_pretty(self)?;
        let write = || -> std::io::Result<()> {
            let mut file = fs::File::create(&tmp)?;
            file.write_all(&bytes)?;
            file.sync_all()?;
            drop(file);
            fs::rename(&tmp, path)
        };
        if let Err(err) = write() {
            let _ = fs::remove_file(tmp);
            return Err(err.into());
        }
        Ok(())
    }
}

pub fn translate(profile: &TranslatorProfile, text: String, language: String) -> Result<String> {
    let translator = crate::app::build_translator_for_profile(profile)?;
    let request = TranslationRequest {
        text,
        source_lang: "zh-CN".into(),
        target_lang: language,
    };
    Ok(translate_blocking(translator.as_ref(), request)?.translated_text)
}
