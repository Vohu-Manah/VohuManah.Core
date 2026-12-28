use crate::models::{
    ApiHealthReport, CleanupOptions, CleanupResult, ContainerStats, ContainerStatus,
    CredentialsSummary, InstallConfig, InstallReport, MonitorSnapshot, ProgressEvent,
    PublishMode, StoredEnvView, VolumeUsage,
};
use crate::secrets::{
    check_file_permissions_restricted, generate_jwt_secret, generate_sql_password,
    validate_sql_password, EnvFile,
};
use crate::system::{
    directory_size_mb, ensure_writable_dir, is_port_available, validate_database_name,
    validate_domain, validate_ip_or_empty,
};
use crate::tls::{write_caddyfile_for_config, CaddyMode};
use crate::tools::docker_async_command;
use anyhow::{bail, Context, Result};
use chrono::Utc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

pub fn docker_dir(project_path: &str) -> PathBuf {
    Path::new(project_path).join("docker")
}

pub fn compose_file(project_path: &str) -> PathBuf {
    docker_dir(project_path).join("docker-compose.yml")
}

pub fn env_file_path(project_path: &str) -> PathBuf {
    docker_dir(project_path).join(".env")
}

pub fn env_example_path(project_path: &str) -> PathBuf {
    docker_dir(project_path).join(".env.example")
}

pub fn validate_config(config: &InstallConfig) -> Result<()> {
    if !validate_database_name(&config.sql_server_database) {
        bail!("نام دیتابیس معتبر نیست. فقط حروف انگلیسی، اعداد، _ و - مجاز است.");
    }
    if config.sql_server_port == 0
        || config.web_api_port == 0
        || config.web_ui_port == 0
        || config.seq_port == 0
    {
        bail!("شماره پورت‌ها باید بین ۱ تا ۶۵۵۳۵ باشد.");
    }
    for (label, ip) in [
        ("SQL Server", &config.sql_server_bind_ip),
        ("Web API", &config.web_api_bind_ip),
        ("Web UI", &config.web_ui_bind_ip),
        ("Seq", &config.seq_bind_ip),
        ("HTTPS", &config.https_bind_ip),
    ] {
        if !validate_ip_or_empty(ip) {
            bail!("آدرس IP بایند برای {} نامعتبر است: {}", label, ip);
        }
    }
    if matches!(
        config.publish_mode,
        PublishMode::DomainLetsEncrypt | PublishMode::DomainAcmeSh
    ) {
        let domain = config.domain.as_deref().unwrap_or("").trim();
        if !validate_domain(domain) {
            bail!("برای حالت دامنه، وارد کردن دامنه معتبر (مانند library.example.com) الزامی است.");
        }
    }
    if let Some(pw) = &config.override_sql_password {
        if !pw.trim().is_empty() {
            validate_sql_password(pw.trim())?;
        }
    }
    Ok(())
}

pub fn build_compose_command(project_path: &str, env: Option<&EnvFile>, enable_https: bool) -> Command {
    let mut cmd = docker_async_command();
    cmd.current_dir(docker_dir(project_path));
    cmd.args(["compose", "-f", "docker-compose.yml"]);
    if env_file_path(project_path).is_file() {
        cmd.args(["--env-file", ".env"]);
    }
    if enable_https {
        cmd.args(["--profile", "https"]);
    }
    if let Some(env_file) = env {
        for key in ["HTTP_PROXY", "HTTPS_PROXY", "NO_PROXY"] {
            if let Some(val) = env_file.get(key) {
                if !val.trim().is_empty() {
                    cmd.env(key, val.trim());
                }
            }
        }
    }
    cmd
}

pub async fn run_compose_streaming<F>(
    project_path: &str,
    env: Option<&EnvFile>,
    enable_https: bool,
    args: &[&str],
    emit: &F,
    step: &str,
    percent: u8,
) -> Result<()>
where
    F: Fn(ProgressEvent),
{
    run_compose_streaming_cancellable(project_path, env, enable_https, args, emit, step, percent, None).await
}

