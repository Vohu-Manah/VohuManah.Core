use crate::models::ProgressEvent;
use crate::prereqs::find_acme_sh;
use crate::secrets::restrict_file_permissions;
use crate::system::validate_domain;
use crate::tls::{apply_tls_mode, certs_dir, CaddyMode};
use anyhow::{bail, Context, Result};
use tokio::process::Command;

pub async fn install_acme_sh<F>(email: &str, emit: F) -> Result<String>
where
    F: Fn(ProgressEvent),
{
    if let Some(existing) = find_acme_sh() {
        return Ok(existing.to_string_lossy().to_string());
    }
    let clean_email = email.trim();
    if clean_email.is_empty() || !clean_email.contains('@') {
        bail!("برای نصب و ثبت‌نام acme.sh، وارد کردن یک ایمیل معتبر الزامی است.");
    }

    emit(ProgressEvent {
        step: "acme-install".into(),
        percent: 20,
        level: "info".into(),
        message: "در حال دانلود و نصب acme.sh از https://get.acme.sh ...".into(),
    });

    let script = format!(
        "curl -fsSL https://get.acme.sh | sh -s email='{}'",
        clean_email.replace('\'', "")
    );
    let out = Command::new("sh")
        .args(["-c", &script])
        .output()
        .await
        .with_context(|| "اجرای نصب acme.sh ناموفق بود.")?;
    if !out.status.success() {
        bail!(
            "نصب acme.sh ناموفق بود:\n{}\n{}",
            String::from_utf8_lossy(&out.stderr).trim(),
            String::from_utf8_lossy(&out.stdout).trim()
        );
    }

    find_acme_sh()
        .map(|p| p.to_string_lossy().to_string())
        .ok_or_else(|| anyhow::anyhow!("پس از نصب، فایل اجرایی acme.sh یافت نشد."))
}

pub async fn issue_and_bind_letsencrypt_cert<F>(
    project_path: &str,
    domain: &str,
    email: &str,
    dns_provider: Option<&str>,
    emit: F,
) -> Result<String>
where
    F: Fn(ProgressEvent),
{
    if !cfg!(target_os = "linux") {
        bail!("مدیریت گواهی از طریق acme.sh تنها برای نسخه Linux VPS فعال است.");
    }
    let clean_domain = domain.trim();
    if !validate_domain(clean_domain) {
        bail!("نام دامنه معتبر نیست: {}", clean_domain);
    }

    let acme_bin = install_acme_sh(email, &emit).await?;

    emit(ProgressEvent {
        step: "acme-ca".into(),
        percent: 35,
        level: "info".into(),
        message: "تنظیم CA پیش‌فرض acme.sh روی Let's Encrypt...".into(),
    });
    let _ = Command::new(&acme_bin)
        .args(["--set-default-ca", "--server", "letsencrypt"])
        .output()
        .await;

    let target_dir = certs_dir(project_path);
    std::fs::create_dir_all(&target_dir)?;
    let fullchain = target_dir.join("fullchain.pem");
    let privkey = target_dir.join("privkey.pem");

    if dns_provider.map(|s| s.trim().is_empty()).unwrap_or(true) {
        emit(ProgressEvent {
            step: "acme-stop-caddy".into(),
            percent: 45,
            level: "info".into(),
            message: "توقف موقت Caddy برای آزادسازی پورت 80 جهت اعتبارسنجی HTTP-01...".into(),
        });
        let _ = crate::docker::run_compose_streaming(
            project_path,
            None,
            true,
            &["stop", "caddy"],
            &emit,
            "acme-stop-caddy",
            48,
        )
        .await;
    }

    emit(ProgressEvent {
        step: "acme-issue".into(),
        percent: 60,
        level: "info".into(),
        message: format!("در حال صدور گواهی Let's Encrypt برای {} با acme.sh...", clean_domain),
    });

    let mut issue_cmd = Command::new(&acme_bin);
    issue_cmd.arg("--issue").arg("-d").arg(clean_domain);
    if let Some(dns) = dns_provider.map(str::trim).filter(|s| !s.is_empty()) {
        issue_cmd.arg("--dns").arg(dns);
    } else {
        issue_cmd.arg("--standalone");
    }

    let issue_out = issue_cmd
        .output()
        .await
        .with_context(|| "اجرای acme.sh --issue ناموفق بود.")?;
    if !issue_out.status.success() {
        let stderr = String::from_utf8_lossy(&issue_out.stderr);
        let stdout = String::from_utf8_lossy(&issue_out.stdout);
        if issue_out.status.code() != Some(2) {
            bail!(
                "صدور گواهی با acme.sh ناموفق بود:\n{}\n{}",
                stderr.trim(),
                stdout.trim()
            );
        }
    }

    emit(ProgressEvent {
        step: "acme-install-cert".into(),
        percent: 78,
        level: "info".into(),
        message: "در حال نصب گواهی و کلید خصوصی در docker/certs/ با مجوز محدود...".into(),
    });

    let reload_cmd = format!(
        "docker exec vohumanah-caddy caddy reload --config /etc/caddy/Caddyfile || true"
    );
    let inst_out = Command::new(&acme_bin)
        .args([
            "--install-cert",
            "-d",
            clean_domain,
            "--key-file",
            &privkey.to_string_lossy(),
            "--fullchain-file",
            &fullchain.to_string_lossy(),
            "--reloadcmd",
            &reload_cmd,
        ])
        .output()
        .await
        .with_context(|| "اجرای acme.sh --install-cert ناموفق بود.")?;

    if !inst_out.status.success() {
        bail!(
            "نصب فایل‌های گواهی ناموفق بود:\n{}\n{}",
            String::from_utf8_lossy(&inst_out.stderr).trim(),
            String::from_utf8_lossy(&inst_out.stdout).trim()
        );
    }

    let _ = restrict_file_permissions(&privkey);
    let _ = restrict_file_permissions(&fullchain);

    apply_tls_mode(
        project_path,
        CaddyMode::CustomCert(clean_domain.to_string()),
        emit,
    )
    .await?;

    Ok(format!(
        "گواهی Let's Encrypt برای '{}' با موفقیت توسط acme.sh صادر و روی Caddy فعال شد (تمدید خودکار توسط cron تنظیم شد).",
        clean_domain
    ))
}

pub async fn renew_acme_certs() -> Result<String> {
    let acme_bin = find_acme_sh()
        .ok_or_else(|| anyhow::anyhow!("acme.sh روی این سیستم نصب نیست."))?;
    let out = Command::new(acme_bin)
        .args(["--cron", "--home"])
        .arg(
            std::env::var("HOME")
                .map(|h| format!("{}/.acme.sh", h))
                .unwrap_or_else(|_| "/root/.acme.sh".to_string()),
        )
        .output()
        .await?;
    let combined = format!(
        "{}\n{}",
        String::from_utf8_lossy(&out.stdout).trim(),
        String::from_utf8_lossy(&out.stderr).trim()
    );
    if !out.status.success() {
        bail!("تمدید گواهی‌ها ناموفق بود:\n{}", combined);
    }
    Ok(combined)
}
