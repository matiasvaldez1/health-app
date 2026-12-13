use crate::db::DbPool;
use crate::models::*;
use crate::services;
use crate::settings;

#[tauri::command]
pub fn cmd_create_weight(pool: tauri::State<'_, DbPool>, req: CreateWeightRequest) -> Result<WeightEntry, String> {
    services::create_weight(&pool, req)
}

#[tauri::command]
pub fn cmd_list_weights(pool: tauri::State<'_, DbPool>, from: Option<String>, to: Option<String>) -> Result<Vec<WeightEntry>, String> {
    services::list_weights(&pool, from, to)
}

#[tauri::command]
pub fn cmd_delete_weight(pool: tauri::State<'_, DbPool>, id: i64) -> Result<(), String> {
    services::delete_weight(&pool, id)
}

#[tauri::command]
pub fn cmd_get_settings() -> Result<AppSettings, String> {
    Ok(settings::load_settings())
}

#[tauri::command]
pub fn cmd_save_settings(settings: AppSettings) -> Result<(), String> {
    crate::settings::save_settings(settings)
}

#[tauri::command]
pub fn cmd_update_weight(pool: tauri::State<'_, DbPool>, id: i64, req: UpdateWeightRequest) -> Result<WeightEntry, String> {
    services::update_weight(&pool, id, req)
}

#[tauri::command]
pub fn cmd_export_data(pool: tauri::State<'_, DbPool>) -> Result<ExportData, String> {
    services::export_all_data(&pool)
}

#[tauri::command]
pub fn cmd_list_plan(pool: tauri::State<'_, DbPool>) -> Result<Vec<crate::plan::Record>, String> {
    crate::plan::list(&pool)
}

#[tauri::command]
pub fn cmd_save_plan(pool: tauri::State<'_, DbPool>, record: crate::plan::Record) -> Result<crate::plan::Record, String> {
    crate::plan::save(&pool, record)
}

#[tauri::command]
pub fn cmd_delete_plan(pool: tauri::State<'_, DbPool>, kind: String, date: chrono::NaiveDate) -> Result<(), String> {
    crate::plan::delete(&pool, &kind, date)
}

// A private draft can be staged on this Mac without embedding it in the
// distributed app, exporting it, or exposing it through the HTTP server.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct CheckupDraft {
    control: crate::plan::Record,
    personal_goal: Option<f64>,
}

#[tauri::command]
pub fn cmd_checkup_draft() -> Result<Option<CheckupDraft>, String> {
    let path = crate::db::get_db_path().with_file_name("checkup-draft.json");
    let bytes = match std::fs::read(path) {
        Ok(data) => data,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.to_string()),
    };
    let draft: CheckupDraft = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    if !matches!(draft.control, crate::plan::Record::Checkup { .. })
        || draft.personal_goal.is_some_and(|g| g <= 0.0)
    {
        return Err("Revisá el borrador del control.".into());
    }
    Ok(Some(draft))
}

#[tauri::command]
pub fn cmd_get_menu(pool: tauri::State<'_, DbPool>, monday: chrono::NaiveDate) -> Result<Option<crate::menu::Menu>, String> {
    Ok(crate::menu::list(&pool, Some(monday))?.pop())
}

#[tauri::command]
pub fn cmd_save_menu(pool: tauri::State<'_, DbPool>, menu: crate::menu::Menu) -> Result<crate::menu::Menu, String> {
    crate::menu::save(&pool, menu)
}

/// Writes the generated PDF to Downloads and opens it, since the webview cannot save blobs.
#[tauri::command]
pub fn cmd_save_report(name: String, bytes: Vec<u8>) -> Result<String, String> {
    if !bytes.starts_with(b"%PDF") || name.contains(['/', '\\']) || !name.ends_with(".pdf") {
        return Err("No se pudo generar el informe.".into());
    }
    let dir = dirs::download_dir().ok_or("No encontré la carpeta Descargas.")?;
    let path = dir.join(name);
    std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
    let _ = std::process::Command::new("open").arg(&path).spawn();
    Ok(path.display().to_string())
}
