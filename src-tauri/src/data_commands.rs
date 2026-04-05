use std::sync::Mutex;

use rusqlite::ErrorCode;
use tauri::State;

use crate::commands::UiError;
use crate::db::{Db, NewCheatsheet, NewDomainProfile, NewStoryCard};
use crate::retention_preset::RetentionPreset;
use crate::ipc_data::{
    cheatsheet_from_update_dto, new_session_draft, profile_from_update_dto,
    story_card_from_update_dto, CheatsheetDto, CreateSessionDraftDto, DomainProfileDto,
    NewCheatsheetDto, NewDomainProfileDto, NewProfileDto, NewStoryCardDto, ProfileDto, SessionDto,
    StoryCardDto, ValidationError,
};

fn map_validation(e: ValidationError) -> UiError {
    match e {
        ValidationError::InvalidLanguage => UiError {
            code: "INVALID_LANGUAGE".to_string(),
            message: "Язык профиля: укажите ru или en.".to_string(),
        },
        ValidationError::EmptyProfileName => UiError {
            code: "EMPTY_PROFILE_NAME".to_string(),
            message: "Имя профиля не может быть пустым.".to_string(),
        },
        ValidationError::InvalidRetentionMode => UiError {
            code: "INVALID_RETENTION_MODE".to_string(),
            message: "Неизвестный пресет хранения. Допустимы: default, keep_summary_drop_transcript, keep_transcript_local, minimal_session_record.".to_string(),
        },
    }
}

fn map_db_err(e: crate::db::DbError) -> UiError {
    match e {
        crate::db::DbError::SchemaAhead(v) => UiError {
            code: "DB_SCHEMA_AHEAD".to_string(),
            message: format!(
                "Файл базы данных новее, чем эта версия приложения (версия схемы {v}). Обновите приложение."
            ),
        },
        crate::db::DbError::InvalidSessionStatus(s) => UiError {
            code: "INVALID_SESSION_STATUS".to_string(),
            message: format!("Некорректный статус сессии в базе: {s}"),
        },
        crate::db::DbError::Io(_) => UiError {
            code: "DB_IO".to_string(),
            message: "Не удалось получить доступ к файлу базы данных.".to_string(),
        },
        crate::db::DbError::Sqlite(ref err) => {
            if err.sqlite_error_code() == Some(ErrorCode::ConstraintViolation) {
                UiError {
                    code: "DB_CONSTRAINT".to_string(),
                    message: "Операция нарушает целостность данных (например, ссылка на несуществующую запись)."
                        .to_string(),
                }
            } else {
                UiError {
                    code: "DB_SQLITE".to_string(),
                    message: "Ошибка SQLite при работе с базой.".to_string(),
                }
            }
        }
    }
}

// --- Profile ---

#[tauri::command(rename_all = "camelCase")]
pub fn list_profiles(state: State<'_, Mutex<Db>>) -> Result<Vec<ProfileDto>, UiError> {
    let db = state.lock().map_err(|_| UiError {
        code: "LOCK_POISONED".to_string(),
        message: "Внутренняя ошибка блокировки базы данных.".to_string(),
    })?;
    let rows = db.profile_list().map_err(map_db_err)?;
    Ok(rows.into_iter().map(Into::into).collect())
}

#[tauri::command(rename_all = "camelCase")]
pub fn get_profile(state: State<'_, Mutex<Db>>, id: String) -> Result<Option<ProfileDto>, UiError> {
    let db = state.lock().map_err(|_| UiError {
        code: "LOCK_POISONED".to_string(),
        message: "Внутренняя ошибка блокировки базы данных.".to_string(),
    })?;
    let row = db.profile_get(id.trim()).map_err(map_db_err)?;
    Ok(row.map(Into::into))
}

#[tauri::command(rename_all = "camelCase")]
pub fn create_profile(state: State<'_, Mutex<Db>>, dto: NewProfileDto) -> Result<String, UiError> {
    let new: crate::db::NewProfile = dto.try_into().map_err(map_validation)?;
    let db = state.lock().map_err(|_| UiError {
        code: "LOCK_POISONED".to_string(),
        message: "Внутренняя ошибка блокировки базы данных.".to_string(),
    })?;
    db.profile_insert(new).map_err(map_db_err)
}

