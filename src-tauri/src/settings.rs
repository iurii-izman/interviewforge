use std::fs;
use std::io::{ErrorKind, Write};
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use url::Url;

pub const SETTINGS_SCHEMA_VERSION: u32 = 1;

const SERVICE_DIR: &str = "com.interviewforge.app";
const SETTINGS_FILE: &str = "settings.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub schema_version: u32,
    pub litellm_base_url: String,
    pub default_hint_model: String,
    pub default_classifier_model: String,
    /// LiteLLM model id for Deep Think (Sonnet-class by default when empty).
    #[serde(default)]
    pub default_deep_think_model: String,
    pub primary_language: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            schema_version: SETTINGS_SCHEMA_VERSION,
            litellm_base_url: "http://127.0.0.1:4000".to_string(),
            default_hint_model: String::new(),
            default_classifier_model: String::new(),
            default_deep_think_model: String::new(),
            primary_language: "ru".to_string(),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SettingsError {
    #[error("UNSUPPORTED_SCHEMA")]
    UnsupportedSchemaVersion { found: u32 },
    #[error("INVALID_LANGUAGE")]
    InvalidLanguage,
    #[error("INVALID_URL")]
    InvalidBaseUrl,
    #[error("URL_CREDENTIALS_FORBIDDEN")]
    UrlMustNotContainCredentials,
    #[error("MODEL_TOO_LONG")]
    ModelTooLong,
    #[error("IO: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("URL_PARSE: {0}")]
    UrlParse(#[from] url::ParseError),
}

pub fn settings_path() -> Result<PathBuf, SettingsError> {
    let base = dirs::config_dir().ok_or_else(|| {
        std::io::Error::new(ErrorKind::NotFound, "config_dir_unavailable")
    })?;
    Ok(base.join(SERVICE_DIR).join(SETTINGS_FILE))
}

pub fn load() -> Result<AppSettings, SettingsError> {
    let path = settings_path()?;
    if !path.exists() {
        return Ok(AppSettings::default());
    }
    let bytes = fs::read(&path)?;
    let settings: AppSettings = serde_json::from_slice(&bytes)?;
    if settings.schema_version != SETTINGS_SCHEMA_VERSION {
        return Err(SettingsError::UnsupportedSchemaVersion {
            found: settings.schema_version,
        });
    }
    validate(&settings)?;
    Ok(settings)
}

pub fn save(settings: &AppSettings) -> Result<(), SettingsError> {
    if settings.schema_version != SETTINGS_SCHEMA_VERSION {
        return Err(SettingsError::UnsupportedSchemaVersion {
            found: settings.schema_version,
        });
    }
    validate(settings)?;
    let path = settings_path()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("json.tmp");
    let payload = serde_json::to_vec_pretty(settings)?;
    {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(&payload)?;
        f.sync_all()?;
    }
    if path.exists() {
        fs::remove_file(&path)?;
    }
    fs::rename(&tmp, &path)?;
    Ok(())
}

pub fn validate(settings: &AppSettings) -> Result<(), SettingsError> {
    validate_base_url(settings.litellm_base_url.trim())?;
    validate_model_field(&settings.default_hint_model)?;
    validate_model_field(&settings.default_classifier_model)?;
    validate_model_field(&settings.default_deep_think_model)?;
    validate_language(settings.primary_language.trim())?;
    Ok(())
}

fn validate_language(s: &str) -> Result<(), SettingsError> {
    match s {
        "ru" | "en" => Ok(()),
        _ => Err(SettingsError::InvalidLanguage),
    }
}

fn validate_model_field(s: &str) -> Result<(), SettingsError> {
    if s.chars().count() > 256 {
        return Err(SettingsError::ModelTooLong);
    }
    Ok(())
}

fn validate_base_url(s: &str) -> Result<(), SettingsError> {
    if s.is_empty() {
        return Err(SettingsError::InvalidBaseUrl);
    }
    let u = Url::parse(s)?;
    match u.scheme() {
        "http" | "https" => {}
        _ => return Err(SettingsError::InvalidBaseUrl),
    }
    if !u.username().is_empty() || u.password().is_some() {
        return Err(SettingsError::UrlMustNotContainCredentials);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_credentials_in_url() {
        let s = AppSettings {
            schema_version: SETTINGS_SCHEMA_VERSION,
            litellm_base_url: "https://user:pass@example.com".to_string(),
            default_hint_model: String::new(),
            default_classifier_model: String::new(),
            default_deep_think_model: String::new(),
            primary_language: "ru".to_string(),
        };
        assert!(validate(&s).is_err());
    }
}
