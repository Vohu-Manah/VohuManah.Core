use crate::backup::run_backup;
use crate::docker::{env_file_path, pull_or_build_and_up, wait_for_health};
use crate::models::{ProgressEvent, UpdateApplyResult, UpdateCheckResult};
use crate::secrets::EnvFile;
use crate::tools::git_async_command;
use crate::DEFAULT_GITHUB_REPO_API;
use anyhow::{bail, Context, Result};
use std::path::Path;
use std::time::Duration;

pub async fn clone_repository(repo_url: &str, destination: &str) -> Result<()> {
    let dest = Path::new(destination);
    if dest.join("docker").join("docker-compose.yml").is_file() {
        return Ok(());
    }
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let out = git_async_command()
        .args(["clone", "--branch", "master", repo_url, destination])
        .output()
        .await
        .with_context(|| "اجرای git clone ناموفق بود.")?;
    if !out.status.success() {
        bail!(
            "دریافت مخزن ناموفق بود: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(())
}

async fn git_capture(project_path: &str, args: &[&str]) -> Option<String> {
    let out = git_async_command()
        .current_dir(project_path)
        .args(args)
        .output()
        .await
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

pub async fn check_for_updates(project_path: &str) -> Result<UpdateCheckResult> {
    let current_commit = git_capture(project_path, &["rev-parse", "--short", "HEAD"])
        .await
        .unwrap_or_else(|| "unknown".into());
    let current_tag = git_capture(project_path, &["describe", "--tags", "--exact-match"]).await;
    let current_ref = current_tag.clone().unwrap_or_else(|| format!("master@{}", current_commit));

    if let Ok(client) = reqwest::Client::builder()
        .user_agent("vohumanah-installer/1.0")
        .timeout(Duration::from_secs(8))
        .build()
    {
        if let Ok(resp) = client
            .get(format!("{}/releases/latest", DEFAULT_GITHUB_REPO_API))
            .send()
            .await
        {
            if resp.status().is_success() {
                if let Ok(json) = resp.json::<serde_json::Value>().await {
                    if let Some(tag) = json.get("tag_name").and_then(|v| v.as_str()) {
                        let notes = json
                            .get("body")
                            .and_then(|v| v.as_str())
                            .map(String::from);
                        let update_available = current_tag.as_deref() != Some(tag);
                        return Ok(UpdateCheckResult {
                            source: "github-release".into(),
                            current_ref,
                            latest_ref: tag.to_string(),
                            current_commit,
                            latest_commit: None,
                            update_available,
                            notes,
                        });
                    }
                }
            }
        }
    }

    if let Some(tags_out) = git_capture(project_path, &["ls-remote", "--tags", "--refs", "origin"]).await {
        let mut tags: Vec<String> = tags_out
            .lines()
            .filter_map(|line| line.split_whitespace().nth(1))
            .filter_map(|r| r.strip_prefix("refs/tags/"))
            .filter(|t| !t.starts_with("installer-"))
            .map(String::from)
            .collect();
        tags.sort();
        if let Some(latest_tag) = tags.pop() {
            let update_available = current_tag.as_deref() != Some(latest_tag.as_str());
            return Ok(UpdateCheckResult {
                source: "git-tag".into(),
                current_ref,
                latest_ref: latest_tag,
                current_commit,
                latest_commit: None,
                update_available,
                notes: None,
            });
        }
    }

    let remote_master = git_capture(project_path, &["ls-remote", "origin", "refs/heads/master"])
        .await
        .and_then(|line| line.split_whitespace().next().map(|h| h.chars().take(7).collect::<String>()));

    match remote_master {
        Some(latest_short) => {
            let full_current = git_capture(project_path, &["rev-parse", "HEAD"])
                .await
                .unwrap_or_default();
            let update_available = !full_current.starts_with(&latest_short) && current_commit != latest_short;
            Ok(UpdateCheckResult {
                source: "master-branch".into(),
                current_ref,
                latest_ref: format!("master@{}", latest_short),
                current_commit,
                latest_commit: Some(latest_short),
                update_available,
                notes: Some("هیچ Release/Tag در مخزن ثبت نشده است؛ بررسی بر اساس آخرین commit روی شاخه master انجام شد.".into()),
            })
        }
        None => bail!("امکان بررسی نسخه جدید از مخزن GitHub وجود ندارد. اتصال اینترنت یا تنظیمات پراکسی را بررسی کنید."),
    }
}

pub async fn apply_update<F>(
    project_path: &str,
    target_ref: Option<&str>,
    backup_before_update: bool,
    emit: F,
) -> Result<UpdateApplyResult>
where
    F: Fn(ProgressEvent),
{
    let previous_commit = git_capture(project_path, &["rev-parse", "--short", "HEAD"])
        .await
        .ok_or_else(|| anyhow::anyhow!("مسیر پروژه یک مخزن Git معتبر نیست."))?;

    let mut backup_path = None;
    if backup_before_update {
        emit(ProgressEvent {
            step: "update-backup".into(),
            percent: 12,
            level: "info".into(),
            message: "در حال تهیه بکاپ پیش از ارتقا...".into(),
        });
        let backup_dir = Path::new(project_path)
            .join("backups")
            .join("pre-update");
        match run_backup(
            project_path,
            &backup_dir.to_string_lossy(),
            false,
            None,
            |e| emit(e),
        )
        .await
        {
            Ok(res) => backup_path = Some(res.file_path),
            Err(err) => {
                emit(ProgressEvent {
                    step: "update-backup".into(),
                    percent: 18,
                    level: "warning".into(),
                    message: format!("تهیه بکاپ خودکار پیش از ارتقا ناموفق بود (ادامه با احتیاط): {}", err),
                });
            }
        }
    }

    emit(ProgressEvent {
        step: "update-git".into(),
        percent: 30,
        level: "info".into(),
        message: "در حال دریافت آخرین تغییرات از مخزن Git...".into(),
    });

    let fetch_out = git_async_command()
        .current_dir(project_path)
        .args(["fetch", "--tags", "origin"])
        .output()
        .await?;
    if !fetch_out.status.success() {
        bail!(
            "دریافت تغییرات Git ناموفق بود: {}",
            String::from_utf8_lossy(&fetch_out.stderr).trim()
        );
    }

    let checkout_res = if let Some(r) = target_ref.map(str::trim).filter(|s| !s.is_empty() && !s.starts_with("master@")) {
        git_async_command()
            .current_dir(project_path)
            .args(["checkout", r])
            .output()
            .await?
    } else {
        git_async_command()
            .current_dir(project_path)
            .args(["pull", "--ff-only", "origin", "master"])
            .output()
            .await?
    };

    if !checkout_res.status.success() {
        bail!(
            "به‌روزرسانی سورس ناموفق بود (ممکن است تغییرات محلی وجود داشته باشد): {}",
            String::from_utf8_lossy(&checkout_res.stderr).trim()
        );
    }

    let env = EnvFile::load(&env_file_path(project_path))?;
    let https_active = env.get("COOKIE_SECURE").map(|v| v == "1").unwrap_or(false);
    let api_port = env.get("WEB_API_HTTP_PORT").unwrap_or("5000");

    let used_fallback = pull_or_build_and_up(project_path, &env, https_active, &emit).await?;

    emit(ProgressEvent {
        step: "update-health".into(),
        percent: 88,
        level: "info".into(),
        message: "بررسی سلامت سرویس‌ها پس از ارتقا...".into(),
    });
    let health_ok = wait_for_health(
        &format!("http://127.0.0.1:{}/health", api_port),
        Duration::from_secs(150),
    )
    .await;

    let current_commit = git_capture(project_path, &["rev-parse", "--short", "HEAD"])
        .await
        .unwrap_or_else(|| previous_commit.clone());

    Ok(UpdateApplyResult {
        success: health_ok,
        previous_commit,
        current_commit,
        backup_path,
        used_local_build_fallback: used_fallback,
        health_ok,
        message: if health_ok {
            "ارتقا با موفقیت انجام شد و همه سرویس‌ها سالم هستند.".into()
        } else {
            "ارتقا انجام شد اما بررسی سلامت ناموفق بود. می‌توانید از دکمه Rollback به نسخه قبلی بازگردید.".into()
        },
    })
}

pub async fn rollback_to_commit<F>(
    project_path: &str,
    commit_or_tag: &str,
    emit: F,
) -> Result<String>
where
    F: Fn(ProgressEvent),
{
    let target = commit_or_tag.trim();
    if target.is_empty() {
        bail!("شناسه نسخه قبلی برای بازگشت (rollback) خالی است.");
    }

    emit(ProgressEvent {
        step: "rollback".into(),
        percent: 25,
        level: "warning".into(),
        message: format!("در حال بازگشت کد به {}...", target),
    });

    let out = git_async_command()
        .current_dir(project_path)
        .args(["checkout", target])
        .output()
        .await?;
    if !out.status.success() {
        bail!(
            "بازگشت به نسخه قبلی ناموفق بود: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }

    let env = EnvFile::load(&env_file_path(project_path))?;
    let https_active = env.get("COOKIE_SECURE").map(|v| v == "1").unwrap_or(false);
    let api_port = env.get("WEB_API_HTTP_PORT").unwrap_or("5000");
    let _ = pull_or_build_and_up(project_path, &env, https_active, &emit).await?;

    let ok = wait_for_health(
        &format!("http://127.0.0.1:{}/health", api_port),
        Duration::from_secs(150),
    )
    .await;
    if ok {
        Ok(format!("بازگشت به {} با موفقیت انجام شد و سرویس‌ها سالم هستند.", target))
    } else {
        bail!("کد به {} بازگشت اما سرویس Web API سالم نشد؛ لاگ‌ها را بررسی کنید.", target)
    }
}
