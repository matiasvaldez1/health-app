mod commands;
mod db;
mod handlers;
mod models;
mod menu;
mod plan;
mod reminders;
mod server;
mod services;
mod settings;

use commands::*;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let pool = db::init_pool();
    db::run_migrations(&pool);

    let axum_pool = pool.clone();
    reminders::start(pool.clone());

    std::thread::spawn(move || {
        let rt = tokio::runtime::Runtime::new().expect("failed to create tokio runtime");
        rt.block_on(server::start_server(axum_pool, 3333));
    });

    tauri::Builder::default()
        .manage(pool)
        .invoke_handler(tauri::generate_handler![
            cmd_get_menu,
            cmd_save_menu,
            cmd_save_report,
            cmd_list_plan,
            cmd_checkup_draft,
            cmd_save_plan,
            cmd_delete_plan,
            cmd_create_weight,
            cmd_list_weights,
            cmd_delete_weight,
            cmd_update_weight,
            cmd_export_data,
            cmd_get_settings,
            cmd_save_settings,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
