use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum InstallMode {
    Automatic,
    Advanced,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum SourceMode {
    LocalPath,
    CloneRepo,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum PublishMode {
    LanHttp,
    IpSelfSignedHttps,
    DomainLetsEncrypt,
    DomainAcmeSh,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkInterfaceInfo {
    pub name: String,
    pub ip: String,
    pub is_ipv4: bool,
    pub is_loopback: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemInfo {
    pub os: String,
    pub os_version: String,
    pub arch: String,
    pub linux_distro: Option<String>,
    pub is_apple_silicon: bool,
    pub rosetta_detected: Option<bool>,
    pub is_headless_linux: bool,
    pub total_memory_mb: u64,
    pub available_disk_gb: u64,
    pub default_uploads_path: String,
    pub interfaces: Vec<NetworkInterfaceInfo>,
    pub recommended_lan_ip: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrereqStatus {
    pub docker_installed: bool,
    pub docker_binary: Option<String>,
    pub docker_version: Option<String>,
    pub docker_running: bool,
    pub daemon_error: Option<String>,
    pub compose_v2_installed: bool,
    pub compose_version: Option<String>,
    pub git_installed: bool,
    pub git_binary: Option<String>,
    pub git_version: Option<String>,
    pub acme_sh_installed: bool,
    pub acme_sh_path: Option<String>,
    pub is_apple_silicon: bool,
    pub rosetta_installed: Option<bool>,
    pub can_auto_install_docker: bool,
    pub docker_install_hint: String,
    pub docker_download_url: String,
    pub can_auto_install_compose: bool,
    pub compose_install_hint: String,
    pub can_auto_install_git: bool,
    pub git_install_hint: String,
    pub git_download_url: String,
    pub permission_issue: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallConfig {
    pub mode: InstallMode,
    pub source_mode: SourceMode,
    pub project_path: String,
    pub repo_url: String,
    pub aspnet_environment: String,
    pub sql_server_image: String,
    pub sql_server_pid: String,
    pub sql_server_database: String,
    pub sql_server_port: u16,
    pub sql_server_bind_ip: String,
    pub web_api_port: u16,
    pub web_api_bind_ip: String,
    pub web_ui_port: u16,
    pub web_ui_bind_ip: String,
    pub seq_port: u16,
    pub seq_bind_ip: String,
    pub http_port: u16,
    pub https_port: u16,
    pub https_bind_ip: String,
    pub uploads_host_path: String,
    pub backup_volume_name: String,
    pub publish_mode: PublishMode,
    pub domain: Option<String>,
    pub acme_email: Option<String>,
    pub lan_ip: String,
    pub docker_registry: String,
    pub app_image_tag: String,
    pub http_proxy: String,
    pub https_proxy: String,
    pub timezone: String,
    pub override_sql_password: Option<String>,
}

impl InstallConfig {
    pub fn default_for(project_path: String, default_uploads_path: String, lan_ip: String) -> Self {
        Self {
            mode: InstallMode::Automatic,
            source_mode: SourceMode::LocalPath,
            project_path,
            repo_url: crate::DEFAULT_REPO_URL.to_string(),
            aspnet_environment: "Production".to_string(),
            sql_server_image: crate::DEFAULT_SQL_SERVER_IMAGE.to_string(),
            sql_server_pid: "Express".to_string(),
            sql_server_database: "Library".to_string(),
            sql_server_port: 1433,
            sql_server_bind_ip: "127.0.0.1".to_string(),
            web_api_port: 5000,
            web_api_bind_ip: "127.0.0.1".to_string(),
            web_ui_port: 5002,
            web_ui_bind_ip: "0.0.0.0".to_string(),
            seq_port: 8081,
            seq_bind_ip: "127.0.0.1".to_string(),
            http_port: 80,
            https_port: 443,
            https_bind_ip: "0.0.0.0".to_string(),
            uploads_host_path: default_uploads_path,
            backup_volume_name: "backup-data".to_string(),
            publish_mode: PublishMode::LanHttp,
            domain: None,
            acme_email: None,
            lan_ip,
            docker_registry: crate::DEFAULT_DOCKER_REGISTRY.to_string(),
            app_image_tag: "latest".to_string(),
            http_proxy: String::new(),
            https_proxy: String::new(),
            timezone: "Asia/Tehran".to_string(),
            override_sql_password: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CredentialsSummary {
    pub access_urls: Vec<String>,
    pub api_health_url: String,
    pub seq_url: String,
    pub database_name: String,
    pub sql_user: String,
    pub sql_password: String,
    pub jwt_secret_set: bool,
    pub jwt_issuer: String,
    pub jwt_audience: String,
    pub admin_username: String,
    pub admin_default_password: String,
    pub admin_must_change_password: bool,
    pub uploads_host_path: String,
    pub backup_volume_name: String,
    pub env_path: String,
    pub env_permissions_note: String,
    pub used_local_build_fallback: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallReport {
    pub success: bool,
    pub credentials: CredentialsSummary,
    pub containers: Vec<ContainerStatus>,
    pub api_health_ok: bool,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressEvent {
    pub step: String,
    pub percent: u8,
    pub level: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContainerStatus {
    pub name: String,
    pub service: String,
    pub state: String,
    pub status: String,
    pub health: String,
    pub image: String,
    pub ports: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContainerStats {
    pub name: String,
    pub cpu_percent: String,
    pub mem_usage: String,
    pub mem_percent: String,
    pub net_io: String,
    pub block_io: String,
    pub pids: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VolumeUsage {
    pub name: String,
    pub driver: String,
    pub size: String,
    pub mountpoint: String,
    pub links: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiHealthReport {
    pub url: String,
    pub reachable: bool,
    pub status_code: Option<u16>,
    pub overall_status: String,
    pub raw_body: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorSnapshot {
    pub timestamp: String,
    pub containers: Vec<ContainerStatus>,
    pub stats: Vec<ContainerStats>,
    pub volumes: Vec<VolumeUsage>,
    pub api_health: ApiHealthReport,
    pub uploads_host_path: String,
    pub uploads_size_mb: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupResult {
    pub file_path: String,
    pub size_bytes: u64,
    pub includes_uploads: bool,
    pub includes_env: bool,
    pub encrypted: bool,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TlsCertStatus {
    pub configured_mode: String,
    pub cert_path: Option<String>,
    pub subject: Option<String>,
    pub issuer: Option<String>,
    pub not_after: Option<String>,
    pub days_remaining: Option<i64>,
    pub renewal_warning: bool,
    pub key_permissions_ok: bool,
    pub caddy_running: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DomainCheckReport {
    pub domain: String,
    pub resolved_ips: Vec<String>,
    pub dns_ok: bool,
    pub port_80_open_local: bool,
    pub port_443_open_local: bool,
    pub https_reachable: bool,
    pub https_status_code: Option<u16>,
    pub warning_fa: String,
    pub guide_en: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCheckResult {
    pub source: String,
    pub current_ref: String,
    pub latest_ref: String,
    pub current_commit: String,
    pub latest_commit: Option<String>,
    pub update_available: bool,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateApplyResult {
    pub success: bool,
    pub previous_commit: String,
    pub current_commit: String,
    pub backup_path: Option<String>,
    pub used_local_build_fallback: bool,
    pub health_ok: bool,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoredEnvView {
    pub path: String,
    pub entries: BTreeMap<String, String>,
    pub permissions_note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupOptions {
    pub remove_volumes: bool,
    pub remove_local_images: bool,
    pub remove_env_file: bool,
    pub remove_uploads_data: bool,
    pub remove_caddy_certs: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupResult {
    pub success: bool,
    pub actions: Vec<String>,
    pub warnings: Vec<String>,
    pub message: String,
}