pub async fn run_compose_streaming_cancellable<F>(
    project_path: &str,
    env: Option<&EnvFile>,
    enable_https: bool,
    args: &[&str],
    emit: &F,
    step: &str,
    percent: u8,
    cancel: Option<&AtomicBool>,
) -> Result<()>
where
    F: Fn(ProgressEvent),
{
    if is_cancelled(cancel) {
        bail!("عملیات توسط کاربر متوقف شد.");
    }
    let mut cmd = build_compose_command(project_path, env, enable_https);
    if let Some(e) = env {
        for key in ["SQL_SERVER_PASSWORD", "JWT_SECRET"] {
            if let Some(val) = e.get(key) {
                if !val.trim().is_empty() && !env_file_path(project_path).is_file() {
                    cmd.env(key, val.trim());
                }
            }
        }
    }
    cmd.args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = cmd
        .spawn()
        .with_context(|| format!("اجرای docker compose {:?} ناموفق بود.", args))?;

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    let mut out_lines = Vec::new();
    let mut err_lines = Vec::new();

    let (tx, mut rx) = tokio::sync::mpsc::channel::<(bool, String)>(128);
    let tx_out = tx.clone();
    let t_out = tokio::spawn(async move {
        if let Some(stream) = stdout {
            let mut reader = BufReader::new(stream).lines();
            while let Ok(Some(line)) = reader.next_line().await {
                let _ = tx_out.send((false, line)).await;
            }
        }
    });
    let tx_err = tx.clone();
    let t_err = tokio::spawn(async move {
        if let Some(stream) = stderr {
            let mut reader = BufReader::new(stream).lines();
            while let Ok(Some(line)) = reader.next_line().await {
                let _ = tx_err.send((true, line)).await;
            }
        }
    });
    drop(tx);

    let mut cancelled = false;
    let mut tick = tokio::time::interval(Duration::from_millis(200));
    loop {
        tokio::select! {
            item = rx.recv() => {
                match item {
                    Some((is_err, line)) => {
                        let trimmed = line.trim();
                        if !trimmed.is_empty() {
                            if is_err {
                                err_lines.push(trimmed.to_string());
                            } else {
                                out_lines.push(trimmed.to_string());
                            }
                            emit(ProgressEvent {
                                step: step.to_string(),
                                percent,
                                level: if is_err { "debug".into() } else { "info".into() },
                                message: trimmed.to_string(),
                            });
                        }
                    }
                    None => break,
                }
            }
            _ = tick.tick() => {
                if is_cancelled(cancel) {
                    cancelled = true;
                    let _ = child.kill().await;
                    emit(ProgressEvent {
                        step: step.to_string(),
                        percent,
                        level: "warning".into(),
                        message: "عملیات توسط کاربر متوقف شد.".into(),
                    });
                    break;
                }
            }
        }
    }

    let _ = t_out.await;
    let _ = t_err.await;
    let status = child.wait().await?;
    if cancelled {
        bail!("عملیات توسط کاربر متوقف شد.");
    }
    if !status.success() {
        let tail = err_lines
            .iter()
            .rev()
            .take(8)
            .cloned()
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<Vec<_>>()
            .join("\n");
        bail!(
            "فرمان docker compose با خطا پایان یافت (کد {:?}):\n{}",
            status.code(),
            tail
        );
    }
    Ok(())
}

fn is_cancelled(cancel: Option<&AtomicBool>) -> bool {
    cancel.map(|f| f.load(Ordering::SeqCst)).unwrap_or(false)
}

pub async fn pull_or_build_and_up<F>(
    project_path: &str,
    env: &EnvFile,
    enable_https: bool,
    emit: &F,
) -> Result<bool>
where
    F: Fn(ProgressEvent),
{
    pull_or_build_and_up_cancellable(project_path, env, enable_https, emit, None).await
}

pub async fn pull_or_build_and_up_cancellable<F>(
    project_path: &str,
    env: &EnvFile,
    enable_https: bool,
    emit: &F,
    cancel: Option<&AtomicBool>,
) -> Result<bool>
where
    F: Fn(ProgressEvent),
{
    if is_cancelled(cancel) {
        bail!("عملیات توسط کاربر متوقف شد.");
    }
    emit(ProgressEvent {
        step: "pull-images".into(),
        percent: 45,
        level: "info".into(),
        message: "تلاش برای دریافت ایمیج‌ها از GitHub Container Registry (GHCR)...".into(),
    });

    let pull_result = run_compose_streaming_cancellable(
        project_path,
        Some(env),
        enable_https,
        &["pull"],
        emit,
        "pull-images",
        55,
        cancel,
    )
    .await;

    if is_cancelled(cancel) {
        bail!("عملیات توسط کاربر متوقف شد.");
    }

    let mut used_fallback = false;
    match pull_result {
        Ok(()) => {
            emit(ProgressEvent {
                step: "up".into(),
                percent: 70,
                level: "info".into(),
                message: "ایمیج‌ها با موفقیت دریافت شدند. در حال راه‌اندازی سرویس‌ها...".into(),
            });
            if let Err(up_err) = run_compose_streaming_cancellable(
                project_path,
                Some(env),
                enable_https,
                &["up", "-d", "--no-build"],
                emit,
                "up",
                78,
                cancel,
            )
            .await
            {
                if is_cancelled(cancel) {
                    bail!("عملیات توسط کاربر متوقف شد.");
                }
                used_fallback = true;
                emit(ProgressEvent {
                    step: "build-fallback".into(),
                    percent: 72,
                    level: "warning".into(),
                    message: format!(
                        "راه‌اندازی با ایمیج آماده ناموفق بود؛ سوئیچ به ساخت محلی از سورس پروژه: {}",
                        up_err
                    ),
                });
                run_compose_streaming_cancellable(
                    project_path,
                    Some(env),
                    enable_https,
                    &["up", "-d", "--build"],
                    emit,
                    "build-fallback",
                    82,
                    cancel,
                )
                .await?;
            }
        }
        Err(pull_err) => {
            used_fallback = true;
            emit(ProgressEvent {
                step: "build-fallback".into(),
                percent: 58,
                level: "warning".into(),
                message: format!(
                    "دریافت از GHCR انجام نشد؛ ساخت ایمیج‌ها روی سیستم میزبان آغاز می‌شود... ({})",
                    pull_err.lines_summary()
                ),
            });
            let _ = run_compose_streaming_cancellable(
                project_path,
                Some(env),
                enable_https,
                &["pull", "--ignore-pull-failures", "sql-server", "seq"],
                emit,
                "build-fallback",
                64,
                cancel,
            )
            .await;
            if is_cancelled(cancel) {
                bail!("عملیات توسط کاربر متوقف شد.");
            }
            run_compose_streaming_cancellable(
                project_path,
                Some(env),
                enable_https,
                &["up", "-d", "--build"],
                emit,
                "build-fallback",
                80,
                cancel,
            )
            .await?;
        }
    }

    Ok(used_fallback)
}

