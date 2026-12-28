use installer_core::backup::{restore_backup, run_backup};
use installer_core::docker::{
    cleanup_for_fresh_install, compose_action, export_credentials_report, fetch_service_logs,
    get_monitor_snapshot, install_stack_cancellable, load_stored_env_view,
};
use installer_core::models::{
    BackupResult, CleanupOptions, CleanupResult, CredentialsSummary, DomainCheckReport,
    InstallConfig, InstallReport, MonitorSnapshot, PrereqStatus, ProgressEvent, StoredEnvView,
    SystemInfo, TlsCertStatus, UpdateApplyResult, UpdateCheckResult,
};
use installer_core::prereqs::{
    auto_install_docker, check_prerequisites, install_and_launch_prereq,
};
use installer_core::system::{detect_project_root, detect_system_info, is_port_available};
use installer_core::tls::{
    apply_tls_mode, check_domain_readiness, disable_tls_lan_http, export_caddy_root_ca,
    inspect_tls_status, CaddyMode,
};
use installer_core::updater::{apply_update, check_for_updates, rollback_to_commit};
use installer_core::{DOMAIN_PUBLISH_GUIDE_EN, DOMAIN_PUBLISH_WARNING_FA};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::{AppHandle, Emitter, State};

pub struct CancelState(pub Arc<AtomicBool>);

fn emit_progress(app: &AppHandle, event: ProgressEvent) {
    let _ = app.emit("installer-progress", event);
}

#[tauri::command]
pub fn get_system_info() -> SystemInfo {
    detect_system_info()
}

#[tauri::command]
pub fn get_default_config(hint_path: Option<String>) -> InstallConfig {
    let sys = detect_system_info();
    let project_path = detect_project_root(hint_path.as_deref()).unwrap_or_else(|| {
        if cfg!(windows) {
            "C:/VohuManah.Core".to_string()
        } else {
            "/opt/VohuManah.Core".to_string()
        }
    });
    InstallConfig::default_for(project_path, sys.default_uploads_path, sys.recommended_lan_ip)
}

#[tauri::command]
pub async fn check_prereqs() -> PrereqStatus {
    tokio::task::spawn_blocking(check_prerequisites)
        .await
        .unwrap_or_else(|_| PrereqStatus {
            docker_installed: false,
            docker_binary: None,
            docker_version: None,
            docker_running: false,
            daemon_error: None,
            compose_v2_installed: false,
            compose_version: None,
            git_installed: false,
            git_binary: None,
            git_version: None,
            acme_sh_installed: false,
            acme_sh_path: None,
            is_apple_silicon: false,
            rosetta_installed: None,
            can_auto_install_docker: false,
            docker_install_hint: "بررسی پیش‌نیازها با خطا مواجه شد.".into(),
            docker_download_url: "https://www.docker.com/products/docker-desktop/".into(),
            can_auto_install_compose: false,
            compose_install_hint: String::new(),
            can_auto_install_git: false,
            git_install_hint: String::new(),
            git_download_url: "https://git-scm.com/downloads".into(),
            permission_issue: None,
        })
}

