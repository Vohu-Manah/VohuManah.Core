use crate::docker::{docker_dir, env_file_path, list_containers, run_compose_streaming};
use crate::models::{DomainCheckReport, ProgressEvent, TlsCertStatus};
use crate::secrets::{check_file_permissions_restricted, restrict_file_permissions, EnvFile};
use crate::system::{all_local_ipv4s, validate_domain};
use crate::tools::docker_async_command;
use crate::{DOMAIN_PUBLISH_GUIDE_EN, DOMAIN_PUBLISH_WARNING_FA};
use anyhow::{bail, Result};
use chrono::{DateTime, Utc};
use rcgen::{
    BasicConstraints, CertificateParams, DistinguishedName, DnType, ExtendedKeyUsagePurpose, IsCa,
    KeyPair, KeyUsagePurpose, SanType,
};
use std::net::{IpAddr, SocketAddr, TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::time::Duration;
use x509_parser::prelude::FromDer;

#[derive(Debug, Clone)]
pub enum CaddyMode {
    DomainLetsEncrypt(String),
    IpInternalTls(String),
    CustomCert(String),
}

pub fn caddyfile_path(project_path: &str) -> PathBuf {
    docker_dir(project_path).join("caddy").join("Caddyfile")
}

pub fn certs_dir(project_path: &str) -> PathBuf {
    docker_dir(project_path).join("certs")
}

pub fn local_ca_cert_path(project_path: &str) -> PathBuf {
    certs_dir(project_path).join("local-ca.crt")
}

pub fn local_ca_key_path(project_path: &str) -> PathBuf {
    certs_dir(project_path).join("local-ca.key")
}

pub fn ensure_local_ca_and_ip_cert(
    project_path: &str,
    selected_ip: &str,
) -> Result<(PathBuf, PathBuf, PathBuf)> {
    let dir = certs_dir(project_path);
    std::fs::create_dir_all(&dir)?;

    let ca_cert_path = local_ca_cert_path(project_path);
    let ca_key_path = local_ca_key_path(project_path);
    let fullchain_path = dir.join("fullchain.pem");
    let privkey_path = dir.join("privkey.pem");

    let mut ca_params = CertificateParams::default();
    let mut ca_dn = DistinguishedName::new();
    ca_dn.push(DnType::CommonName, "VohuManah Local Root CA");
    ca_dn.push(DnType::OrganizationName, "VohuManah");
    ca_params.distinguished_name = ca_dn;
    ca_params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    ca_params.key_usages = vec![
        KeyUsagePurpose::KeyCertSign,
        KeyUsagePurpose::CrlSign,
        KeyUsagePurpose::DigitalSignature,
    ];
    ca_params.not_before = rcgen::date_time_ymd(2024, 1, 1);
    ca_params.not_after = rcgen::date_time_ymd(2035, 12, 31);

    let (ca_cert, ca_key, ca_pem) = if ca_cert_path.is_file() && ca_key_path.is_file() {
        let existing_key_pem = std::fs::read_to_string(&ca_key_path)?;
        let existing_cert_pem = std::fs::read_to_string(&ca_cert_path)?;
        let existing_key = KeyPair::from_pem(&existing_key_pem)?;
        let params = CertificateParams::from_ca_cert_pem(&existing_cert_pem)?;
        let cert = params.self_signed(&existing_key)?;
        (cert, existing_key, existing_cert_pem)
    } else {
        let key = KeyPair::generate()?;
        let cert = ca_params.self_signed(&key)?;
        let cert_pem = cert.pem();
        std::fs::write(&ca_cert_path, &cert_pem)?;
        std::fs::write(&ca_key_path, key.serialize_pem())?;
        let _ = restrict_file_permissions(&ca_key_path);
        (cert, key, cert_pem)
    };

    let mut sans = vec![
        SanType::DnsName("localhost".try_into()?),
        SanType::IpAddress("::1".parse::<IpAddr>()?),
    ];
    let mut ip_strings = all_local_ipv4s();
    let trimmed_sel = selected_ip.trim();
    if !trimmed_sel.is_empty() && trimmed_sel != "localhost" {
        if let Ok(ip) = trimmed_sel.parse::<IpAddr>() {
            if !ip_strings.contains(&ip.to_string()) {
                ip_strings.push(ip.to_string());
            }
        }
    }
    for s in ip_strings {
        if let Ok(ip) = s.parse::<IpAddr>() {
            sans.push(SanType::IpAddress(ip));
        }
    }

    let mut leaf_params = CertificateParams::default();
    let mut leaf_dn = DistinguishedName::new();
    leaf_dn.push(
        DnType::CommonName,
        if trimmed_sel.is_empty() {
            "localhost"
        } else {
            trimmed_sel
        },
    );
    leaf_dn.push(DnType::OrganizationName, "VohuManah");
    leaf_params.distinguished_name = leaf_dn;
    leaf_params.subject_alt_names = sans;
    leaf_params.key_usages = vec![
        KeyUsagePurpose::DigitalSignature,
        KeyUsagePurpose::KeyEncipherment,
    ];
    leaf_params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];
    leaf_params.not_before = rcgen::date_time_ymd(2024, 1, 1);
    leaf_params.not_after = rcgen::date_time_ymd(2028, 12, 31);

    let leaf_key = KeyPair::generate()?;
    let leaf_cert = leaf_params.signed_by(&leaf_key, &ca_cert, &ca_key)?;
    let fullchain = format!("{}{}", leaf_cert.pem(), ca_pem);

    std::fs::write(&fullchain_path, fullchain)?;
    std::fs::write(&privkey_path, leaf_key.serialize_pem())?;
    let _ = restrict_file_permissions(&privkey_path);

    Ok((ca_cert_path, fullchain_path, privkey_path))
}

