use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct WeightEntry {
    pub id: Option<i64>,
    pub weight_kg: f64,
    pub date: String,
    pub notes: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateWeightRequest {
    pub weight_kg: f64,
    pub date: String,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateWeightRequest {
    pub weight_kg: Option<f64>,
    pub date: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ExportData {
    pub menus: Vec<crate::menu::Menu>,
    pub plan: Vec<crate::plan::Record>,
    pub weights: Vec<WeightEntry>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AppSettings {
    pub weight_goal: Option<f64>,
    #[serde(default)]
    pub reminders: Option<bool>,
}
