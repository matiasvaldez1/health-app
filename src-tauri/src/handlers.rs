use axum::{
    extract::{Extension, Path, Query},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::Deserialize;

use crate::db::DbPool;
use crate::models::*;
use crate::services;
use crate::settings;

#[derive(Deserialize)]
pub struct DateRange {
    pub from: Option<String>,
    pub to: Option<String>,
}

type ApiResult<T> = Result<Json<T>, (StatusCode, String)>;

fn err(e: String) -> (StatusCode, String) {
    (StatusCode::INTERNAL_SERVER_ERROR, e)
}

pub async fn list_weights(
    Extension(pool): Extension<DbPool>,
    Query(range): Query<DateRange>,
) -> ApiResult<Vec<WeightEntry>> {
    services::list_weights(&pool, range.from, range.to)
        .map(Json)
        .map_err(err)
}

pub async fn create_weight(
    Extension(pool): Extension<DbPool>,
    Json(req): Json<CreateWeightRequest>,
) -> ApiResult<WeightEntry> {
    services::create_weight(&pool, req).map(Json).map_err(err)
}

pub async fn delete_weight(
    Extension(pool): Extension<DbPool>,
    Path(id): Path<i64>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    services::delete_weight(&pool, id).map(|_| StatusCode::NO_CONTENT).map_err(err)
}

pub async fn get_settings() -> ApiResult<AppSettings> {
    Ok(Json(settings::load_settings()))
}

pub async fn save_settings(
    Json(incoming): Json<AppSettings>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    settings::save_settings(incoming).map_err(err)?;
    Ok(StatusCode::OK)
}

pub async fn update_weight(
    Extension(pool): Extension<DbPool>,
    Path(id): Path<i64>,
    Json(req): Json<UpdateWeightRequest>,
) -> ApiResult<WeightEntry> {
    services::update_weight(&pool, id, req).map(Json).map_err(err)
}

pub async fn export_data(
    Extension(pool): Extension<DbPool>,
) -> ApiResult<ExportData> {
    services::export_all_data(&pool).map(Json).map_err(err)
}

pub async fn list_plan(Extension(pool): Extension<DbPool>) -> ApiResult<Vec<crate::plan::Record>> {
    crate::plan::list(&pool).map(Json).map_err(err)
}

pub async fn save_plan(
    Extension(pool): Extension<DbPool>,
    Json(record): Json<crate::plan::Record>,
) -> ApiResult<crate::plan::Record> {
    crate::plan::save(&pool, record).map(Json).map_err(|e| (StatusCode::BAD_REQUEST, e))
}

pub async fn delete_plan(
    Extension(pool): Extension<DbPool>,
    Path((kind, date)): Path<(String, chrono::NaiveDate)>,
) -> Result<StatusCode, (StatusCode, String)> {
    crate::plan::delete(&pool, &kind, date).map(|_| StatusCode::NO_CONTENT).map_err(err)
}

pub async fn get_menu(
    Extension(pool): Extension<DbPool>,
    Path(monday): Path<chrono::NaiveDate>,
) -> ApiResult<Option<crate::menu::Menu>> {
    Ok(Json(crate::menu::list(&pool, Some(monday)).map_err(err)?.pop()))
}

pub async fn save_menu(
    Extension(pool): Extension<DbPool>,
    Json(menu): Json<crate::menu::Menu>,
) -> ApiResult<crate::menu::Menu> {
    crate::menu::save(&pool, menu).map(Json).map_err(|e| (StatusCode::BAD_REQUEST, e))
}