trait ErrSummary {
    fn lines_summary(&self) -> String;
}

impl ErrSummary for anyhow::Error {
    fn lines_summary(&self) -> String {
        self.to_string()
            .lines()
            .last()
            .unwrap_or("خطای نامشخص")
            .to_string()
    }
}

pub fn normalize_aspnet_environment(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "production" | "prod" | "" => "Production".to_string(),
        "development" | "dev" => "Development".to_string(),
        "staging" | "stage" => "Staging".to_string(),
        _ => raw.trim().to_string(),
    }
}

pub fn prepare_env_for_install(config: &InstallConfig) -> Result<(EnvFile, String, String)> {
    let env_path = env_file_path(&config.project_path);
    let example_path = env_example_path(&config.project_path);
    let mut env = EnvFile::load_or_example(&env_path, &example_path)?;

    let generated_sql_pw = generate_sql_password(24);
    if let Some(custom_pw) = &config.override_sql_password {
        if !custom_pw.trim().is_empty() {
            env.set("SQL_SERVER_PASSWORD", custom_pw.trim());
        } else {
            env.set_if_empty("SQL_SERVER_PASSWORD", &generated_sql_pw);
        }
    } else {
        env.set_if_empty("SQL_SERVER_PASSWORD", &generated_sql_pw);
    }

    let generated_jwt = generate_jwt_secret();
    env.set_if_empty("JWT_SECRET", &generated_jwt);
    env.set_if_empty("JWT_ISSUER", "vohumanah-api");
    env.set_if_empty("JWT_AUDIENCE", "vohumanah-ui");
    env.set_if_empty("JWT_EXPIRATION_MINUTES", "60");
    env.set_if_empty("JWT_REFRESH_TOKEN_DAYS", "7");

    env.set(
        "ASPNETCORE_ENVIRONMENT",
        &normalize_aspnet_environment(&config.aspnet_environment),
    );
    env.set("TZ", &config.timezone);
    env.set("SQL_SERVER_IMAGE", &config.sql_server_image);
    env.set("SQL_SERVER_PID", &config.sql_server_pid);
    env.set("SQL_SERVER_DATABASE", &config.sql_server_database);
    env.set("SQL_SERVER_PORT", &config.sql_server_port.to_string());
    env.set("SQL_SERVER_BIND_IP", &config.sql_server_bind_ip);
    env.set("WEB_API_HTTP_PORT", &config.web_api_port.to_string());
    env.set("WEB_API_BIND_IP", &config.web_api_bind_ip);
    env.set("WEB_UI_PORT", &config.web_ui_port.to_string());
    env.set("WEB_UI_BIND_IP", &config.web_ui_bind_ip);
    env.set("SEQ_PORT", &config.seq_port.to_string());
    env.set("SEQ_BIND_IP", &config.seq_bind_ip);
    env.set("HTTP_PORT", &config.http_port.to_string());
    env.set("HTTPS_PORT", &config.https_port.to_string());
    env.set("HTTPS_BIND_IP", &config.https_bind_ip);
    env.set("BACKUP_VOLUME_NAME", &config.backup_volume_name);
    env.set("UPLOADS_HOST_PATH", &config.uploads_host_path);
    env.set("VITE_API_BASE_URL", "");
    env.set("DOCKER_REGISTRY", &config.docker_registry);
    env.set("APP_IMAGE_TAG", &config.app_image_tag);
    env.set("WEB_API_IMAGE_NAME", crate::DEFAULT_WEB_API_IMAGE);
    env.set("WEB_UI_IMAGE_NAME", crate::DEFAULT_WEB_UI_IMAGE);
    env.set("HTTP_PROXY", &config.http_proxy);
    env.set("HTTPS_PROXY", &config.https_proxy);

    let https_enabled = !matches!(config.publish_mode, PublishMode::LanHttp);
    env.set("COOKIE_SECURE", if https_enabled { "1" } else { "0" });

    let perms_note = env.save_restricted(&env_path)?;
    Ok((env, env_path.to_string_lossy().to_string(), perms_note))
}

pub async fn install_stack<F>(config: &InstallConfig, emit: F) -> Result<InstallReport>
where
    F: Fn(ProgressEvent),
{
    install_stack_cancellable(config, emit, None).await
}

