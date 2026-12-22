use crate::models::{NetworkInterfaceInfo, SystemInfo};
use std::net::{IpAddr, SocketAddr, TcpListener};
use std::path::Path;
use std::process::Command;
use sysinfo::{Disks, System};

pub fn default_uploads_path() -> String {
    if cfg!(windows) {
        "C:/web-app/data".to_string()
    } else {
        "/web-app/data".to_string()
    }
}

pub fn detect_system_info() -> SystemInfo {
    let os = std::env::consts::OS.to_string();
    let arch = std::env::consts::ARCH.to_string();
    let os_version = System::long_os_version().unwrap_or_else(|| os.clone());

    let linux_distro = if cfg!(target_os = "linux") {
        read_linux_distro_id()
    } else {
        None
    };

    let is_apple_silicon = os == "macos" && arch == "aarch64";
    let rosetta_detected = if is_apple_silicon {
        Some(check_rosetta_installed())
    } else {
        None
    };

    let is_headless_linux = cfg!(target_os = "linux")
        && std::env::var_os("DISPLAY").is_none()
        && std::env::var_os("WAYLAND_DISPLAY").is_none();

    let mut sys = System::new_all();
    sys.refresh_memory();
    let total_memory_mb = sys.total_memory() / (1024 * 1024);

    let disks = Disks::new_with_refreshed_list();
    let available_disk_gb = disks
        .iter()
        .map(|d| d.available_space())
        .max()
        .unwrap_or(0)
        / (1024 * 1024 * 1024);

    let interfaces = list_network_interfaces();
    let recommended_lan_ip = interfaces
        .iter()
        .find(|i| i.is_ipv4 && !i.is_loopback && is_private_lan_ip(&i.ip))
        .or_else(|| interfaces.iter().find(|i| i.is_ipv4 && !i.is_loopback))
        .map(|i| i.ip.clone())
        .unwrap_or_else(|| "127.0.0.1".to_string());

    SystemInfo {
        os,
        os_version,
        arch,
        linux_distro,
        is_apple_silicon,
        rosetta_detected,
        is_headless_linux,
        total_memory_mb,
        available_disk_gb,
        default_uploads_path: default_uploads_path(),
        interfaces,
        recommended_lan_ip,
    }
}

pub fn list_network_interfaces() -> Vec<NetworkInterfaceInfo> {
    let Ok(ifaces) = if_addrs::get_if_addrs() else {
        return Vec::new();
    };

    let mut out: Vec<NetworkInterfaceInfo> = ifaces
        .into_iter()
        .map(|iface| {
            let ip = iface.ip();
            NetworkInterfaceInfo {
                name: iface.name,
                ip: ip.to_string(),
                is_ipv4: ip.is_ipv4(),
                is_loopback: ip.is_loopback(),
            }
        })
        .collect();

    out.sort_by(|a, b| {
        a.is_loopback
            .cmp(&b.is_loopback)
            .then_with(|| b.is_ipv4.cmp(&a.is_ipv4))
            .then_with(|| a.name.cmp(&b.name))
    });
    out
}

fn is_private_lan_ip(ip_str: &str) -> bool {
    let Ok(IpAddr::V4(v4)) = ip_str.parse::<IpAddr>() else {
        return false;
    };
    let octets = v4.octets();
    (octets[0] == 192 && octets[1] == 168)
        || (octets[0] == 10)
        || (octets[0] == 172 && (16..=31).contains(&octets[1]))
}

pub fn read_linux_distro_id() -> Option<String> {
    let content = std::fs::read_to_string("/etc/os-release").ok()?;
    for line in content.lines() {
        if let Some(rest) = line.strip_prefix("ID=") {
            return Some(rest.trim_matches('"').to_lowercase());
        }
    }
    None
}

fn check_rosetta_installed() -> bool {
    if Path::new("/Library/Apple/usr/libexec/oah/libRosettaRuntime").exists() {
        return true;
    }
    Command::new("/usr/bin/pgrep")
        .args(["oahd"])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

pub fn is_port_available(bind_ip: &str, port: u16) -> bool {
    let ip: IpAddr = match bind_ip.parse() {
        Ok(addr) => addr,
        Err(_) => return false,
    };
    let addr = SocketAddr::new(ip, port);
    TcpListener::bind(addr).is_ok()
}

pub fn validate_ip_or_empty(value: &str) -> bool {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return true;
    }
    trimmed.parse::<IpAddr>().is_ok()
}

pub fn validate_domain(domain: &str) -> bool {
    let d = domain.trim();
    if d.is_empty() || d.len() > 253 || !d.contains('.') {
        return false;
    }
    d.split('.').all(|label| {
        !label.is_empty()
            && label.len() <= 63
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-')
    })
}

pub fn validate_database_name(name: &str) -> bool {
    let n = name.trim();
    !n.is_empty()
        && n.len() <= 128
        && n.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

pub fn ensure_writable_dir(path: &Path) -> Result<(), String> {
    std::fs::create_dir_all(path)
        .map_err(|e| format!("ایجاد پوشه '{}' ناموفق بود: {}", path.display(), e))?;
    let probe = path.join(".vohumanah-write-test");
    std::fs::write(&probe, b"ok")
        .map_err(|e| format!("پوشه '{}' قابل نوشتن نیست: {}", path.display(), e))?;
    let _ = std::fs::remove_file(&probe);
    Ok(())
}

pub fn directory_size_mb(path: &Path) -> f64 {
    if !path.exists() {
        return 0.0;
    }
    let bytes: u64 = walkdir::WalkDir::new(path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter_map(|e| e.metadata().ok())
        .filter(|m| m.is_file())
        .map(|m| m.len())
        .sum();
    (bytes as f64) / (1024.0 * 1024.0)
}

pub fn detect_project_root(hint: Option<&str>) -> Option<String> {
    let mut candidates = Vec::new();
    if let Some(h) = hint {
        if !h.trim().is_empty() {
            candidates.push(std::path::PathBuf::from(h.trim()));
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.clone());
        if let Some(p) = cwd.parent() {
            candidates.push(p.to_path_buf());
            if let Some(gp) = p.parent() {
                candidates.push(gp.to_path_buf());
            }
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        for anc in exe.ancestors().take(6) {
            candidates.push(anc.to_path_buf());
            candidates.push(anc.join("VohuManah.Core"));
        }
    }

    for c in candidates {
        let compose = c.join("docker").join("docker-compose.yml");
        if compose.is_file() {
            return Some(c.to_string_lossy().to_string());
        }
        let nested = c.join("VohuManah.Core").join("docker").join("docker-compose.yml");
        if nested.is_file() {
            return Some(c.join("VohuManah.Core").to_string_lossy().to_string());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_domains_properly() {
        assert!(validate_domain("library.example.com"));
        assert!(validate_domain("sub.my-domain.ir"));
        assert!(!validate_domain("localhost"));
        assert!(!validate_domain("-bad.com"));
        assert!(!validate_domain("bad domain.com"));
    }

    #[test]
    fn validates_database_names() {
        assert!(validate_database_name("Library"));
        assert!(validate_database_name("Library_Prod-1"));
        assert!(!validate_database_name("Library; DROP TABLE x;--"));
        assert!(!validate_database_name(""));
    }
}