#[tauri::command]
pub async fn install_docker_auto(app: AppHandle) -> Result<String, String> {
    let app_clone = app.clone();
    tokio::task::spawn_blocking(move || {
        auto_install_docker(move |e| emit_progress(&app_clone, e))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn install_or_launch_prereq(app: AppHandle, target: String) -> Result<String, String> {
    let app_clone = app.clone();
    tokio::task::spawn_blocking(move || {
        install_and_launch_prereq(&target, move |e| emit_progress(&app_clone, e))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn cancel_active_operation(state: State<'_, CancelState>) {
    state.0.store(true, Ordering::SeqCst);
}

#[tauri::command]
pub fn check_port_available(bind_ip: String, port: u16) -> bool {
    is_port_available(&bind_ip, port)
}

#[tauri::command]
pub async fn run_install(
    app: AppHandle,
    state: State<'_, CancelState>,
    config: InstallConfig,
) -> Result<InstallReport, String> {
    state.0.store(false, Ordering::SeqCst);
    let cancel_flag = state.0.clone();
    install_stack_cancellable(&config, |e| emit_progress(&app, e), Some(&cancel_flag))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn cleanup_install(
    app: AppHandle,
    project_path: String,
    options: CleanupOptions,
) -> Result<CleanupResult, String> {
    cleanup_for_fresh_install(&project_path, &options, |e| emit_progress(&app, e))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn save_credentials_report(
    credentials: CredentialsSummary,
    target_path: String,
) -> Result<String, String> {
    export_credentials_report(&credentials, Path::new(&target_path)).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn load_env_view(project_path: String) -> Result<StoredEnvView, String> {
    load_stored_env_view(&project_path).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_monitor(project_path: String) -> Result<MonitorSnapshot, String> {
    get_monitor_snapshot(&project_path)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn run_service_action(project_path: String, action: String) -> Result<String, String> {
    compose_action(&project_path, &action)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_logs(
    project_path: String,
    service: String,
    tail: usize,
) -> Result<String, String> {
    fetch_service_logs(&project_path, &service, tail.clamp(20, 1000))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn create_backup(
    app: AppHandle,
    project_path: String,
    destination_dir: String,
    full_backup: bool,
    passphrase: Option<String>,
) -> Result<BackupResult, String> {
    run_backup(
        &project_path,
        &destination_dir,
        full_backup,
        passphrase.as_deref(),
        |e| emit_progress(&app, e),
    )
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn apply_restore(
    app: AppHandle,
    project_path: String,
    backup_file: String,
    passphrase: Option<String>,
    restore_uploads: bool,
) -> Result<String, String> {
    restore_backup(
        &project_path,
        &backup_file,
        passphrase.as_deref(),
        restore_uploads,
        |e| emit_progress(&app, e),
    )
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_domain_guides() -> serde_json::Value {
    serde_json::json!({
        "warningFa": DOMAIN_PUBLISH_WARNING_FA,
        "guideEn": DOMAIN_PUBLISH_GUIDE_EN
    })
}

#[tauri::command]
pub async fn check_domain(domain: String) -> DomainCheckReport {
    check_domain_readiness(&domain).await
}

#[tauri::command]
pub async fn get_tls_status(project_path: String) -> TlsCertStatus {
    inspect_tls_status(&project_path).await
}

#[tauri::command]
pub async fn configure_tls(
    app: AppHandle,
    project_path: String,
    mode: String,
    value: String,
) -> Result<String, String> {
    let result = match mode.as_str() {
        "domain" => apply_tls_mode(
            &project_path,
            CaddyMode::DomainLetsEncrypt(value),
            |e| emit_progress(&app, e),
        )
        .await,
        "ip" => apply_tls_mode(
            &project_path,
            CaddyMode::IpInternalTls(value),
            |e| emit_progress(&app, e),
        )
        .await,
        "custom" => apply_tls_mode(
            &project_path,
            CaddyMode::CustomCert(value),
            |e| emit_progress(&app, e),
        )
        .await,
        "http" => disable_tls_lan_http(&project_path, |e| emit_progress(&app, e)).await,
        _ => Err(anyhow::anyhow!("حالت SSL نامعتبر: {}", mode)),
    };
    result.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn export_root_ca(project_path: String, dest_path: String) -> Result<String, String> {
    export_caddy_root_ca(&project_path, &dest_path)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn check_updates(project_path: String) -> Result<UpdateCheckResult, String> {
    check_for_updates(&project_path)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn perform_update(
    app: AppHandle,
    project_path: String,
    target_ref: Option<String>,
    backup_before: bool,
) -> Result<UpdateApplyResult, String> {
    apply_update(
        &project_path,
        target_ref.as_deref(),
        backup_before,
        |e| emit_progress(&app, e),
    )
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn rollback_update(
    app: AppHandle,
    project_path: String,
    commit_or_tag: String,
) -> Result<String, String> {
    rollback_to_commit(&project_path, &commit_or_tag, |e| emit_progress(&app, e))
        .await
        .map_err(|e| e.to_string())
}