pub async fn install_stack_cancellable<F>(
    config: &InstallConfig,
    emit: F,
    cancel: Option<&AtomicBool>,
) -> Result<InstallReport>
where
    F: Fn(ProgressEvent),
{
    if is_cancelled(cancel) {
        bail!("عملیات توسط کاربر متوقف شد.");
    }
    validate_config(config)?;
    let mut warnings = Vec::new();

    if config.source_mode == crate::models::SourceMode::CloneRepo {
        emit(ProgressEvent {
            step: "clone".into(),
            percent: 10,
            level: "info".into(),
            message: format!("در حال دریافت مخزن از {}...", config.repo_url),
        });
        crate::updater::clone_repository(&config.repo_url, &config.project_path).await?;
    }

    if !compose_file(&config.project_path).is_file() {
        bail!(
            "فایل docker/docker-compose.yml در مسیر '{}' یافت نشد.",
            config.project_path
        );
    }

    emit(ProgressEvent {
        step: "uploads".into(),
        percent: 20,
        level: "info".into(),
        message: format!("در حال آماده‌سازی مسیر آپلود فایل‌ها: {}", config.uploads_host_path),
    });
    if let Err(err) = ensure_writable_dir(Path::new(&config.uploads_host_path)) {
        warnings.push(format!(
            "مسیر '{}' ممکن است نیاز به دسترسی مدیر داشته باشد: {}",
            config.uploads_host_path, err
        ));
    }

    let existing = list_containers(&config.project_path).await.unwrap_or_default();
    if existing.is_empty() {
        for (name, ip, port) in [
            ("Web UI", &config.web_ui_bind_ip, config.web_ui_port),
            ("Web API", &config.web_api_bind_ip, config.web_api_port),
            ("SQL Server", &config.sql_server_bind_ip, config.sql_server_port),
            ("Seq", &config.seq_bind_ip, config.seq_port),
        ] {
            if !is_port_available(ip, port) {
                warnings.push(format!(
                    "پورت {} برای سرویس {} روی {} ممکن است در حال استفاده باشد.",
                    port, name, ip
                ));
            }
        }
    }

    emit(ProgressEvent {
        step: "env".into(),
        percent: 30,
        level: "info".into(),
        message: "در حال تولید امن رمز SQL Server، کلید JWT و نوشتن docker/.env با مجوز محدود...".into(),
    });
    let (env, env_path, perms_note) = prepare_env_for_install(config)?;

    let https_enabled = !matches!(config.publish_mode, PublishMode::LanHttp);
    if https_enabled {
        let caddy_mode = match config.publish_mode {
            PublishMode::DomainLetsEncrypt => {
                CaddyMode::DomainLetsEncrypt(config.domain.clone().unwrap_or_default())
            }
            PublishMode::DomainAcmeSh => {
                CaddyMode::CustomCert(config.domain.clone().unwrap_or_default())
            }
            PublishMode::IpSelfSignedHttps => CaddyMode::IpInternalTls(config.lan_ip.clone()),
            PublishMode::LanHttp => unreachable!(),
        };
        write_caddyfile_for_config(&config.project_path, &caddy_mode)?;
        if config.publish_mode == PublishMode::IpSelfSignedHttps {
            warnings.push(
                "در حالت IP/Self-Signed، گواهی داخلی توسط Caddy صادر شده است. برای رفع هشدار مرورگر، گواهی ریشه را روی کلاینت‌ها نصب کنید."
                    .to_string(),
            );
        }
    }

    let used_fallback =
        pull_or_build_and_up_cancellable(&config.project_path, &env, https_enabled, &emit, cancel).await?;

    if is_cancelled(cancel) {
        bail!("عملیات توسط کاربر متوقف شد.");
    }

    emit(ProgressEvent {
        step: "healthcheck".into(),
        percent: 88,
        level: "info".into(),
        message: "در انتظار سالم شدن SQL Server و Web API...".into(),
    });

    let api_health_url = format!("http://127.0.0.1:{}/health", config.web_api_port);
    let api_health_ok =
        wait_for_health_cancellable(&api_health_url, Duration::from_secs(180), cancel).await;
    if is_cancelled(cancel) {
        bail!("عملیات توسط کاربر متوقف شد.");
    }
    if !api_health_ok {
        warnings.push(
            "سرویس Web API در بازه انتظار سالم نشد. لطفاً لاگ‌های سرویس‌ها را در داشبورد بررسی کنید."
                .to_string(),
        );
        if let Ok(api_logs) = fetch_service_logs(&config.project_path, "web-api", 40).await {
            for line in api_logs.lines().filter(|l| !l.trim().is_empty()) {
                emit(ProgressEvent {
                    step: "healthcheck".into(),
                    percent: 92,
                    level: "error".into(),
                    message: format!("web-api | {}", line.trim()),
                });
            }
        }
    }

    let containers = list_containers(&config.project_path).await.unwrap_or_default();
    let access_urls = build_access_urls(config);

    emit(ProgressEvent {
        step: "done".into(),
        percent: 100,
        level: if api_health_ok { "info".into() } else { "warning".into() },
        message: if api_health_ok {
            "نصب با موفقیت تکمیل شد و همه سرویس‌ها آماده هستند.".into()
        } else {
            "نصب به پایان رسید اما برخی سرویس‌ها هنوز آماده نیستند.".into()
        },
    });

    Ok(InstallReport {
        success: api_health_ok,
        credentials: CredentialsSummary {
            access_urls,
            api_health_url,
            seq_url: format!("http://127.0.0.1:{}", config.seq_port),
            database_name: config.sql_server_database.clone(),
            sql_user: env.get("SQL_SERVER_USER").unwrap_or("sa").to_string(),
            sql_password: env
                .get("SQL_SERVER_PASSWORD")
                .unwrap_or("")
                .to_string(),
            jwt_secret_set: env
                .get("JWT_SECRET")
                .map(|s| !s.is_empty())
                .unwrap_or(false),
            jwt_issuer: env.get("JWT_ISSUER").unwrap_or("vohumanah-api").to_string(),
            jwt_audience: env.get("JWT_AUDIENCE").unwrap_or("vohumanah-ui").to_string(),
            admin_username: "admin".to_string(),
            admin_default_password: "1234".to_string(),
            admin_must_change_password: true,
            uploads_host_path: config.uploads_host_path.clone(),
            backup_volume_name: config.backup_volume_name.clone(),
            env_path,
            env_permissions_note: perms_note,
            used_local_build_fallback: used_fallback,
        },
        containers,
        api_health_ok,
        warnings,
    })
}