pub fn write_caddyfile_for_config(project_path: &str, mode: &CaddyMode) -> Result<PathBuf> {
    let path = caddyfile_path(project_path);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::create_dir_all(certs_dir(project_path))?;

    let content = match mode {
        CaddyMode::DomainLetsEncrypt(domain) => {
            let d = domain.trim();
            if !validate_domain(d) {
                bail!("نام دامنه معتبر نیست: {}", d);
            }
            format!("{d} {{\n\tencode zstd gzip\n\treverse_proxy web-ui:5002\n}}\n")
        }
        CaddyMode::IpInternalTls(ip) => {
            ensure_local_ca_and_ip_cert(project_path, ip)?;
            ":443 {\n\ttls /certs/fullchain.pem /certs/privkey.pem\n\tencode zstd gzip\n\treverse_proxy web-ui:5002\n}\n:80 {\n\tredir https://{host}{uri} permanent\n}\n".to_string()
        }
        CaddyMode::CustomCert(domain) => {
            let d = domain.trim();
            if !validate_domain(d) {
                bail!("نام دامنه معتبر نیست: {}", d);
            }
            format!(
                "{d} {{\n\ttls /certs/fullchain.pem /certs/privkey.pem\n\tencode zstd gzip\n\treverse_proxy web-ui:5002\n}}\n:80 {{\n\tredir https://{{host}}{{uri}} permanent\n}}\n"
            )
        }
    };

    std::fs::write(&path, content)?;
    Ok(path)
}

pub async fn apply_tls_mode<F>(
    project_path: &str,
    mode: CaddyMode,
    emit: F,
) -> Result<String>
where
    F: Fn(ProgressEvent),
{
    let env_path = env_file_path(project_path);
    let mut env = EnvFile::load(&env_path)?;
    write_caddyfile_for_config(project_path, &mode)?;
    env.set("COOKIE_SECURE", "1");
    env.save_restricted(&env_path)?;

    emit(ProgressEvent {
        step: "tls-apply".into(),
        percent: 45,
        level: "info".into(),
        message: "در حال راه‌اندازی سرویس Caddy با پیکربندی HTTPS...".into(),
    });

    run_compose_streaming(
        project_path,
        Some(&env),
        true,
        &["up", "-d", "--force-recreate", "caddy", "web-api"],
        &emit,
        "tls-apply",
        85,
    )
    .await?;

    emit(ProgressEvent {
        step: "tls-done".into(),
        percent: 100,
        level: "info".into(),
        message: "پیکربندی HTTPS اعمال شد و کوکی‌های امن (COOKIE_SECURE=1) فعال گردیدند.".into(),
    });
    Ok("HTTPS با موفقیت فعال شد.".to_string())
}