#[tauri::command(rename_all = "camelCase")]
pub fn update_profile(state: State<'_, Mutex<Db>>, dto: ProfileDto) -> Result<(), UiError> {
    let db = state.lock().map_err(|_| UiError {
        code: "LOCK_POISONED".to_string(),
        message: "Внутренняя ошибка блокировки базы данных.".to_string(),
    })?;
    let existing = db
        .profile_get(dto.id.trim())
        .map_err(map_db_err)?
        .ok_or_else(|| UiError {
            code: "NOT_FOUND".to_string(),
            message: "Профиль не найден.".to_string(),
        })?;
    let merged = profile_from_update_dto(dto, existing).map_err(map_validation)?;
    let ok = db.profile_update(&merged).map_err(map_db_err)?;
    if !ok {
        return Err(UiError {
            code: "NOT_FOUND".to_string(),
            message: "Профиль не найден.".to_string(),
        });
    }
    Ok(())
}

#[tauri::command(rename_all = "camelCase")]
pub fn delete_profile(state: State<'_, Mutex<Db>>, id: String) -> Result<(), UiError> {
    let db = state.lock().map_err(|_| UiError {
        code: "LOCK_POISONED".to_string(),
        message: "Внутренняя ошибка блокировки базы данных.".to_string(),
    })?;
    let ok = db.profile_delete(id.trim()).map_err(map_db_err)?;
    if !ok {
        return Err(UiError {
            code: "NOT_FOUND".to_string(),
            message: "Профиль не найден.".to_string(),
        });
    }
    Ok(())
}

// --- Story card ---

#[tauri::command(rename_all = "camelCase")]
pub fn list_story_cards(
    state: State<'_, Mutex<Db>>,
    profile_id: String,
) -> Result<Vec<StoryCardDto>, UiError> {
    let db = state.lock().map_err(|_| UiError {
        code: "LOCK_POISONED".to_string(),
        message: "Внутренняя ошибка блокировки базы данных.".to_string(),
    })?;
    let rows = db
        .story_cards_list_for_profile(profile_id.trim())
        .map_err(map_db_err)?;
    Ok(rows.into_iter().map(Into::into).collect())
}

#[tauri::command(rename_all = "camelCase")]
pub fn get_story_card(
    state: State<'_, Mutex<Db>>,
    id: String,
) -> Result<Option<StoryCardDto>, UiError> {
    let db = state.lock().map_err(|_| UiError {
        code: "LOCK_POISONED".to_string(),
        message: "Внутренняя ошибка блокировки базы данных.".to_string(),
    })?;
    let row = db.story_card_get(id.trim()).map_err(map_db_err)?;
    Ok(row.map(Into::into))
}

#[tauri::command(rename_all = "camelCase")]
pub fn create_story_card(
    state: State<'_, Mutex<Db>>,
    dto: NewStoryCardDto,
) -> Result<String, UiError> {
    let new = NewStoryCard::from(dto);
    let db = state.lock().map_err(|_| UiError {
        code: "LOCK_POISONED".to_string(),
        message: "Внутренняя ошибка блокировки базы данных.".to_string(),
    })?;
    db.story_card_insert(new).map_err(map_db_err)
}

#[tauri::command(rename_all = "camelCase")]
pub fn update_story_card(state: State<'_, Mutex<Db>>, dto: StoryCardDto) -> Result<(), UiError> {
    let db = state.lock().map_err(|_| UiError {
        code: "LOCK_POISONED".to_string(),
        message: "Внутренняя ошибка блокировки базы данных.".to_string(),
    })?;
    let existing = db
        .story_card_get(dto.id.trim())
        .map_err(map_db_err)?
        .ok_or_else(|| UiError {
            code: "NOT_FOUND".to_string(),
            message: "Карточка не найдена.".to_string(),
        })?;
    let merged = story_card_from_update_dto(dto, existing);
    let ok = db.story_card_update(&merged).map_err(map_db_err)?;
    if !ok {
        return Err(UiError {
            code: "NOT_FOUND".to_string(),
            message: "Карточка не найдена.".to_string(),
        });
    }
    Ok(())
}

#[tauri::command(rename_all = "camelCase")]
pub fn delete_story_card(state: State<'_, Mutex<Db>>, id: String) -> Result<(), UiError> {
    let db = state.lock().map_err(|_| UiError {
        code: "LOCK_POISONED".to_string(),
        message: "Внутренняя ошибка блокировки базы данных.".to_string(),
    })?;
    let ok = db.story_card_delete(id.trim()).map_err(map_db_err)?;
    if !ok {
        return Err(UiError {
            code: "NOT_FOUND".to_string(),
            message: "Карточка не найдена.".to_string(),
        });
    }
    Ok(())
}

// --- Cheatsheet ---

#[tauri::command(rename_all = "camelCase")]
pub fn list_cheatsheets(
    state: State<'_, Mutex<Db>>,
    profile_id: String,
) -> Result<Vec<CheatsheetDto>, UiError> {
    let db = state.lock().map_err(|_| UiError {
        code: "LOCK_POISONED".to_string(),
        message: "Внутренняя ошибка блокировки базы данных.".to_string(),
    })?;
    let rows = db
        .cheatsheets_list_for_profile(profile_id.trim())
        .map_err(map_db_err)?;
    Ok(rows.into_iter().map(Into::into).collect())
}

