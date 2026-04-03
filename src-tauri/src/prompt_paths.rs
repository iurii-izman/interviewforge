//! Resolve bundled / dev `prompts/` directory (shared by IPC and LLM paths).

use std::fs;
use std::path::PathBuf;

use tauri::Manager;

/// Resolved prompts root from app setup (dev or bundled resources).
#[derive(Debug, Clone)]
pub struct PromptsRoot(pub PathBuf);

/// Resolves the prompts root: dev `src-tauri/../prompts`, else bundled `resource_dir/prompts`.
pub fn resolve_prompts_dir(app: &tauri::AppHandle) -> Result<PathBuf, String> {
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
