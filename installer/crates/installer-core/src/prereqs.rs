use crate::models::{PrereqStatus, ProgressEvent};
use crate::system::read_linux_distro_id;
use crate::tools::{
    brew_command, command_with_enriched_path, docker_command, find_binary_in_system, home_dir,
    is_executable_file, resolve_brew_binary, resolve_docker_binary, resolve_git_binary,
    resolve_winget_binary, run_capture, winget_command,
};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

fn check_docker_daemon_running(docker_bin: &Path) -> (bool, Option<String>, Option<String>) {
    match command_with_enriched_path(docker_bin)
        .args(["info", "--format", "{{.ServerVersion}}"])
        .output()
    {
        Ok(out) if out.status.success() => (true, None, None),
        Ok(out) => {
            let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
            let lower = stderr.to_lowercase();
            let perm = if lower.contains("permission denied") {
                Some(
                    "دسترسی به Docker socket محدود است. کاربر را به گروه docker اضافه کنید یا با دسترسی مدیر اجرا نمایید."
                        .to_string(),
                )
            } else {
                None
            };
            let raw_err = if stderr.is_empty() {
                None
            } else {
                Some(stderr)
            };
            (false, perm, raw_err)
        }
        Err(e) => (false, None, Some(e.to_string())),
    }
}

