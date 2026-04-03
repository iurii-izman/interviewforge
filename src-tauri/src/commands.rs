use serde::{Deserialize, Serialize};

use crate::credentials::{self, CredentialSlot};
use crate::settings::{self, AppSettings};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UiError {
    pub code: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettingsDto {
    pub schema_version: u32,
    pub litellm_base_url: String,
    pub default_hint_model: String,
    pub default_classifier_model: String,
    pub default_deep_think_model: String,
    pub primary_language: String,
}

impl From<AppSettings> for AppSettingsDto {
    fn from(value: AppSettings) -> Self {
        Self {
            schema_version: value.schema_version,
            litellm_base_url: value.litellm_base_url,
            default_hint_model: value.default_hint_model,
            default_classifier_model: value.default_classifier_model,
            default_deep_think_model: value.default_deep_think_model,
            primary_language: value.primary_language,
        }
    }
}

impl TryFrom<AppSettingsDto> for AppSettings {
    type Error = settings::SettingsError;

    fn try_from(dto: AppSettingsDto) -> Result<Self, Self::Error> {
        if dto.schema_version != settings::SETTINGS_SCHEMA_VERSION {
            return Err(settings::SettingsError::UnsupportedSchemaVersion {
                found: dto.schema_version,
            });
        }
        let s = AppSettings {
            schema_version: dto.schema_version,
            litellm_base_url: dto.litellm_base_url.trim().to_string(),
            default_hint_model: dto.default_hint_model.trim().to_string(),
            default_classifier_model: dto.default_classifier_model.trim().to_string(),
            default_deep_think_model: dto.default_deep_think_model.trim().to_string(),
            primary_language: dto.primary_language.trim().to_string(),
        };
        settings::validate(&s)?;
        Ok(s)
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CredentialSlotDto {
    DeepgramApiKey,
    LitellmApiKey,
}

impl From<CredentialSlotDto> for CredentialSlot {
    fn from(value: CredentialSlotDto) -> Self {
        match value {
            CredentialSlotDto::DeepgramApiKey => CredentialSlot::DeepgramApiKey,
            CredentialSlotDto::LitellmApiKey => CredentialSlot::LitellmApiKey,
        }
    }
}

fn map_settings_err(e: settings::SettingsError) -> UiError {
    match e {
        settings::SettingsError::UnsupportedSchemaVersion { found } => UiError {
            code: "UNSUPPORTED_SCHEMA".to_string(),
            message: format!(
                "Файл настроек имеет неподдерживаемую версию ({found}). Удалите или переименуйте файл настроек."
            ),
        },
        settings::SettingsError::InvalidLanguage => UiError {
            code: "INVALID_LANGUAGE".to_string(),
            message: "Язык интерфейса: выберите ru или en.".to_string(),
        },
        settings::SettingsError::InvalidBaseUrl => UiError {
            code: "INVALID_URL".to_string(),
            message: "Укажите корректный URL LiteLLM (http или https).".to_string(),
        },
        settings::SettingsError::UrlMustNotContainCredentials => UiError {
            code: "URL_CREDENTIALS_FORBIDDEN".to_string(),
            message: "URL не должен содержать логин и пароль — используйте отдельное поле ключа.".to_string(),
        },
        settings::SettingsError::ModelTooLong => UiError {
            code: "MODEL_TOO_LONG".to_string(),
            message: "Имя модели слишком длинное (максимум 256 символов).".to_string(),
        },
        settings::SettingsError::Io(_) => UiError {
            code: "IO".to_string(),
            message: "Не удалось прочитать или записать файл настроек.".to_string(),
        },
        settings::SettingsError::Json(_) => UiError {
            code: "JSON".to_string(),
            message: "Файл настроек повреждён или имеет неверный формат.".to_string(),
        },
        settings::SettingsError::UrlParse(_) => UiError {
            code: "URL_PARSE".to_string(),
            message: "URL LiteLLM не удалось разобрать.".to_string(),
        },
    }
}

fn map_cred_err(_e: credentials::CredentialError) -> UiError {
    UiError {
        code: "KEYRING".to_string(),
        message: "Не удалось обратиться к хранилищу учётных данных Windows. Проверьте политики организации и права пользователя.".to_string(),
    }
}

#[tauri::command(rename_all = "camelCase")]
pub fn load_app_settings() -> Result<AppSettingsDto, UiError> {
    settings::load()
        .map(Into::into)
        .map_err(map_settings_err)
}

#[tauri::command(rename_all = "camelCase")]
pub fn save_app_settings(dto: AppSettingsDto) -> Result<(), UiError> {
    let s: AppSettings = dto.try_into().map_err(map_settings_err)?;
    settings::save(&s).map_err(map_settings_err)
}

#[tauri::command(rename_all = "camelCase")]
pub fn credential_present(slot: CredentialSlotDto) -> Result<bool, UiError> {
    let slot: CredentialSlot = slot.into();
    credentials::present(slot).map_err(map_cred_err)
}

#[tauri::command(rename_all = "camelCase")]
pub fn save_credential(slot: CredentialSlotDto, value: String) -> Result<(), UiError> {
    let slot: CredentialSlot = slot.into();
    credentials::save(slot, value.trim()).map_err(map_cred_err)
}

#[tauri::command(rename_all = "camelCase")]
pub fn delete_credential(slot: CredentialSlotDto) -> Result<(), UiError> {
    let slot: CredentialSlot = slot.into();
    credentials::delete(slot).map_err(map_cred_err)
}
