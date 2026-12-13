use crate::db::DbPool;
use chrono::{Datelike, NaiveDate, NaiveTime, Weekday};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Serialize, Deserialize, Debug)]
pub struct Ingredient {
    name: String,
    amount: Option<f64>,
    unit: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Dish {
    name: String,
    kcal: Option<u32>,
    ingredients: Vec<Ingredient>,
    time: NaiveTime,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Menu {
    monday: NaiveDate,
    revision: u32,
    // Each day has breakfast, lunch, afternoon snack, and dinner in that order.
    days: [[Dish; 4]; 7],
    stock: BTreeMap<String, f64>,
    bought: BTreeMap<String, f64>,
}

pub fn list(pool: &DbPool, monday: Option<NaiveDate>) -> Result<Vec<Menu>, String> {
    let conn = pool.get().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare("SELECT payload FROM menus WHERE ?1 IS NULL OR monday=?1 ORDER BY monday DESC")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([monday.map(|d| d.to_string())], |r| r.get::<_, String>(0))
        .map_err(|e| e.to_string())?;
    rows.map(|row| {
        serde_json::from_str(&row.map_err(|e| e.to_string())?).map_err(|e| e.to_string())
    })
    .collect()
}

pub fn save(pool: &DbPool, mut menu: Menu) -> Result<Menu, String> {
    if menu.monday.weekday() != Weekday::Mon
        || menu.days.iter().flatten().any(|d| {
            d.name.trim().is_empty()
                || d.kcal == Some(0)
                || d.ingredients.iter().any(|i| {
                    i.name.trim().is_empty()
                        || !matches!(i.unit.as_str(), "g" | "ml" | "u" | "porción")
                        || i.amount.is_some_and(|n| n <= 0.0)
                })
        })
        || menu
            .stock
            .values()
            .chain(menu.bought.values())
            .any(|v| *v < 0.0)
    {
        return Err("Revisá los platos y las cantidades de la semana.".into());
    }
    let mut conn = pool.get().map_err(|e| e.to_string())?;
    let tx = conn
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .map_err(|e| e.to_string())?;
    let key = menu.monday.to_string();
    let previous: Option<u32> = tx
        .query_row("SELECT revision FROM menus WHERE monday=?1", [&key], |r| {
            r.get(0)
        })
        .optional()
        .map_err(|e| e.to_string())?;
    if menu.revision != previous.unwrap_or(0) {
        return Err(
            "La semana cambió en otra ventana. Volvé a abrir el menú para ver la nueva versión."
                .into(),
        );
    }
    menu.revision += 1;
    let data = serde_json::to_string(&menu).map_err(|e| e.to_string())?;
    tx.execute(
        "INSERT INTO menus(monday,revision,payload) VALUES(?1,?2,?3)
        ON CONFLICT(monday) DO UPDATE SET revision=excluded.revision, payload=excluded.payload",
        params![key, menu.revision, data],
    )
    .map_err(|e| e.to_string())?;
    tx.commit().map_err(|e| e.to_string())?;
    Ok(menu)
}

/// The four meals planned for a date as (time, label), if that week has a saved menu.
pub fn meals_for(pool: &DbPool, date: NaiveDate) -> Option<Vec<(NaiveTime, String)>> {
    let monday = date - chrono::Duration::days(date.weekday().num_days_from_monday().into());
    let menu = list(pool, Some(monday)).ok()?.pop()?;
    let day = &menu.days[date.weekday().num_days_from_monday() as usize];
    Some(
        ["Desayuno", "Almuerzo", "Merienda", "Cena"]
            .iter()
            .zip(day)
            .map(|(meal, dish)| {
                let label = if dish.name.trim().is_empty() {
                    meal.to_string()
                } else {
                    format!("{meal}: {}", dish.name.trim())
                };
                (dish.time, label)
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    use r2d2_sqlite::SqliteConnectionManager;
    use serde_json::{from_value, json};

    fn week(revision: u32) -> serde_json::Value {
        let dish = json!({"name":"Pollo con arroz","kcal":750,"time":"13:00:00",
            "ingredients":[{"name":"Arroz en crudo","amount":120,"unit":"g"}]});
        let day = json!([dish, dish, dish, dish]);
        json!({"monday":"2026-12-07","revision":revision,"days":[day,day,day,day,day,day,day],
            "stock":{},"bought":{}})
    }

    #[test]
    fn saves_revisions_and_rejects_stale_or_invalid_weeks() {
        let pool = DbPool::builder().max_size(1).build(SqliteConnectionManager::memory()).unwrap();
        db::run_migrations(&pool);
        let saved = save(&pool, from_value(week(0)).unwrap()).unwrap();
        assert_eq!(saved.revision, 1);
        assert!(save(&pool, from_value(week(0)).unwrap()).is_err());
        assert_eq!(save(&pool, from_value(week(1)).unwrap()).unwrap().revision, 2);
        let mut tuesday = week(2);
        tuesday["monday"] = json!("2026-12-08");
        assert!(save(&pool, from_value(tuesday).unwrap()).is_err());
        let meals = meals_for(&pool, "2026-12-13".parse().unwrap()).unwrap();
        assert_eq!(meals[0].1, "Desayuno: Pollo con arroz");
        assert!(meals_for(&pool, "2026-12-14".parse().unwrap()).is_none());
    }
}