fn check_rosetta() -> bool {
    if Path::new("/Library/Apple/usr/libexec/oah/libRosettaRuntime").exists() {
        return true;
    }
    Command::new("/usr/bin/pgrep")
        .args(["oahd"])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

pub fn check_prerequisites() -> PrereqStatus {
    let docker_bin = resolve_docker_binary();
    let docker_version = docker_bin
        .as_deref()
        .and_then(|bin| run_capture(bin, &["--version"]));
    let docker_installed = docker_version.is_some();
    let docker_binary = docker_bin
        .as_ref()
        .map(|p| p.to_string_lossy().to_string());

    let (docker_running, permission_issue, daemon_error) = match docker_bin.as_deref() {
        Some(bin) if docker_installed => check_docker_daemon_running(bin),
        _ => (false, None, None),
    };

    let compose_version = match docker_bin.as_deref() {
        Some(bin) if docker_installed => run_capture(bin, &["compose", "version", "--short"])
            .or_else(|| run_capture(bin, &["compose", "version"])),
        _ => None,
    };
    let compose_v2_installed = compose_version.is_some();

    let git_bin = resolve_git_binary();
    let git_version = git_bin
        .as_deref()
        .and_then(|bin| run_capture(bin, &["--version"]));
    let git_installed = git_version.is_some();
    let git_binary = git_bin.as_ref().map(|p| p.to_string_lossy().to_string());

    let acme_path = find_acme_sh();
    let acme_sh_installed = acme_path.is_some();

    let is_apple_silicon = std::env::consts::OS == "macos" && std::env::consts::ARCH == "aarch64";
    let rosetta_installed = if is_apple_silicon {
        Some(check_rosetta())
    } else {
        None
    };

    let (can_auto_install_docker, docker_install_hint) = build_docker_hint();
    let (can_auto_install_compose, compose_install_hint) = build_compose_hint();
    let (can_auto_install_git, git_install_hint) = build_git_hint();

    PrereqStatus {
        docker_installed,
        docker_binary,
        docker_version,
        docker_running,
        daemon_error,
        compose_v2_installed,
        compose_version,
        git_installed,
        git_binary,
        git_version,
        acme_sh_installed,
        acme_sh_path: acme_path.map(|p| p.to_string_lossy().to_string()),
        is_apple_silicon,
        rosetta_installed,
        can_auto_install_docker,
        docker_install_hint,
        docker_download_url: "https://www.docker.com/products/docker-desktop/".to_string(),
        can_auto_install_compose,
        compose_install_hint,
        can_auto_install_git,
        git_install_hint,
        git_download_url: "https://git-scm.com/downloads".to_string(),
        permission_issue,
    }
}

pub fn find_acme_sh() -> Option<PathBuf> {
    if let Some(p) = find_binary_in_system("acme.sh") {
        return Some(p);
    }
    if let Some(home) = home_dir() {
        let p = home.join(".acme.sh").join("acme.sh");
        if is_executable_file(&p) {
            return Some(p);
        }
    }
    let root_p = PathBuf::from("/root/.acme.sh/acme.sh");
    if is_executable_file(&root_p) {
        return Some(root_p);
    }
    None
}

fn is_supported_linux_distro(distro: &str) -> bool {
    matches!(
        distro,
        "ubuntu"
            | "debian"
            | "linuxmint"
            | "pop"
            | "fedora"
            | "centos"
            | "rhel"
            | "rocky"
            | "almalinux"
            | "arch"
            | "manjaro"
            | "alpine"
    )
}

fn build_docker_hint() -> (bool, String) {
    if cfg!(target_os = "windows") {
        let has_winget = resolve_winget_binary().is_some();
        (
            has_winget,
            if has_winget {
                "امکان دانلود، نصب و اجرای خودکار Docker Desktop از طریق winget (نیازمند WSL2 و دسترسی مدیر) وجود دارد.".to_string()
            } else {
                "لطفاً Docker Desktop for Windows را از https://www.docker.com/products/docker-desktop/ نصب و اجرا کنید.".to_string()
            },
        )
    } else if cfg!(target_os = "macos") {
        let has_brew = resolve_brew_binary().is_some();
        (
            has_brew,
            if has_brew {
                "امکان نصب و اجرای خودکار Docker Desktop از طریق Homebrew وجود دارد.".to_string()
            } else {
                "لطفاً Docker Desktop for Mac را نصب کنید. در Apple Silicon گزینه Rosetta emulation را فعال نمایید.".to_string()
            },
        )
    } else {
        let distro = read_linux_distro_id().unwrap_or_default();
        (
            is_supported_linux_distro(&distro),
            format!(
                "توزیع شناسایی‌شده: {}. امکان نصب و اجرای Docker Engine + Compose v2 وجود دارد.",
                if distro.is_empty() { "linux" } else { &distro }
            ),
        )
    }
}

fn build_compose_hint() -> (bool, String) {
    if cfg!(target_os = "windows") || cfg!(target_os = "macos") {
        let (ok, _) = build_docker_hint();
        (
            ok,
            "Docker Compose v2 همراه با Docker Desktop نصب می‌شود.".to_string(),
        )
    } else {
        let distro = read_linux_distro_id().unwrap_or_default();
        (
            is_supported_linux_distro(&distro),
            "پلاگین Docker Compose v2 روی توزیع لینوکس نصب می‌شود.".to_string(),
        )
    }
}

fn build_git_hint() -> (bool, String) {
    if cfg!(target_os = "windows") {
        let has_winget = resolve_winget_binary().is_some();
        (
            has_winget,
            if has_winget {
                "امکان دانلود و نصب خودکار Git از طریق winget وجود دارد.".to_string()
            } else {
                "لطفاً Git را از https://git-scm.com/downloads نصب کنید.".to_string()
            },
        )
    } else if cfg!(target_os = "macos") {
        (
            true,
            "نصب Git از طریق Homebrew یا Xcode Command Line Tools.".to_string(),
        )
    } else {
        let distro = read_linux_distro_id().unwrap_or_default();
        (
            is_supported_linux_distro(&distro),
            "نصب خودکار بسته git با مدیر بسته توزیع.".to_string(),
        )
    }
}

fn run_linux_privileged(script: &str) -> Result<(), String> {
    let is_root = {
        #[cfg(unix)]
        {
            unsafe { libc::geteuid() == 0 }
        }
        #[cfg(not(unix))]
        {
            false
        }
    };

    let has_gui = std::env::var_os("DISPLAY").is_some()
        || std::env::var_os("WAYLAND_DISPLAY").is_some();
    let (cmd, args): (&str, Vec<&str>) = if is_root {
        ("sh", vec!["-c", script])
    } else if find_binary_in_system("pkexec").is_some() && has_gui {
        ("pkexec", vec!["sh", "-c", script])
    } else {
        ("sudo", vec!["sh", "-c", script])
    };

    let out = Command::new(cmd)
        .args(&args)
        .output()
        .map_err(|e| format!("اجرای {} ناموفق بود: {}", cmd, e))?;

    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(format!("اجرای دستور با خطا مواجه شد: {}", err.trim()));
    }
    Ok(())
}