pub async fn disable_tls_lan_http<F>(project_path: &str, emit: F) -> Result<String>
where
    F: Fn(ProgressEvent),
{
    let env_path = env_file_path(project_path);
    let mut env = EnvFile::load(&env_path)?;
    env.set("COOKIE_SECURE", "0");
    env.save_restricted(&env_path)?;

    let _ = run_compose_streaming(
        project_path,
        Some(&env),
        true,
        &["stop", "caddy"],
        &emit,
        "tls-disable",
        50,
    )
    .await;
    run_compose_streaming(
        project_path,
        Some(&env),
        false,
        &["up", "-d", "web-api"],
        &emit,
        "tls-disable",
        90,
    )
    .await?;
    Ok("حالت HTTP داخل شبکه فعال شد (Caddy متوقف شد).".to_string())
}

pub async fn check_domain_readiness(domain: &str) -> DomainCheckReport {
    let d = domain.trim().to_string();
    let resolved_ips: Vec<String> = format!("{}:443", d)
        .to_socket_addrs()
        .map(|iter| {
            let mut ips: Vec<String> = iter.map(|sa| sa.ip().to_string()).collect();
            ips.sort();
            ips.dedup();
            ips
        })
        .unwrap_or_default();
    let dns_ok = !resolved_ips.is_empty();

    let port_80_open_local = probe_tcp("127.0.0.1:80");
    let port_443_open_local = probe_tcp("127.0.0.1:443");

    let (https_reachable, https_status_code) = if dns_ok {
        match reqwest::Client::builder()
            .timeout(Duration::from_secs(6))
            .build()
        {
            Ok(client) => match client.get(format!("https://{}/health", d)).send().await {
                Ok(resp) => (true, Some(resp.status().as_u16())),
                Err(_) => (false, None),
            },
            Err(_) => (false, None),
        }
    } else {
        (false, None)
    };

    DomainCheckReport {
        domain: d,
        resolved_ips,
        dns_ok,
        port_80_open_local,
        port_443_open_local,
        https_reachable,
        https_status_code,
        warning_fa: DOMAIN_PUBLISH_WARNING_FA.to_string(),
        guide_en: DOMAIN_PUBLISH_GUIDE_EN.to_string(),
    }
}

fn probe_tcp(addr: &str) -> bool {
    let Ok(sa) = addr.parse::<SocketAddr>() else {
        return false;
    };
    TcpStream::connect_timeout(&sa, Duration::from_secs(2)).is_ok()
}

pub async fn inspect_tls_status(project_path: &str) -> TlsCertStatus {
    let cpath = caddyfile_path(project_path);
    let has_local_ca = local_ca_cert_path(project_path).is_file();
    let configured_mode = std::fs::read_to_string(&cpath)
        .ok()
        .map(|content| {
            if has_local_ca && content.contains(":443") && content.contains("/certs/fullchain.pem")
            {
                "Self-Signed (Local CA)"
            } else if content.contains("/certs/fullchain.pem") {
                "acme.sh / Custom"
            } else if content.contains("tls internal") {
                "Self-Signed (Internal CA)"
            } else if content.contains("reverse_proxy") && !content.trim_start().starts_with(":80") {
                "Domain (Let's Encrypt)"
            } else {
                "HTTP Only / Default"
            }
            .to_string()
        })
        .unwrap_or_else(|| "Not Configured".to_string());

    let caddy_running = list_containers(project_path)
        .await
        .ok()
        .map(|cs| cs.iter().any(|c| c.service == "caddy" && c.state == "running"))
        .unwrap_or(false);

    let custom_cert = certs_dir(project_path).join("fullchain.pem");
    let custom_key = certs_dir(project_path).join("privkey.pem");
    if custom_cert.is_file() {
        let mut status = parse_pem_cert_info(&custom_cert, configured_mode, caddy_running);
        status.key_permissions_ok = check_file_permissions_restricted(&custom_key);
        return status;
    }

    let env = EnvFile::load(&env_file_path(project_path)).ok();
    let caddy_name = env
        .as_ref()
        .and_then(|e| e.get("CADDY_CONTAINER_NAME"))
        .unwrap_or("vohumanah-caddy")
        .to_string();
    if caddy_running {
        let tmp_crt = std::env::temp_dir().join("vohumanah-caddy-root.crt");
        if let Ok(out) = docker_async_command()
            .args([
                "cp",
                &format!("{}:/data/caddy/pki/authorities/local/root.crt", caddy_name),
                &tmp_crt.to_string_lossy(),
            ])
            .output()
            .await
        {
            if out.status.success() && tmp_crt.is_file() {
                let mut status = parse_pem_cert_info(&tmp_crt, configured_mode, caddy_running);
                status.cert_path = Some("caddy:/data/caddy/pki/authorities/local/root.crt".into());
                let _ = std::fs::remove_file(&tmp_crt);
                return status;
            }
        }
    }

    TlsCertStatus {
        configured_mode,
        cert_path: None,
        subject: None,
        issuer: None,
        not_after: None,
        days_remaining: None,
        renewal_warning: false,
        key_permissions_ok: true,
        caddy_running,
    }
}

