//! Read-only access to markdown prompts under `prompts/` (dev: repo root; release: bundled resources).

use std::fs;
use std::path::PathBuf;

use tauri::Manager;

fn is_safe_prompt_basename(name: &str) -> bool {
    if name.is_empty() || name.len() > 160 {
        return false;
    }
    if name.contains("..") || name.contains('/') || name.contains('\\') {
        return false;
    }
    if !name.ends_with(".md") {
        return false;
    }
    name.chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
}

fn resolve_prompts_dir(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let dev = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../prompts");
    if dev.is_dir() {
        return fs::canonicalize(dev).map_err(|e| e.to_string());
    }

    let res_dir = app
        .path()
        .resource_dir()
        .map_err(|e| format!("resource_dir: {e}"))?;
    let bundled = res_dir.join("prompts");
    if bundled.is_dir() {
        return fs::canonicalize(bundled).map_err(|e| e.to_string());
    }

    Err(format!(
        "Каталог промптов не найден. Ожидался dev {:?} или {:?}.",
        dev, bundled
    ))
}

/// Lists `*.md` basenames in the prompts directory (sorted).
#[tauri::command(rename_all = "camelCase")]
pub fn list_prompt_files(app: tauri::AppHandle) -> Result<Vec<String>, String> {
    let dir = resolve_prompts_dir(&app)?;
    let mut names: Vec<String> = fs::read_dir(&dir)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| is_safe_prompt_basename(n))
        .collect();
    names.sort();
    Ok(names)
}

/// Reads a single prompt file by basename (e.g. `hint.md`).
#[tauri::command(rename_all = "camelCase")]
pub fn read_prompt_file(app: tauri::AppHandle, name: String) -> Result<String, String> {
    if !is_safe_prompt_basename(&name) {
        return Err("Недопустимое имя файла промпта.".into());
    }

    let dir = resolve_prompts_dir(&app)?;
    let dir = fs::canonicalize(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(&name);
    let path = fs::canonicalize(&path).map_err(|e| e.to_string())?;

    if !path.starts_with(&dir) {
        return Err("Некорректный путь к файлу.".into());
    }

    fs::read_to_string(&path).map_err(|e| e.to_string())
}