pub fn auto_install_docker<F>(emit: F) -> Result<String, String>
where
    F: Fn(ProgressEvent),
{
    install_and_launch_prereq("docker", emit)
}

pub fn install_and_launch_prereq<F>(target: &str, emit: F) -> Result<String, String>
where
    F: Fn(ProgressEvent),
{
    match target {
        "docker" => {
            if resolve_docker_binary().is_none() {
                install_docker_binary(&emit)?;
            }
            launch_docker(&emit)
        }
        "docker-launch" => launch_docker(&emit),
        "compose" => install_compose(&emit),
        "git" => install_git(&emit),
        "rosetta" => install_rosetta(&emit),
        other => Err(format!("پیش‌نیاز نامعتبر: {}", other)),
    }
}

fn install_docker_binary<F>(emit: &F) -> Result<(), String>
where
    F: Fn(ProgressEvent),
{
    emit(ProgressEvent {
        step: "prereq-docker".into(),
        percent: 15,
        level: "info".into(),
        message: "در حال دانلود و نصب Docker...".into(),
    });

    if cfg!(target_os = "windows") {
        let out = winget_command()
            .args([
                "install",
                "--id",
                "Docker.DockerDesktop",
                "-e",
                "--accept-source-agreements",
                "--accept-package-agreements",
            ])
            .output()
            .map_err(|e| format!("اجرای winget ناموفق بود: {}", e))?;
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr);
            let stdout = String::from_utf8_lossy(&out.stdout);
            return Err(format!(
                "نصب Docker Desktop ناموفق بود: {} {}",
                err.trim(),
                stdout.trim()
            ));
        }
    } else if cfg!(target_os = "macos") {
        let out = brew_command()
            .args(["install", "--cask", "docker"])
            .output()
            .map_err(|e| format!("اجرای brew ناموفق بود: {}", e))?;
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr);
            return Err(format!("نصب Docker Desktop ناموفق بود: {}", err.trim()));
        }
    } else {
        let distro = read_linux_distro_id().unwrap_or_default();
        let script = match distro.as_str() {
            "ubuntu" | "debian" | "linuxmint" | "pop" => {
                "apt-get update && (apt-get install -y docker.io docker-compose-v2 || apt-get install -y docker.io docker-compose-plugin) && systemctl enable --now docker || true"
            }
            "fedora" | "centos" | "rhel" | "rocky" | "almalinux" => {
                "dnf install -y docker docker-compose-plugin && systemctl enable --now docker"
            }
            "arch" | "manjaro" => {
                "pacman -Sy --noconfirm docker docker-compose && systemctl enable --now docker"
            }
            "alpine" => {
                "apk add --no-cache docker docker-cli-compose && (rc-update add docker default || true) && (service docker start || true)"
            }
            _ => {
                return Err(
                    "برای این توزیع لینوکس نصب خودکار پشتیبانی نمی‌شود؛ لطفاً از https://docs.docker.com/engine/install/ استفاده کنید."
                        .into(),
                )
            }
        };
        run_linux_privileged(script)?;
    }

    emit(ProgressEvent {
        step: "prereq-docker".into(),
        percent: 55,
        level: "info".into(),
        message: "نصب Docker تکمیل شد؛ در حال اجرای سرویس Docker...".into(),
    });
    Ok(())
}

