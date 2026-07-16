use crate::{OcrLanguage, OcrMode};
use directories::BaseDirs;
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

const IDENTIFIER: &str = "com.toolbox.desktop";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    #[default]
    Light,
    Dark,
    System,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AppSettings {
    pub output_directory: String,
    pub ocr_mode: OcrMode,
    pub ocr_languages: Vec<OcrLanguage>,
    pub open_after_complete: bool,
    pub theme: ThemeMode,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            output_directory: String::new(),
            ocr_mode: OcrMode::Auto,
            ocr_languages: vec![OcrLanguage::SimplifiedChinese, OcrLanguage::English],
            open_after_complete: false,
            theme: ThemeMode::Light,
        }
    }
}

#[derive(Serialize, Deserialize)]
struct SettingsEnvelope {
    settings: AppSettings,
}

pub fn app_data_dir() -> Result<PathBuf, String> {
    let base = BaseDirs::new().ok_or_else(|| "无法确定应用数据目录".to_string())?;
    Ok(base.data_dir().join(IDENTIFIER))
}

pub fn load_settings() -> AppSettings {
    let Ok(path) = app_data_dir().map(|path| path.join("settings.json")) else {
        return AppSettings::default();
    };
    let Ok(contents) = fs::read_to_string(path) else {
        return AppSettings::default();
    };
    serde_json::from_str::<SettingsEnvelope>(&contents)
        .map(|value| value.settings)
        .or_else(|_| serde_json::from_str::<AppSettings>(&contents))
        .unwrap_or_default()
}

pub fn save_settings(settings: &AppSettings) -> Result<(), String> {
    let root = app_data_dir()?;
    fs::create_dir_all(&root).map_err(|error| error.to_string())?;
    let path = root.join("settings.json");
    let temporary = root.join("settings.json.tmp");
    let bytes = serde_json::to_vec_pretty(&SettingsEnvelope {
        settings: settings.clone(),
    })
    .map_err(|error| error.to_string())?;
    fs::write(&temporary, bytes).map_err(|error| error.to_string())?;
    replace_file(&temporary, &path)
}

fn replace_file(source: &std::path::Path, destination: &std::path::Path) -> Result<(), String> {
    if destination.exists() {
        fs::remove_file(destination).map_err(|error| error.to_string())?;
    }
    fs::rename(source, destination).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_tauri_store_envelope() {
        let value: SettingsEnvelope = serde_json::from_str(
            r#"{"settings":{"outputDirectory":"C:\\out","ocrMode":"auto","ocrLanguages":["chi_sim","eng"],"openAfterComplete":false,"theme":"dark"}}"#,
        )
        .unwrap();
        assert_eq!(value.settings.output_directory, "C:\\out");
        assert_eq!(value.settings.theme, ThemeMode::Dark);
    }
}
