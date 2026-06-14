use crate::claude;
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
pub fn cmd_create_meditation(pool: tauri::State<'_, DbPool>, req: CreateMeditationRequest) -> Result<MeditationSession, String> {
    services::create_meditation(&pool, req)
}

#[tauri::command]
pub fn cmd_list_meditations(pool: tauri::State<'_, DbPool>, from: Option<String>, to: Option<String>) -> Result<Vec<MeditationSession>, String> {
    services::list_meditations(&pool, from, to)
}

#[tauri::command]
pub fn cmd_delete_meditation(pool: tauri::State<'_, DbPool>, id: i64) -> Result<(), String> {
    services::delete_meditation(&pool, id)
}

#[tauri::command]
pub fn cmd_create_feeling(pool: tauri::State<'_, DbPool>, req: CreateFeelingRequest) -> Result<FeelingEntry, String> {
    services::create_feeling(&pool, req)
}

#[tauri::command]
pub fn cmd_list_feelings(pool: tauri::State<'_, DbPool>, from: Option<String>, to: Option<String>) -> Result<Vec<FeelingEntry>, String> {
    services::list_feelings(&pool, from, to)
}

#[tauri::command]
pub fn cmd_delete_feeling(pool: tauri::State<'_, DbPool>, id: i64) -> Result<(), String> {
    services::delete_feeling(&pool, id)
}

#[tauri::command]
pub fn cmd_get_latest_tip(pool: tauri::State<'_, DbPool>) -> Result<Option<AiTip>, String> {
    services::get_latest_tip(&pool)
}

#[tauri::command]
pub async fn cmd_generate_tips(pool: tauri::State<'_, DbPool>) -> Result<AiTip, String> {
    let api_key = settings::get_api_key()
        .ok_or("No API key configured. Go to Settings to add your Claude API key.")?;

    let total = services::get_total_entries_count(&pool)?;
    if total == 0 {
        return Err("No health data tracked yet. Start logging your weight, meditation, or feelings first!".to_string());
    }

    let response = claude::generate_tips(&api_key, &pool).await?;
    let data_hash = services::compute_data_hash(&pool)?;
    services::save_tip(&pool, &data_hash, &response, total)
}

#[tauri::command]
pub fn cmd_check_tips_stale(pool: tauri::State<'_, DbPool>) -> Result<bool, String> {
    let latest = services::get_latest_tip(&pool)?;
    match latest {
        None => Ok(true),
        Some(tip) => {
            if let Some(ref created) = tip.created_at {
                let created_dt = chrono::NaiveDateTime::parse_from_str(created, "%Y-%m-%d %H:%M:%S")
                    .map_err(|e| e.to_string())?;
                let now = chrono::Local::now().naive_local();
                let days_old = (now - created_dt).num_days();
                if days_old >= 3 {
                    return Ok(true);
                }
            }

            let current_count = services::get_total_entries_count(&pool)?;
            let diff = current_count - tip.entries_count;
            Ok(diff >= 3)
        }
    }
}

#[tauri::command]
pub fn cmd_get_settings() -> Result<AppSettings, String> {
    Ok(settings::load_masked_settings())
}

#[tauri::command]
pub fn cmd_save_settings(settings: AppSettings) -> Result<(), String> {
    crate::settings::save_settings(settings)
}

#[tauri::command]
pub fn cmd_has_api_key() -> Result<bool, String> {
    Ok(settings::has_api_key())
}

#[tauri::command]
pub fn cmd_update_weight(pool: tauri::State<'_, DbPool>, id: i64, req: UpdateWeightRequest) -> Result<WeightEntry, String> {
    services::update_weight(&pool, id, req)
}

#[tauri::command]
pub fn cmd_update_meditation(pool: tauri::State<'_, DbPool>, id: i64, req: UpdateMeditationRequest) -> Result<MeditationSession, String> {
    services::update_meditation(&pool, id, req)
}

#[tauri::command]
pub fn cmd_update_feeling(pool: tauri::State<'_, DbPool>, id: i64, req: UpdateFeelingRequest) -> Result<FeelingEntry, String> {
    services::update_feeling(&pool, id, req)
}

#[tauri::command]
pub fn cmd_export_data(pool: tauri::State<'_, DbPool>) -> Result<ExportData, String> {
    services::export_all_data(&pool)
}