pub fn parse_pem_cert_info(
    path: &Path,
    configured_mode: String,
    caddy_running: bool,
) -> TlsCertStatus {
    let raw = match std::fs::read(path) {
        Ok(b) => b,
        Err(_) => {
            return TlsCertStatus {
                configured_mode,
                cert_path: Some(path.to_string_lossy().to_string()),
                subject: None,
                issuer: None,
                not_after: None,
                days_remaining: None,
                renewal_warning: false,
                key_permissions_ok: true,
                caddy_running,
            }
        }
    };
    let parsed_pem = pem::parse(&raw).ok();
    let parsed = parsed_pem
        .as_ref()
        .and_then(|p| x509_parser::certificate::X509Certificate::from_der(p.contents()).ok())
        .map(|(_, cert)| cert);

    if let Some(cert) = parsed {
        let not_after_ts = cert.validity().not_after.timestamp();
        let not_after_dt = DateTime::<Utc>::from_timestamp(not_after_ts, 0);
        let days_remaining = not_after_dt.map(|dt| (dt - Utc::now()).num_days());
        let renewal_warning = days_remaining.map(|d| d <= 30).unwrap_or(false);
        return TlsCertStatus {
            configured_mode,
            cert_path: Some(path.to_string_lossy().to_string()),
            subject: Some(cert.subject().to_string()),
            issuer: Some(cert.issuer().to_string()),
            not_after: not_after_dt.map(|d| d.format("%Y-%m-%d").to_string()),
            days_remaining,
            renewal_warning,
            key_permissions_ok: true,
            caddy_running,
        };
    }

    TlsCertStatus {
        configured_mode,
        cert_path: Some(path.to_string_lossy().to_string()),
        subject: None,
        issuer: None,
        not_after: None,
        days_remaining: None,
        renewal_warning: false,
        key_permissions_ok: true,
        caddy_running,
    }
}

pub async fn export_caddy_root_ca(project_path: &str, dest_path: &str) -> Result<String> {
    let ca_file = local_ca_cert_path(project_path);
    if ca_file.is_file() {
        std::fs::copy(&ca_file, dest_path)?;
        return Ok(format!(
            "گواهی ریشه محلی (VohuManah Local Root CA) در '{}' ذخیره شد.",
            dest_path
        ));
    }

    let env = EnvFile::load(&env_file_path(project_path)).ok();
    let caddy_name = env
        .as_ref()
        .and_then(|e| e.get("CADDY_CONTAINER_NAME"))
        .unwrap_or("vohumanah-caddy")
        .to_string();
    let out = docker_async_command()
        .args([
            "cp",
            &format!("{}:/data/caddy/pki/authorities/local/root.crt", caddy_name),
            dest_path,
        ])
        .output()
        .await?;
    if !out.status.success() {
        bail!(
            "دریافت گواهی ریشه ناموفق بود: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(format!("گواهی ریشه در '{}' ذخیره شد.", dest_path))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_local_ca_and_ip_san_cert() {
        let tmp = std::env::temp_dir().join(format!(
            "vohumanah-tls-test-{}",
            Utc::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        let (ca, fullchain, key) =
            ensure_local_ca_and_ip_cert(&tmp.to_string_lossy(), "192.168.1.50").unwrap();
        assert!(ca.is_file());
        assert!(fullchain.is_file());
        assert!(key.is_file());
        let status = parse_pem_cert_info(&fullchain, "Self-Signed (Local CA)".into(), true);
        assert!(status.not_after.is_some());
        assert!(status.days_remaining.unwrap_or(0) > 100);
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
