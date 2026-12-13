use crate::db::DbPool;
use crate::models::*;
use rusqlite::params;

pub fn create_weight(pool: &DbPool, req: CreateWeightRequest) -> Result<WeightEntry, String> {
    let conn = pool.get().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO weight_entries (weight_kg, date, notes) VALUES (?1, ?2, ?3)",
        params![req.weight_kg, req.date, req.notes],
    )
    .map_err(|e| e.to_string())?;

    let id = conn.last_insert_rowid();
    get_weight_by_id(pool, id)
}

fn get_weight_by_id(pool: &DbPool, id: i64) -> Result<WeightEntry, String> {
    let conn = pool.get().map_err(|e| e.to_string())?;
    conn.query_row(
        "SELECT id, weight_kg, date, notes, created_at, updated_at FROM weight_entries WHERE id = ?1",
        params![id],
        |row| {
            Ok(WeightEntry {
                id: Some(row.get(0)?),
                weight_kg: row.get(1)?,
                date: row.get(2)?,
                notes: row.get(3)?,
                created_at: row.get(4)?,
                updated_at: row.get(5)?,
            })
        },
    )
    .map_err(|e| e.to_string())
}

pub fn list_weights(pool: &DbPool, from: Option<String>, to: Option<String>) -> Result<Vec<WeightEntry>, String> {
    let conn = pool.get().map_err(|e| e.to_string())?;
    let mut sql = "SELECT id, weight_kg, date, notes, created_at, updated_at FROM weight_entries".to_string();
    let mut conditions = Vec::new();

    if from.is_some() {
        conditions.push("date >= ?1");
    }
    if to.is_some() {
        conditions.push(if from.is_some() { "date <= ?2" } else { "date <= ?1" });
    }

    if !conditions.is_empty() {
        sql.push_str(" WHERE ");
        sql.push_str(&conditions.join(" AND "));
    }
    sql.push_str(" ORDER BY date DESC");

    let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
    let mut param_values: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();
    if let Some(ref f) = from {
        param_values.push(Box::new(f.clone()));
    }
    if let Some(ref t) = to {
        param_values.push(Box::new(t.clone()));
    }

    let params_refs: Vec<&dyn rusqlite::types::ToSql> = param_values.iter().map(|p| p.as_ref()).collect();

    let rows = stmt
        .query_map(params_refs.as_slice(), |row| {
            Ok(WeightEntry {
                id: Some(row.get(0)?),
                weight_kg: row.get(1)?,
                date: row.get(2)?,
                notes: row.get(3)?,
                created_at: row.get(4)?,
                updated_at: row.get(5)?,
            })
        })
        .map_err(|e| e.to_string())?;

    rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

pub fn delete_weight(pool: &DbPool, id: i64) -> Result<(), String> {
    let conn = pool.get().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM weight_entries WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn update_weight(pool: &DbPool, id: i64, req: UpdateWeightRequest) -> Result<WeightEntry, String> {
    let conn = pool.get().map_err(|e| e.to_string())?;
    let mut sets = Vec::new();
    let mut param_values: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();
    let mut idx = 1;

    if let Some(ref v) = req.weight_kg { sets.push(format!("weight_kg = ?{}", idx)); param_values.push(Box::new(*v)); idx += 1; }
    if let Some(ref v) = req.date { sets.push(format!("date = ?{}", idx)); param_values.push(Box::new(v.clone())); idx += 1; }
    if let Some(ref v) = req.notes { sets.push(format!("notes = ?{}", idx)); param_values.push(Box::new(v.clone())); idx += 1; }

    if sets.is_empty() { return get_weight_by_id(pool, id); }

    sets.push(format!("updated_at = datetime('now')"));
    let sql = format!("UPDATE weight_entries SET {} WHERE id = ?{}", sets.join(", "), idx);
    param_values.push(Box::new(id));

    let params_refs: Vec<&dyn rusqlite::types::ToSql> = param_values.iter().map(|p| p.as_ref()).collect();
    conn.execute(&sql, params_refs.as_slice()).map_err(|e| e.to_string())?;
    get_weight_by_id(pool, id)
}

pub fn export_all_data(pool: &DbPool) -> Result<ExportData, String> {
    let weights = list_weights(pool, None, None)?;
    Ok(ExportData { menus: crate::menu::list(pool, None)?, weights, plan: crate::plan::list(pool)? })
}
