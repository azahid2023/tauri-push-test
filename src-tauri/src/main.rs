// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod notification_service;

use notification_service::NotificationService;
use tauri::Manager;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notifications::init())
        .setup(|app| {
            // Initialize the notification service
            let service = NotificationService::new(app.handle().clone());
            
            // Start the service automatically on app startup
            service.start();
            
            // Manage the service state
            app.manage(service);
            
            println!("Notification service initialized and started");
            
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::start_notification_service,
            commands::stop_notification_service,
            commands::is_service_running,
            commands::schedule_notification,
            commands::send_immediate_notification,
            commands::schedule_repeating_notification,
            commands::cancel_notification,
            commands::get_scheduled_notifications,
            commands::clear_all_notifications,
            commands::get_notification_count,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
