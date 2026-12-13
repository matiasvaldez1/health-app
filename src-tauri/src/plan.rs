use crate::db::DbPool;
use chrono::{Local, NaiveDate};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
pub enum Record {
    Day {
        date: NaiveDate,
        breakfast: Option<u32>,
        lunch: Option<u32>,
        snack: Option<u32>,
        dinner: Option<u32>,
        extras: Option<u32>,
        hunger: Option<u8>,
        walk_am: Option<u16>,
        walk_pm: Option<u16>,
        sleep: Option<f64>,
        sessions: Option<u8>,
        notes: Option<String>,
    },
    Checkup {
        date: NaiveDate,
        measurements: BTreeMap<String, f64>,
        notes: Option<String>,
    },
}

impl Record {
    fn key(&self) -> (&'static str, NaiveDate) {
        match self {
            Self::Day { date, .. } => ("day", *date),
            Self::Checkup { date, .. } => ("checkup", *date),
        }
    }

    fn validate(&self) -> Result<(), String> {
        if self.key().1 > Local::now().date_naive() {
            return Err("Elegí hoy o una fecha anterior.".into());
        }
        match self {
            Self::Day {
                hunger,
                walk_am,
                walk_pm,
                sleep,
                breakfast,
                lunch,
                snack,
                dinner,
                ..
            } => {
                if hunger.is_some_and(|h| !(1..=5).contains(&h)) {
                    return Err("Elegí un nivel de hambre del 1 al 5.".into());
                }
                if u32::from(walk_am.unwrap_or(0)) + u32::from(walk_pm.unwrap_or(0)) > 1440
                    || !(0.0..=24.0).contains(&sleep.unwrap_or(0.0))
                {
                    return Err("Revisá los minutos de caminata y las horas de sueño.".into());
                }
                if [breakfast, lunch, snack, dinner].contains(&&Some(0)) {
                    return Err("Ingresá las kcal de cada comida o desmarcala.".into());
                }
            }
            Self::Checkup { measurements, .. } => {
                if measurements.is_empty() {
                    return Err("Cargá al menos una medición.".into());
                }
                for (key, value) in measurements {
                    if !value.is_finite()
                        || *value <= 0.0
                        || (key.ends_with("_pct") && *value > 100.0)
                    {
                        return Err("Revisá las mediciones y los porcentajes.".into());
                    }
                }
            }
        }
        Ok(())
    }
}

pub fn list(pool: &DbPool) -> Result<Vec<Record>, String> {
    let conn = pool.get().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare("SELECT payload FROM plan_records ORDER BY date DESC, kind")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |row| row.get::<_, String>(0))
        .map_err(|e| e.to_string())?;
    rows.map(|row| {
        serde_json::from_str(&row.map_err(|e| e.to_string())?).map_err(|e| e.to_string())
    })
    .collect()
}

pub fn save(pool: &DbPool, record: Record) -> Result<Record, String> {
    record.validate()?;
    let (kind, date) = record.key();
    let payload = serde_json::to_string(&record).map_err(|e| e.to_string())?;
    let conn = pool.get().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO plan_records(kind, date, payload) VALUES (?1, ?2, ?3)
         ON CONFLICT(kind, date) DO UPDATE SET payload = excluded.payload",
        params![kind, date.to_string(), payload],
    )
    .map_err(|e| e.to_string())?;
    Ok(record)
}

pub fn delete(pool: &DbPool, kind: &str, date: NaiveDate) -> Result<(), String> {
    let conn = pool.get().map_err(|e| e.to_string())?;
    conn.execute(
        "DELETE FROM plan_records WHERE kind = ?1 AND date = ?2",
        params![kind, date.to_string()],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{db, services};
    use r2d2_sqlite::SqliteConnectionManager;
    use serde_json::{from_value, json};

    fn database() -> DbPool {
        let pool = DbPool::builder()
            .max_size(1)
            .build(SqliteConnectionManager::memory())
            .unwrap();
        db::run_migrations(&pool);
        pool
    }

    #[test]
    fn preserves_history_updates_by_day_and_exports_both_kinds() {
        let pool = database();
        pool.get()
            .unwrap()
            .execute(
                "INSERT INTO weight_entries(weight_kg,date) VALUES(80,'2020-01-01')",
                [],
            )
            .unwrap();
        let day =
            json!({"kind":"day","date":"2020-01-02","breakfast":500,"walk_am":30,"sleep":7.5});
        let control =
            json!({"kind":"checkup","date":"2020-01-02","measurements":{"waist_cm":90.5}});
        save(&pool, from_value(day.clone()).unwrap()).unwrap();
        save(&pool, from_value(control).unwrap()).unwrap();
        db::run_migrations(&pool);
        let mut updated = day;
        updated["breakfast"] = json!(450);
        save(&pool, from_value(updated).unwrap()).unwrap();
        let data = services::export_all_data(&pool).unwrap();
        assert_eq!(data.weights.len(), 1);
        assert_eq!(data.plan.len(), 2);
        assert!(matches!(
            data.plan[1],
            Record::Day {
                breakfast: Some(450),
                ..
            }
        ));
        delete(&pool, "day", "2020-01-02".parse().unwrap()).unwrap();
        let records = list(&pool).unwrap();
        assert_eq!(records.len(), 1);
        assert!(matches!(records[0], Record::Checkup { .. }));
    }

    #[test]
    fn rejects_invalid_measurements_and_durations() {
        let pool = database();
        for input in [
            json!({"kind":"day","date":"2020-01-01","sleep":25}),
            json!({"kind":"day","date":"2020-01-01","walk_am":900,"walk_pm":600}),
            json!({"kind":"day","date":"2020-01-01","lunch":0}),
            json!({"kind":"day","date":"2999-01-01","lunch":500}),
            json!({"kind":"checkup","date":"2020-01-01","measurements":{}}),
            json!({"kind":"checkup","date":"2020-01-01","measurements":{"fat_pct":101}}),
            json!({"kind":"checkup","date":"2020-01-01","measurements":{"weight_kg":-1}}),
        ] {
            assert!(save(&pool, from_value(input).unwrap()).is_err());
        }
        assert!(list(&pool).unwrap().is_empty());
    }
}