fn build_access_urls(config: &InstallConfig) -> Vec<String> {
    let mut urls = Vec::new();
    match config.publish_mode {
        PublishMode::DomainLetsEncrypt | PublishMode::DomainAcmeSh => {
            if let Some(d) = &config.domain {
                urls.push(format!("https://{}", d.trim()));
                urls.push(format!("http://{} (redirect)", d.trim()));
            }
        }
        PublishMode::IpSelfSignedHttps => {
            urls.push(format!("https://{}", config.lan_ip));
            urls.push("https://localhost".to_string());
        }
        PublishMode::LanHttp => {
            urls.push(format!("http://{}:{}", config.lan_ip, config.web_ui_port));
            urls.push(format!("http://localhost:{}", config.web_ui_port));
        }
    }
    urls
}

pub async fn wait_for_health(url: &str, timeout: Duration) -> bool {
    wait_for_health_cancellable(url, timeout, None).await
}

pub async fn wait_for_health_cancellable(
    url: &str,
    timeout: Duration,
    cancel: Option<&AtomicBool>,
) -> bool {
    let start = std::time::Instant::now();
    while start.elapsed() < timeout {
        if is_cancelled(cancel) {
            return false;
        }
        let report = check_api_health(url).await;
        if report.reachable && report.status_code == Some(200) {
            return true;
        }
        for _ in 0..6 {
            if is_cancelled(cancel) {
                return false;
            }
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
    }
    false
}

pub async fn check_api_health(url: &str) -> ApiHealthReport {
    let client = match reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            return ApiHealthReport {
                url: url.to_string(),
                reachable: false,
                status_code: None,
                overall_status: "Error".into(),
                raw_body: e.to_string(),
            }
        }
    };

    match client.get(url).send().await {
        Ok(resp) => {
            let code = resp.status().as_u16();
            let body = resp.text().await.unwrap_or_default();
            let overall = serde_json::from_str::<serde_json::Value>(&body)
                .ok()
                .and_then(|v| v.get("status").and_then(|s| s.as_str()).map(String::from))
                .unwrap_or_else(|| if code == 200 { "Healthy".into() } else { format!("HTTP {}", code) });
            ApiHealthReport {
                url: url.to_string(),
                reachable: true,
                status_code: Some(code),
                overall_status: overall,
                raw_body: body,
            }
        }
        Err(e) => ApiHealthReport {
            url: url.to_string(),
            reachable: false,
            status_code: None,
            overall_status: "Unreachable".into(),
            raw_body: e.to_string(),
        },
    }
}

pub fn read_project_name(project_path: &str) -> String {
    EnvFile::load(&env_file_path(project_path))
        .ok()
        .and_then(|e| e.get("COMPOSE_PROJECT_NAME").map(String::from))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "vohu-manah".to_string())
}

pub async fn list_containers(project_path: &str) -> Result<Vec<ContainerStatus>> {
    let project = read_project_name(project_path);
    let out = docker_async_command()
        .args([
            "ps",
            "-a",
            "--filter",
            &format!("label=com.docker.compose.project={}", project),
            "--format",
            "{{json .}}",
        ])
        .output()
        .await?;

    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        bail!("خطا در اجرای docker ps: {}", stderr.trim());
    }

    let text = String::from_utf8_lossy(&out.stdout);
    let mut list = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(trimmed) {
            let status_str = v.get("Status").and_then(|x| x.as_str()).unwrap_or("").to_string();
            let health = if status_str.contains("(healthy)") {
                "healthy".to_string()
            } else if status_str.contains("(unhealthy)") {
                "unhealthy".to_string()
            } else if status_str.contains("health: starting") {
                "starting".to_string()
            } else {
                "unknown".to_string()
            };
            let labels = v.get("Labels").and_then(|x| x.as_str()).unwrap_or("");
            let service = labels
                .split(',')
                .find_map(|kv| kv.strip_prefix("com.docker.compose.service="))
                .unwrap_or("")
                .to_string();

            list.push(ContainerStatus {
                name: v.get("Names").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                service,
                state: v.get("State").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                status: status_str,
                health,
                image: v.get("Image").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                ports: v.get("Ports").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            });
        }
    }
    Ok(list)
}

