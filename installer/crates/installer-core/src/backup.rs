use crate::docker::env_file_path;
use crate::models::{BackupResult, ProgressEvent};
use crate::secrets::{decrypt_bytes, encrypt_bytes, is_encrypted_backup, restrict_file_permissions, EnvFile};
use crate::tools::docker_async_command;
use anyhow::{bail, Context, Result};
use chrono::Utc;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use std::path::{Path, PathBuf};

pub async fn run_backup<F>(
    project_path: &str,
    destination_dir: &str,
    full_backup: bool,
    passphrase: Option<&str>,
    emit: F,
) -> Result<BackupResult>
where
    F: Fn(ProgressEvent),
{
    let env_path = env_file_path(project_path);
    let env = EnvFile::load(&env_path)
        .with_context(|| "فایل docker/.env یافت نشد. ابتدا برنامه را نصب کنید.")?;

    let sql_container = env
        .get("SQL_SERVER_CONTAINER_NAME")
        .unwrap_or("sql-server")
        .to_string();
    let sql_user = env.get("SQL_SERVER_USER").unwrap_or("sa").to_string();
    let sql_password = env
        .get("SQL_SERVER_PASSWORD")
        .filter(|s| !s.is_empty())
        .ok_or_else(|| anyhow::anyhow!("رمز SQL_SERVER_PASSWORD در .env خالی است."))?
        .to_string();
    let backup_folder = env
        .get("SQL_BACKUP_FOLDER")
        .unwrap_or("/var/opt/mssql/backups")
        .to_string();
    let uploads_host_path = env
        .get("UPLOADS_HOST_PATH")
        .map(String::from)
        .unwrap_or_else(crate::system::default_uploads_path);

    let dest = PathBuf::from(destination_dir.trim());
    std::fs::create_dir_all(&dest)?;

    let ts = Utc::now().format("%Y%m%d_%H%M%S");
    let bak_name = format!("vohumanah_{}.bak", ts);
    let container_bak_path = format!("{}/{}", backup_folder.trim_end_matches('/'), bak_name);
    let local_bak_path = dest.join(&bak_name);

    emit(ProgressEvent {
        step: "backup-db".into(),
        percent: 20,
        level: "info".into(),
        message: "در حال اجرای stored procedure بکاپ (dbo.usp_BackupDatabase)...".into(),
    });

    let db_name = env.get("SQL_SERVER_DATABASE").unwrap_or("Library");
    let tsql = format!(
        "USE [{}]; EXEC dbo.usp_BackupDatabase @BackupPath=N'{}'",
        db_name.replace(']', "]]"),
        container_bak_path.replace('\'', "''")
    );
    let out = docker_async_command()
        .env("SQLCMDPASSWORD", &sql_password)
        .args([
            "exec",
            "-e",
            "SQLCMDPASSWORD",
            &sql_container,
            "/opt/mssql-tools18/bin/sqlcmd",
            "-S",
            "127.0.0.1",
            "-U",
            &sql_user,
            "-C",
            "-b",
            "-Q",
            &tsql,
        ])
        .output()
        .await
        .with_context(|| "اجرای sqlcmd برای بکاپ ناموفق بود.")?;

    if !out.status.success() {
        bail!(
            "بکاپ دیتابیس ناموفق بود: {}\n{}",
            String::from_utf8_lossy(&out.stderr).trim(),
            String::from_utf8_lossy(&out.stdout).trim()
        );
    }

    emit(ProgressEvent {
        step: "backup-copy".into(),
        percent: 55,
        level: "info".into(),
        message: format!("در حال کپی فایل {} به مسیر انتخابی...", bak_name),
    });

    let cp_out = docker_async_command()
        .args([
            "cp",
            &format!("{}:{}", sql_container, container_bak_path),
            &local_bak_path.to_string_lossy(),
        ])
        .output()
        .await?;
    if !cp_out.status.success() {
        bail!(
            "کپی فایل بکاپ از کانتینر ناموفق بود: {}",
            String::from_utf8_lossy(&cp_out.stderr).trim()
        );
    }

    let clean_pass = passphrase.map(str::trim).filter(|s| !s.is_empty());

    if !full_backup {
        let _ = restrict_file_permissions(&local_bak_path);
        let size = std::fs::metadata(&local_bak_path)?.len();
        emit(ProgressEvent {
            step: "backup-done".into(),
            percent: 100,
            level: "info".into(),
            message: "بکاپ دیتابیس با موفقیت ذخیره شد.".into(),
        });
        return Ok(BackupResult {
            file_path: local_bak_path.to_string_lossy().to_string(),
            size_bytes: size,
            includes_uploads: false,
            includes_env: false,
            encrypted: false,
            message: format!("فایل بکاپ در '{}' ذخیره شد.", local_bak_path.display()),
        });
    }

    emit(ProgressEvent {
        step: "backup-pack".into(),
        percent: 75,
        level: "info".into(),
        message: "در حال بسته‌بندی دیتابیس، فایل‌های آپلود و تنظیمات .env...".into(),
    });

    let mut tar_bytes = Vec::new();
    {
        let enc = GzEncoder::new(&mut tar_bytes, Compression::default());
        let mut tar_builder = tar::Builder::new(enc);
        tar_builder.append_path_with_name(&local_bak_path, "database.bak")?;
        tar_builder.append_path_with_name(&env_path, "env.backup")?;
        let uploads_dir = Path::new(&uploads_host_path);
        if uploads_dir.is_dir() {
            tar_builder.append_dir_all("uploads", uploads_dir)?;
        }
        let certs_dir = Path::new(project_path).join("docker").join("certs");
        if certs_dir.is_dir() {
            let _ = tar_builder.append_dir_all("certs", &certs_dir);
        }
        tar_builder.finish()?;
    }

    let _ = std::fs::remove_file(&local_bak_path);

    let (final_bytes, ext, encrypted) = if let Some(pass) = clean_pass {
        emit(ProgressEvent {
            step: "backup-encrypt".into(),
            percent: 90,
            level: "info".into(),
            message: "در حال رمزگذاری فایل بکاپ کامل با AES-256-GCM...".into(),
        });
        (encrypt_bytes(&tar_bytes, pass)?, "vhm-backup.enc", true)
    } else {
        (tar_bytes, "tar.gz", false)
    };

    let archive_path = dest.join(format!("vohumanah_full_{}.{}", ts, ext));
    std::fs::write(&archive_path, &final_bytes)?;
    let _ = restrict_file_permissions(&archive_path);
    let size = std::fs::metadata(&archive_path)?.len();

    emit(ProgressEvent {
        step: "backup-done".into(),
        percent: 100,
        level: "info".into(),
        message: "بکاپ کامل با موفقیت انجام شد.".into(),
    });

    Ok(BackupResult {
        file_path: archive_path.to_string_lossy().to_string(),
        size_bytes: size,
        includes_uploads: true,
        includes_env: true,
        encrypted,
        message: if encrypted {
            format!("بکاپ کامل رمزگذاری‌شده در '{}' ذخیره شد.", archive_path.display())
        } else {
            format!("بکاپ کامل در '{}' ذخیره شد (شامل اطلاعات حساس؛ با احتیاط نگهداری شود).", archive_path.display())
        },
    })
}