#[tauri::command(rename_all = "camelCase")]
pub fn get_cheatsheet(
    state: State<'_, Mutex<Db>>,
    id: String,
) -> Result<Option<CheatsheetDto>, UiError> {
    let db = state.lock().map_err(|_| UiError {
        code: "LOCK_POISONED".to_string(),
        message: "Внутренняя ошибка блокировки базы данных.".to_string(),
    })?;
    let row = db.cheatsheet_get(id.trim()).map_err(map_db_err)?;
    Ok(row.map(Into::into))
}

#[tauri::command(rename_all = "camelCase")]
pub fn create_cheatsheet(
    state: State<'_, Mutex<Db>>,
    dto: NewCheatsheetDto,
) -> Result<String, UiError> {
    let new = NewCheatsheet::from(dto);
    let db = state.lock().map_err(|_| UiError {
        code: "LOCK_POISONED".to_string(),
        message: "Внутренняя ошибка блокировки базы данных.".to_string(),
    })?;
    db.cheatsheet_insert(new).map_err(map_db_err)
}

#[tauri::command(rename_all = "camelCase")]
pub fn update_cheatsheet(state: State<'_, Mutex<Db>>, dto: CheatsheetDto) -> Result<(), UiError> {
    let db = state.lock().map_err(|_| UiError {
        code: "LOCK_POISONED".to_string(),
        message: "Внутренняя ошибка блокировки базы данных.".to_string(),
    })?;
    let existing = db
        .cheatsheet_get(dto.id.trim())
        .map_err(map_db_err)?
        .ok_or_else(|| UiError {
            code: "NOT_FOUND".to_string(),
            message: "Шпаргалка не найдена.".to_string(),
        })?;
    let merged = cheatsheet_from_update_dto(dto, existing);
    let ok = db.cheatsheet_update(&merged).map_err(map_db_err)?;
    if !ok {
        return Err(UiError {
            code: "NOT_FOUND".to_string(),
            message: "Шпаргалка не найдена.".to_string(),
        });
    }
    Ok(())
}

#[tauri::command(rename_all = "camelCase")]
pub fn delete_cheatsheet(state: State<'_, Mutex<Db>>, id: String) -> Result<(), UiError> {
    let db = state.lock().map_err(|_| UiError {
        code: "LOCK_POISONED".to_string(),
        message: "Внутренняя ошибка блокировки базы данных.".to_string(),
    })?;
    let ok = db.cheatsheet_delete(id.trim()).map_err(map_db_err)?;
    if !ok {
        return Err(UiError {
            code: "NOT_FOUND".to_string(),
            message: "Шпаргалка не найдена.".to_string(),
        });
    }
    Ok(())
}

// --- Domain profile ---

#[tauri::command(rename_all = "camelCase")]
pub fn list_domain_profiles(state: State<'_, Mutex<Db>>) -> Result<Vec<DomainProfileDto>, UiError> {
    let db = state.lock().map_err(|_| UiError {
        code: "LOCK_POISONED".to_string(),
        message: "Внутренняя ошибка блокировки базы данных.".to_string(),
    })?;
    let rows = db.domain_profile_list().map_err(map_db_err)?;
    Ok(rows.into_iter().map(Into::into).collect())
}

#[tauri::command(rename_all = "camelCase")]
pub fn create_domain_profile_custom(
    state: State<'_, Mutex<Db>>,
    dto: NewDomainProfileDto,
) -> Result<String, UiError> {
    if dto.name.trim().is_empty() {
        return Err(UiError {
            code: "EMPTY_NAME".to_string(),
            message: "Имя домена не может быть пустым.".to_string(),
        });
    }
    if dto.prompt_path.trim().is_empty() {
        return Err(UiError {
            code: "EMPTY_PROMPT_PATH".to_string(),
            message: "Путь к промпту не может быть пустым.".to_string(),
        });
    }
    let new = NewDomainProfile::from(dto);
    let db = state.lock().map_err(|_| UiError {
        code: "LOCK_POISONED".to_string(),
        message: "Внутренняя ошибка блокировки базы данных.".to_string(),
    })?;
    db.domain_profile_insert_custom(new).map_err(map_db_err)
}