pub async fn get_container_stats(container_names: &[String]) -> Result<Vec<ContainerStats>> {
    if container_names.is_empty() {
        return Ok(Vec::new());
    }
    let mut cmd = docker_async_command();
    cmd.args(["stats", "--no-stream", "--format", "{{json .}}"]);
    for n in container_names {
        cmd.arg(n);
    }
    let out = cmd.output().await?;
    if !out.status.success() {
        return Ok(Vec::new());
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut list = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(trimmed) {
            list.push(ContainerStats {
                name: v.get("Name").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                cpu_percent: v.get("CPUPerc").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                mem_usage: v.get("MemUsage").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                mem_percent: v.get("MemPerc").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                net_io: v.get("NetIO").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                block_io: v.get("BlockIO").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                pids: v.get("PIDs").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            });
        }
    }
    Ok(list)
}

pub async fn get_volume_usages(project_path: &str) -> Vec<VolumeUsage> {
    let project = read_project_name(project_path);
    let Ok(out) = docker_async_command()
        .args(["system", "df", "-v", "--format", "{{json .}}"])
        .output()
        .await
    else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut result = Vec::new();
    if let Ok(root) = serde_json::from_str::<serde_json::Value>(text.trim()) {
        if let Some(vols) = root.get("Volumes").and_then(|v| v.as_array()) {
            for v in vols {
                let name = v.get("Name").and_then(|x| x.as_str()).unwrap_or("");
                if name.starts_with(&project)
                    || name.contains("sql-server-data")
                    || name.contains("backup-data")
                    || name.contains("caddy-")
                {
                    result.push(VolumeUsage {
                        name: name.to_string(),
                        driver: v.get("Driver").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                        size: v.get("Size").and_then(|x| x.as_str()).unwrap_or("0B").to_string(),
                        mountpoint: v.get("Mountpoint").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                        links: v.get("Links").and_then(|x| x.as_str()).unwrap_or("0").to_string(),
                    });
                }
            }
        }
    }
    result
}

pub async fn get_monitor_snapshot(project_path: &str) -> Result<MonitorSnapshot> {
    let env = EnvFile::load_or_example(&env_file_path(project_path), &env_example_path(project_path))?;
    let api_port = env.get("WEB_API_HTTP_PORT").unwrap_or("5000");
    let uploads_path = env
        .get("UPLOADS_HOST_PATH")
        .map(String::from)
        .unwrap_or_else(crate::system::default_uploads_path);

    let containers = list_containers(project_path).await?;
    let names: Vec<String> = containers
        .iter()
        .filter(|c| c.state == "running")
        .map(|c| c.name.clone())
        .collect();
    let stats = get_container_stats(&names).await.unwrap_or_default();
    let volumes = get_volume_usages(project_path).await;
    let api_health = check_api_health(&format!("http://127.0.0.1:{}/health", api_port)).await;
    let uploads_size_mb = directory_size_mb(Path::new(&uploads_path));

    Ok(MonitorSnapshot {
        timestamp: Utc::now().to_rfc3339(),
        containers,
        stats,
        volumes,
        api_health,
        uploads_host_path: uploads_path,
        uploads_size_mb,
    })
}

