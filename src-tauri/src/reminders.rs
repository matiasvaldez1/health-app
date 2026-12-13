use crate::db::DbPool;
use chrono::{Local, NaiveTime, Timelike};
use std::time::Duration;

const FALLBACK_MEALS: [(&str, &str); 4] = [
    ("08:30", "Desayuno"),
    ("13:00", "Almuerzo"),
    ("17:00", "Merienda"),
    ("21:00", "Cena"),
];
const HABITS: [(&str, &str, &str); 3] = [
    ("10:00", "Caminata", "Salí a caminar 30 minutos."),
    ("18:30", "Caminata", "Segunda caminata de 30 minutos."),
    ("23:00", "A dormir", "Preparate para dormir 8 horas."),
];

fn at(time: &str) -> NaiveTime {
    NaiveTime::parse_from_str(time, "%H:%M").expect("valid reminder time")
}

/// Today's reminders, using the meal times and dishes of the saved weekly menu when there is one.
fn schedule(pool: &DbPool) -> Vec<(NaiveTime, String, String)> {
    let today = Local::now().date_naive();
    let meals = crate::menu::meals_for(pool, today).unwrap_or_else(|| {
        FALLBACK_MEALS
            .iter()
            .map(|(time, meal)| (at(time), meal.to_string()))
            .collect()
    });
    let mut items: Vec<_> = meals
        .into_iter()
        .map(|(time, label)| (time, "Hora de comer".to_string(), label))
        .chain(
            HABITS
                .iter()
                .map(|(time, title, body)| (at(time), title.to_string(), body.to_string())),
        )
        .collect();
    items.sort_by_key(|item| item.0);
    items
}

/// Checks every 20 seconds and notifies each reminder once, during the minute it is due.
pub fn start(pool: DbPool) {
    #[cfg(target_os = "macos")]
    let _ = mac_notification_sys::set_application("com.matiasvaldez.health-tracker");
    std::thread::spawn(move || {
        let mut last_sent: Option<(chrono::NaiveDate, NaiveTime)> = None;
        loop {
            std::thread::sleep(Duration::from_secs(20));
            if !crate::settings::reminders_enabled() {
                continue;
            }
            let now = Local::now();
            let minute = now.time().with_second(0).and_then(|t| t.with_nanosecond(0));
            let Some(minute) = minute else { continue };
            if last_sent == Some((now.date_naive(), minute)) {
                continue;
            }
            for (time, title, body) in schedule(&pool) {
                if time.with_second(0) == Some(minute) {
                    last_sent = Some((now.date_naive(), minute));
                    notify(&title, &body);
                }
            }
        }
    });
}

#[cfg(target_os = "macos")]
fn notify(title: &str, body: &str) {
    let _ = mac_notification_sys::send_notification(
        title,
        None,
        body,
        Some(mac_notification_sys::Notification::new().sound("default").asynchronous(true)),
    );
}

#[cfg(not(target_os = "macos"))]
fn notify(_title: &str, _body: &str) {}