pub async fn restore_backup<F>(
    project_path: &str,
    backup_file: &str,
    passphrase: Option<&str>,
    restore_uploads: bool,
    emit: F,
) -> Result<String>
where
    F: Fn(ProgressEvent),
{
    let env = EnvFile::load(&env_file_path(project_path))
        .with_context(|| "فایل docker/.env یافت نشد.")?;
    let sql_container = env
        .get("SQL_SERVER_CONTAINER_NAME")
        .unwrap_or("sql-server")
        .to_string();
    let sql_user = env.get("SQL_SERVER_USER").unwrap_or("sa").to_string();
    let sql_password = env
        .get("SQL_SERVER_PASSWORD")
        .filter(|s| !s.is_empty())
        .ok_or_else(|| anyhow::anyhow!("رمز SQL_SERVER_PASSWORD در .env یافت نشد."))?
        .to_string();
    let db_name = env.get("SQL_SERVER_DATABASE").unwrap_or("Library").to_string();
    let backup_folder = env
        .get("SQL_BACKUP_FOLDER")
        .unwrap_or("/var/opt/mssql/backups")
        .to_string();
    let uploads_host_path = env
        .get("UPLOADS_HOST_PATH")
        .map(String::from)
        .unwrap_or_else(crate::system::default_uploads_path);

    let src = Path::new(backup_file);
    if !src.is_file() {
        bail!("فایل بکاپ '{}' یافت نشد.", backup_file);
    }

    let tmp_dir = std::env::temp_dir().join(format!("vohumanah-restore-{}", Utc::now().timestamp_millis()));
    std::fs::create_dir_all(&tmp_dir)?;

    let bak_to_restore: PathBuf;
    let is_bak_only = src
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("bak"))
        .unwrap_or(false);

    if is_bak_only {
        bak_to_restore = src.to_path_buf();
    } else {
        emit(ProgressEvent {
            step: "restore-unpack".into(),
            percent: 20,
            level: "info".into(),
            message: "در حال باز کردن آرشیو بکاپ کامل...".into(),
        });
        let raw = std::fs::read(src)?;
        let tar_gz = if is_encrypted_backup(&raw) {
            let pass = passphrase
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| anyhow::anyhow!("این فایل رمزگذاری شده است؛ رمز عبور را وارد کنید."))?;
            decrypt_bytes(&raw, pass)?
        } else {
            raw
        };
        let dec = GzDecoder::new(&tar_gz[..]);
        let mut archive = tar::Archive::new(dec);
        archive.unpack(&tmp_dir)?;
        bak_to_restore = tmp_dir.join("database.bak");
        if !bak_to_restore.is_file() {
            let _ = std::fs::remove_dir_all(&tmp_dir);
            bail!("فایل database.bak داخل آرشیو یافت نشد.");
        }
        if restore_uploads {
            let extracted_uploads = tmp_dir.join("uploads");
            if extracted_uploads.is_dir() {
                emit(ProgressEvent {
                    step: "restore-uploads".into(),
                    percent: 40,
                    level: "info".into(),
                    message: format!("در حال بازیابی فایل‌های آپلود در {}...", uploads_host_path),
                });
                copy_dir_recursive(&extracted_uploads, Path::new(&uploads_host_path))?;
            }
        }
    }

    let container_restore_path = format!(
        "{}/restore_{}.bak",
        backup_folder.trim_end_matches('/'),
        Utc::now().timestamp()
    );

    emit(ProgressEvent {
        step: "restore-copy".into(),
        percent: 55,
        level: "info".into(),
        message: "در حال انتقال فایل بکاپ به کانتینر SQL Server...".into(),
    });
    let cp_out = docker_async_command()
        .args([
            "cp",
            &bak_to_restore.to_string_lossy(),
            &format!("{}:{}", sql_container, container_restore_path),
        ])
        .output()
        .await?;
    if !cp_out.status.success() {
        let _ = std::fs::remove_dir_all(&tmp_dir);
        bail!(
            "انتقال فایل بکاپ به کانتینر ناموفق بود: {}",
            String::from_utf8_lossy(&cp_out.stderr).trim()
        );
    }

    emit(ProgressEvent {
        step: "restore-db".into(),
        percent: 75,
        level: "info".into(),
        message: format!("در حال بازگردانی دیتابیس '{}'...", db_name),
    });

    let safe_db = db_name.replace(']', "]]");
    let safe_path = container_restore_path.replace('\'', "''");
    let tsql = format!(
        "USE [master]; ALTER DATABASE [{db}] SET SINGLE_USER WITH ROLLBACK IMMEDIATE; RESTORE DATABASE [{db}] FROM DISK = N'{path}' WITH REPLACE; ALTER DATABASE [{db}] SET MULTI_USER;",
        db = safe_db,
        path = safe_path
    );
    let out = docker_async_command()
        .env("SQLCMDPASSWORD", &sql_password)
        .args([
            "exec",
            "-e",
            "SQLCMDPASSWORD",
            &sql_container,
            "/opt/mssql-tools18/bin/sqlcmd",
            "-S",
            "127.0.0.1",
            "-U",
            &sql_user,
            "-C",
            "-b",
            "-Q",
            &tsql,
        ])
        .output()
        .await?;

    let _ = docker_async_command()
        .args(["exec", &sql_container, "rm", "-f", &container_restore_path])
        .output()
        .await;
    let _ = std::fs::remove_dir_all(&tmp_dir);

    if !out.status.success() {
        bail!(
            "بازگردانی دیتابیس ناموفق بود: {}\n{}",
            String::from_utf8_lossy(&out.stderr).trim(),
            String::from_utf8_lossy(&out.stdout).trim()
        );
    }

    emit(ProgressEvent {
        step: "restore-done".into(),
        percent: 100,
        level: "info".into(),
        message: "بازگردانی با موفقیت انجام شد. ممکن است نیاز به ورود مجدد در برنامه وب باشد.".into(),
    });
    Ok("بازگردانی دیتابیس (و در صورت انتخاب، فایل‌های آپلود) با موفقیت انجام شد.".to_string())
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in walkdir::WalkDir::new(src) {
        let entry = entry?;
        let rel = entry.path().strip_prefix(src)?;
        let target = dst.join(rel);
        if entry.file_type().is_dir() {
            std::fs::create_dir_all(&target)?;
        } else {
            if let Some(p) = target.parent() {
                std::fs::create_dir_all(p)?;
            }
            std::fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}
