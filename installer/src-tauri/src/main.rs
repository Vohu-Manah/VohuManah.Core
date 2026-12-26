#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;

use std::sync::atomic::AtomicBool;
use std::sync::Arc;

fn main() {
    tauri::Builder::default()
        .manage(commands::CancelState(Arc::new(AtomicBool::new(false))))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .invoke_handler(tauri::generate_handler![
            commands::get_system_info,
            commands::get_default_config,
            commands::check_prereqs,
            commands::install_docker_auto,
            commands::install_or_launch_prereq,
            commands::cancel_active_operation,
            commands::check_port_available,
            commands::run_install,
            commands::cleanup_install,
            commands::save_credentials_report,
            commands::load_env_view,
            commands::get_monitor,
            commands::run_service_action,
            commands::get_logs,
            commands::create_backup,
            commands::apply_restore,
            commands::get_domain_guides,
            commands::check_domain,
            commands::get_tls_status,
            commands::configure_tls,
            commands::export_root_ca,
            commands::check_updates,
            commands::perform_update,
            commands::rollback_update,
        ])
        .run(tauri::generate_context!())
        .expect("error while running VohuManah installer");
}