fn find_windows_docker_desktop() -> Option<PathBuf> {
    let mut candidates = vec![PathBuf::from(
        r"C:\Program Files\Docker\Docker\Docker Desktop.exe",
    )];
    if let Ok(local_app) = std::env::var("LOCALAPPDATA") {
        candidates.push(
            PathBuf::from(local_app)
                .join("Programs")
                .join("DockerDesktop")
                .join("Docker Desktop.exe"),
        );
    }
    if let Ok(prog_w64) = std::env::var("ProgramFiles") {
        candidates.push(
            PathBuf::from(prog_w64)
                .join("Docker")
                .join("Docker")
                .join("Docker Desktop.exe"),
        );
    }
    candidates.into_iter().find(|p| p.is_file())
}

pub fn launch_docker<F>(emit: &F) -> Result<String, String>
where
    F: Fn(ProgressEvent),
{
    if let Some(bin) = resolve_docker_binary() {
        let (already_running, _, _) = check_docker_daemon_running(&bin);
        if already_running {
            emit(ProgressEvent {
                step: "prereq-docker".into(),
                percent: 100,
                level: "info".into(),
                message: "Docker از قبل فعال و آماده است.".into(),
            });
            return Ok("Docker فعال است.".into());
        }
    }

    emit(ProgressEvent {
        step: "prereq-docker".into(),
        percent: 65,
        level: "info".into(),
        message: "در حال راه‌اندازی Docker...".into(),
    });

    if cfg!(target_os = "windows") {
        if let Some(exe) = find_windows_docker_desktop() {
            Command::new(&exe)
                .spawn()
                .map_err(|e| format!("اجرای Docker Desktop ناموفق بود: {}", e))?;
        } else {
            let _ = docker_command().args(["desktop", "start"]).spawn();
        }
    } else if cfg!(target_os = "macos") {
        let out = Command::new("open")
            .args(["-a", "Docker"])
            .output()
            .map_err(|e| format!("اجرای Docker Desktop روی macOS ناموفق بود: {}", e))?;
        if !out.status.success() {
            return Err("برنامه Docker Desktop در Applications یافت نشد.".into());
        }
    } else {
        run_linux_privileged("systemctl enable --now docker || service docker start")?;
    }

    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(45) {
        if let Some(bin) = resolve_docker_binary() {
            let (ok, perm, _) = check_docker_daemon_running(&bin);
            if ok {
                emit(ProgressEvent {
                    step: "prereq-docker".into(),
                    percent: 100,
                    level: "info".into(),
                    message: "Docker با موفقیت راه‌اندازی شد و آماده است.".into(),
                });
                return Ok("Docker راه‌اندازی شد و آماده است.".into());
            }
            if let Some(p) = perm {
                return Err(p);
            }
        }
        std::thread::sleep(Duration::from_secs(2));
    }

    Ok("Docker اجرا شد اما هنوز در حال آماده‌سازی است؛ چند لحظه صبر کنید و «بررسی مجدد» را بزنید (در ویندوز ممکن است نیاز به ری‌استارت پس از نصب باشد).".into())
}

fn install_compose<F>(emit: &F) -> Result<String, String>
where
    F: Fn(ProgressEvent),
{
    if cfg!(target_os = "windows") || cfg!(target_os = "macos") {
        if resolve_docker_binary().is_none() {
            install_docker_binary(emit)?;
        }
        return launch_docker(emit);
    }

    emit(ProgressEvent {
        step: "prereq-compose".into(),
        percent: 25,
        level: "info".into(),
        message: "در حال نصب پلاگین Docker Compose v2...".into(),
    });
    let distro = read_linux_distro_id().unwrap_or_default();
    let script = match distro.as_str() {
        "ubuntu" | "debian" | "linuxmint" | "pop" => {
            "apt-get update && (apt-get install -y docker-compose-v2 || apt-get install -y docker-compose-plugin)"
        }
        "fedora" | "centos" | "rhel" | "rocky" | "almalinux" => {
            "dnf install -y docker-compose-plugin"
        }
        "arch" | "manjaro" => "pacman -Sy --noconfirm docker-compose",
        "alpine" => "apk add --no-cache docker-cli-compose",
        _ => return Err("نصب خودکار Compose v2 روی این توزیع پشتیبانی نمی‌شود.".into()),
    };
    run_linux_privileged(script)?;
    emit(ProgressEvent {
        step: "prereq-compose".into(),
        percent: 100,
        level: "info".into(),
        message: "Docker Compose v2 با موفقیت نصب شد.".into(),
    });
    Ok("Docker Compose v2 نصب شد.".into())
}