#[tauri::command(rename_all = "camelCase")]
pub fn delete_domain_profile_custom(
    state: State<'_, Mutex<Db>>,
    id: String,
) -> Result<bool, UiError> {
    let db = state.lock().map_err(|_| UiError {
        code: "LOCK_POISONED".to_string(),
        message: "Внутренняя ошибка блокировки базы данных.".to_string(),
    })?;
    db.domain_profile_delete_custom(id.trim())
        .map_err(map_db_err)
}

// --- Session (draft + list) ---

#[tauri::command(rename_all = "camelCase")]
pub fn create_session_draft(
    state: State<'_, Mutex<Db>>,
    dto: CreateSessionDraftDto,
) -> Result<String, UiError> {
    if dto.profile_id.trim().is_empty() || dto.domain_profile_id.trim().is_empty() {
        return Err(UiError {
            code: "INVALID_SESSION_DRAFT".to_string(),
            message: "Укажите профиль и домен для черновика сессии.".to_string(),
        });
    }
    let raw_retention = dto
        .retention_mode
        .as_deref()
        .unwrap_or(RetentionPreset::STORED_DEFAULT)
        .trim();
    if RetentionPreset::parse_strict(raw_retention).is_none() {
        return Err(map_validation(ValidationError::InvalidRetentionMode));
    }
    let new = new_session_draft(
        dto.profile_id,
        dto.domain_profile_id,
        raw_retention.to_string(),
    );
    let db = state.lock().map_err(|_| UiError {
        code: "LOCK_POISONED".to_string(),
        message: "Внутренняя ошибка блокировки базы данных.".to_string(),
    })?;
    db.session_insert(new).map_err(map_db_err)
}

#[tauri::command(rename_all = "camelCase")]
pub fn list_sessions_for_profile(
    state: State<'_, Mutex<Db>>,
    profile_id: String,
) -> Result<Vec<SessionDto>, UiError> {
    let db = state.lock().map_err(|_| UiError {
        code: "LOCK_POISONED".to_string(),
        message: "Внутренняя ошибка блокировки базы данных.".to_string(),
    })?;
    let rows = db
        .sessions_list_for_profile(profile_id.trim())
        .map_err(map_db_err)?;
    Ok(rows.into_iter().map(Into::into).collect())
}

/// Updates only `notes` and `tags` on a session row (review / post-session).
#[tauri::command(rename_all = "camelCase")]
pub fn update_session_notes(
    state: State<'_, Mutex<Db>>,
    session_id: String,
    notes: String,
    tags: String,
) -> Result<(), UiError> {
    let sid = session_id.trim();
    if sid.is_empty() {
        return Err(UiError {
            code: "INVALID_SESSION".to_string(),
            message: "Укажите идентификатор сессии.".to_string(),
        });
    }
    let db = state.lock().map_err(|_| UiError {
        code: "LOCK_POISONED".to_string(),
        message: "Внутренняя ошибка блокировки базы данных.".to_string(),
    })?;
    let Some(mut row) = db.session_get(sid).map_err(map_db_err)? else {
        return Err(UiError {
            code: "NOT_FOUND".to_string(),
            message: "Сессия не найдена.".to_string(),
        });
    };
    row.notes = notes;
    row.tags = tags;
    let ok = db.session_update(&row).map_err(map_db_err)?;
    if !ok {
        return Err(UiError {
            code: "NOT_FOUND".to_string(),
            message: "Сессия не найдена.".to_string(),
        });
    }
    Ok(())
}

/// Updates `session.retention_mode` (local preset id). Does not delete SQLite rows.
#[tauri::command(rename_all = "camelCase")]
pub fn update_session_retention(
    state: State<'_, Mutex<Db>>,
    session_id: String,
    retention_mode: String,
) -> Result<(), UiError> {
    let sid = session_id.trim();
    if sid.is_empty() {
        return Err(UiError {
            code: "INVALID_SESSION".to_string(),
            message: "Укажите идентификатор сессии.".to_string(),
        });
    }
    let raw = retention_mode.trim();
    if RetentionPreset::parse_strict(raw).is_none() {
        return Err(map_validation(ValidationError::InvalidRetentionMode));
    }
    let db = state.lock().map_err(|_| UiError {
        code: "LOCK_POISONED".to_string(),
        message: "Внутренняя ошибка блокировки базы данных.".to_string(),
    })?;
    let Some(mut row) = db.session_get(sid).map_err(map_db_err)? else {
        return Err(UiError {
            code: "NOT_FOUND".to_string(),
            message: "Сессия не найдена.".to_string(),
        });
    };
    row.retention_mode = raw.to_string();
    let ok = db.session_update(&row).map_err(map_db_err)?;
    if !ok {
        return Err(UiError {
            code: "NOT_FOUND".to_string(),
            message: "Сессия не найдена.".to_string(),
        });
    }
    Ok(())
}