pub async fn compose_action(project_path: &str, action: &str) -> Result<String> {
    let env = EnvFile::load_or_example(&env_file_path(project_path), &env_example_path(project_path)).ok();
    let https_active = env
        .as_ref()
        .and_then(|e| e.get("COOKIE_SECURE"))
        .map(|v| v == "1")
        .unwrap_or(false);
    let mut cmd = build_compose_command(project_path, env.as_ref(), https_active);
    match action {
        "start" => cmd.args(["start"]),
        "stop" => cmd.args(["stop"]),
        "restart" => cmd.args(["restart"]),
        "up" => cmd.args(["up", "-d"]),
        "down" => cmd.args(["down"]),
        _ => bail!("عملیات نامعتبر: {}", action),
    };
    let out = cmd.output().await?;
    if !out.status.success() {
        bail!(
            "عملیات {} ناموفق بود: {}",
            action,
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(format!("عملیات '{}' با موفقیت انجام شد.", action))
}

pub async fn fetch_service_logs(project_path: &str, service: &str, tail: usize) -> Result<String> {
    let env = EnvFile::load_or_example(&env_file_path(project_path), &env_example_path(project_path)).ok();
    let https_active = env
        .as_ref()
        .and_then(|e| e.get("COOKIE_SECURE"))
        .map(|v| v == "1")
        .unwrap_or(false);
    let mut cmd = build_compose_command(project_path, env.as_ref(), https_active);
    cmd.args(["logs", "--no-color", "--tail", &tail.to_string()]);
    if !service.trim().is_empty() && service != "all" {
        cmd.arg(service.trim());
    }
    let out = cmd.output().await?;
    let mut combined = String::from_utf8_lossy(&out.stdout).to_string();
    let err = String::from_utf8_lossy(&out.stderr);
    if !err.trim().is_empty() {
        combined.push_str("\n");
        combined.push_str(&err);
    }
    Ok(combined)
}

pub fn load_stored_env_view(project_path: &str) -> Result<StoredEnvView> {
    let path = env_file_path(project_path);
    let env = EnvFile::load_or_example(&path, &env_example_path(project_path))?;
    let restricted = check_file_permissions_restricted(&path);
    let permissions_note = if !path.is_file() {
        "فایل .env هنوز ایجاد نشده است (مقادیر از .env.example خوانده شدند).".to_string()
    } else if restricted {
        "دسترسی فایل .env محدود و ایمن است.".to_string()
    } else {
        "هشدار: دسترسی فایل .env ممکن است بیش از حد باز باشد (باید 0600 باشد).".to_string()
    };
    Ok(StoredEnvView {
        path: path.to_string_lossy().to_string(),
        entries: env.values,
        permissions_note,
    })
}

pub fn export_credentials_report(report: &CredentialsSummary, target_path: &Path) -> Result<String> {
    let mut text = String::new();
    text.push_str("VohuManah Installation Report\n");
    text.push_str("==============================\n");
    text.push_str(&format!("Generated (UTC): {}\n\n", Utc::now().to_rfc3339()));
    text.push_str("Access URLs:\n");
    for u in &report.access_urls {
        text.push_str(&format!("  - {}\n", u));
    }
    text.push_str(&format!("API Health URL : {}\n", report.api_health_url));
    text.push_str(&format!("Seq Logs URL   : {}\n\n", report.seq_url));
    text.push_str(&format!("Database       : {}\n", report.database_name));
    text.push_str(&format!("SQL User       : {}\n", report.sql_user));
    text.push_str(&format!("SQL Password   : {}\n", report.sql_password));
    text.push_str(&format!(
        "JWT Configured : {} (Issuer={}, Audience={})\n\n",
        report.jwt_secret_set, report.jwt_issuer, report.jwt_audience
    ));
    text.push_str(&format!("Admin Username : {}\n", report.admin_username));
    text.push_str(&format!("Admin Password : {} (forced change on first login)\n\n", report.admin_default_password));
    text.push_str(&format!("Uploads Folder : {}\n", report.uploads_host_path));
    text.push_str(&format!("Backup Volume  : {}\n", report.backup_volume_name));
    text.push_str(&format!("Env File       : {}\n", report.env_path));
    if let Some(parent) = target_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(target_path, text)?;
    crate::secrets::restrict_file_permissions(target_path)
}

fn is_safe_uploads_cleanup_target(path: &Path) -> bool {
    if !path.exists() || !path.is_dir() {
        return false;
    }
    let normalized = path.to_string_lossy().replace('\\', "/");
    let trimmed = normalized.trim_end_matches('/');
    if trimmed.is_empty() || trimmed.len() <= 3 {
        return false;
    }
    if matches!(
        trimmed,
        "/home" | "/root" | "/usr" | "/var" | "/etc" | "/opt" | "/Users" | "C:/Users" | "C:/Windows"
    ) {
        return false;
    }
    true
}

pub async fn cleanup_for_fresh_install<F>(
    project_path: &str,
    options: &CleanupOptions,
    emit: F,
) -> Result<CleanupResult>
where
    F: Fn(ProgressEvent),
{
    let mut actions = Vec::new();
    let mut warnings = Vec::new();
    let env_path = env_file_path(project_path);
    let mut env = EnvFile::load_or_example(&env_path, &env_example_path(project_path)).ok();
    if let Some(e) = env.as_mut() {
        e.set_if_empty("SQL_SERVER_PASSWORD", "cleanup-placeholder");
        e.set_if_empty("JWT_SECRET", "cleanup-placeholder");
    }
    let uploads_path = env
        .as_ref()
        .and_then(|e| e.get("UPLOADS_HOST_PATH"))
        .map(String::from)
        .unwrap_or_else(crate::system::default_uploads_path);
    let project_name = env
        .as_ref()
        .and_then(|e| e.get("COMPOSE_PROJECT_NAME"))
        .filter(|s| !s.is_empty())
        .unwrap_or("vohu-manah")
        .to_string();

    emit(ProgressEvent {
        step: "cleanup-down".into(),
        percent: 20,
        level: "warning".into(),
        message: "در حال توقف و حذف کانتینرها و شبکه پروژه...".into(),
    });

    if compose_file(project_path).is_file() {
        let mut down_args = vec!["down", "--remove-orphans"];
        if options.remove_volumes {
            down_args.push("--volumes");
        }
        if options.remove_local_images {
            down_args.push("--rmi");
            down_args.push("local");
        }
        match run_compose_streaming(
            project_path,
            env.as_ref(),
            true,
            &down_args,
            &emit,
            "cleanup-down",
            45,
        )
        .await
        {
            Ok(()) => {
                actions.push("کانتینرها و شبکه پروژه حذف شدند.".to_string());
                if options.remove_volumes {
                    actions.push("حجم‌های ماندگار Docker (دیتابیس و بکاپ) حذف شدند.".to_string());
                }
                if options.remove_local_images {
                    actions.push("ایمیج‌های محلی برنامه حذف شدند.".to_string());
                }
            }
            Err(err) => {
                warnings.push(format!("خطا در docker compose down: {}", err));
                let ps = docker_async_command()
                    .args([
                        "ps",
                        "-aq",
                        "--filter",
                        &format!("label=com.docker.compose.project={}", project_name),
                    ])
                    .output()
                    .await;
                if let Ok(out) = ps {
                    let ids: Vec<String> = String::from_utf8_lossy(&out.stdout)
                        .lines()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(String::from)
                        .collect();
                    if !ids.is_empty() {
                        let mut rm = docker_async_command();
                        rm.arg("rm").arg("-f");
                        for id in &ids {
                            rm.arg(id);
                        }
                        let _ = rm.output().await;
                        actions.push(format!("{} کانتینر باقیمانده به اجبار حذف شد.", ids.len()));
                    }
                }
            }
        }
    } else {
        warnings.push("فایل docker/docker-compose.yml یافت نشد؛ تنها فایل‌های محلی انتخاب‌شده بررسی می‌شوند.".to_string());
    }

    if options.remove_uploads_data {
        emit(ProgressEvent {
            step: "cleanup-uploads".into(),
            percent: 65,
            level: "warning".into(),
            message: format!("در حال پاکسازی محتوای پوشه آپلودها: {}", uploads_path),
        });
        let p = Path::new(&uploads_path);
        if is_safe_uploads_cleanup_target(p) {
            match std::fs::read_dir(p) {
                Ok(entries) => {
                    for entry in entries.flatten() {
                        let ep = entry.path();
                        let res = if ep.is_dir() {
                            std::fs::remove_dir_all(&ep)
                        } else {
                            std::fs::remove_file(&ep)
                        };
                        if let Err(e) = res {
                            warnings.push(format!("حذف '{}' ناموفق بود: {}", ep.display(), e));
                        }
                    }
                    actions.push(format!("محتوای پوشه '{}' پاکسازی شد.", uploads_path));
                }
                Err(e) => warnings.push(format!("خطا در خواندن '{}': {}", uploads_path, e)),
            }
        } else {
            warnings.push(format!(
                "پاکسازی مسیر '{}' برای ایمنی رد شد یا پوشه وجود ندارد.",
                uploads_path
            ));
        }
    }

    if options.remove_caddy_certs {
        let certs = Path::new(project_path).join("docker").join("certs");
        if certs.is_dir() {
            if let Ok(entries) = std::fs::read_dir(&certs) {
                for entry in entries.flatten() {
                    let ep = entry.path();
                    if ep.file_name().and_then(|n| n.to_str()) == Some(".gitkeep") {
                        continue;
                    }
                    let _ = if ep.is_dir() {
                        std::fs::remove_dir_all(&ep)
                    } else {
                        std::fs::remove_file(&ep)
                    };
                }
                actions.push("گواهی‌های TLS داخل docker/certs پاکسازی شدند.".to_string());
            }
        }
    }

    if options.remove_env_file && env_path.is_file() {
        emit(ProgressEvent {
            step: "cleanup-env".into(),
            percent: 85,
            level: "warning".into(),
            message: "در حال حذف فایل docker/.env برای تولید رمزهای جدید در نصب بعدی...".into(),
        });
        match std::fs::remove_file(&env_path) {
            Ok(()) => actions.push("فایل docker/.env حذف شد.".to_string()),
            Err(e) => warnings.push(format!("حذف docker/.env ناموفق بود: {}", e)),
        }
    }

    emit(ProgressEvent {
        step: "cleanup-done".into(),
        percent: 100,
        level: "info".into(),
        message: "پاکسازی برای نصب تازه به پایان رسید.".into(),
    });

    Ok(CleanupResult {
        success: warnings.is_empty(),
        actions,
        warnings,
        message: "پاکسازی انجام شد. اکنون می‌توانید یک نصب تازه را آغاز کنید.".to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_aspnet_environment_casing() {
        assert_eq!(normalize_aspnet_environment("PRODUCTION"), "Production");
        assert_eq!(normalize_aspnet_environment("prod"), "Production");
        assert_eq!(normalize_aspnet_environment(""), "Production");
        assert_eq!(normalize_aspnet_environment("DEVELOPMENT"), "Development");
        assert_eq!(normalize_aspnet_environment("staging"), "Staging");
        assert_eq!(normalize_aspnet_environment("CustomEnv"), "CustomEnv");
    }
}