fn install_git<F>(emit: &F) -> Result<String, String>
where
    F: Fn(ProgressEvent),
{
    emit(ProgressEvent {
        step: "prereq-git".into(),
        percent: 25,
        level: "info".into(),
        message: "در حال دانلود و نصب Git...".into(),
    });

    if cfg!(target_os = "windows") {
        let out = winget_command()
            .args([
                "install",
                "--id",
                "Git.Git",
                "-e",
                "--accept-source-agreements",
                "--accept-package-agreements",
            ])
            .output()
            .map_err(|e| format!("اجرای winget ناموفق بود: {}", e))?;
        if !out.status.success() {
            return Err(format!(
                "نصب Git ناموفق بود: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
    } else if cfg!(target_os = "macos") {
        if resolve_brew_binary().is_some() {
            let out = brew_command()
                .args(["install", "git"])
                .output()
                .map_err(|e| format!("اجرای brew ناموفق بود: {}", e))?;
            if !out.status.success() {
                return Err(format!(
                    "نصب Git ناموفق بود: {}",
                    String::from_utf8_lossy(&out.stderr).trim()
                ));
            }
        } else {
            Command::new("xcode-select")
                .args(["--install"])
                .spawn()
                .map_err(|e| format!("اجرای xcode-select ناموفق بود: {}", e))?;
            return Ok("پنجره نصب Xcode Command Line Tools (شامل Git) باز شد.".into());
        }
    } else {
        let distro = read_linux_distro_id().unwrap_or_default();
        let script = match distro.as_str() {
            "ubuntu" | "debian" | "linuxmint" | "pop" => "apt-get update && apt-get install -y git",
            "fedora" | "centos" | "rhel" | "rocky" | "almalinux" => "dnf install -y git",
            "arch" | "manjaro" => "pacman -Sy --noconfirm git",
            "alpine" => "apk add --no-cache git",
            _ => return Err("نصب خودکار Git روی این توزیع پشتیبانی نمی‌شود.".into()),
        };
        run_linux_privileged(script)?;
    }

    emit(ProgressEvent {
        step: "prereq-git".into(),
        percent: 100,
        level: "info".into(),
        message: "Git با موفقیت نصب شد.".into(),
    });
    Ok("Git با موفقیت نصب شد. در صورت شناسایی نشدن، برنامه را دوباره باز کنید.".into())
}

fn install_rosetta<F>(emit: &F) -> Result<String, String>
where
    F: Fn(ProgressEvent),
{
    if !cfg!(target_os = "macos") {
        return Err("Rosetta 2 فقط روی macOS Apple Silicon کاربرد دارد.".into());
    }
    emit(ProgressEvent {
        step: "prereq-rosetta".into(),
        percent: 30,
        level: "info".into(),
        message: "در حال نصب Rosetta 2...".into(),
    });
    let out = Command::new("softwareupdate")
        .args(["--install-rosetta", "--agree-to-license"])
        .output()
        .map_err(|e| format!("اجرای softwareupdate ناموفق بود: {}", e))?;
    if !out.status.success() {
        return Err(format!(
            "نصب Rosetta 2 ناموفق بود: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    emit(ProgressEvent {
        step: "prereq-rosetta".into(),
        percent: 100,
        level: "info".into(),
        message: "Rosetta 2 با موفقیت نصب شد.".into(),
    });
    Ok("Rosetta 2 نصب شد. در Docker Desktop گزینه Use Rosetta emulation را فعال کنید.".into())
}
