use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use anyhow::{bail, Context, Result};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use hmac::Hmac;
use pbkdf2::pbkdf2;
use rand::rngs::OsRng;
use rand::RngCore;
use sha2::Sha256;
use std::collections::BTreeMap;
use std::path::Path;
use zeroize::Zeroizing;

const BACKUP_MAGIC: &[u8; 8] = b"VHMBK1\0\0";
const PBKDF2_ITERS: u32 = 200_000;

pub fn generate_sql_password(len: usize) -> String {
    let effective_len = len.max(16);
    const UPPER: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ";
    const LOWER: &[u8] = b"abcdefghijkmnopqrstuvwxyz";
    const DIGITS: &[u8] = b"23456789";
    const SYMBOLS: &[u8] = b"!@_-";
    const ALL: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz23456789!@_-";

    let mut out = Vec::with_capacity(effective_len);
    out.push(pick(UPPER));
    out.push(pick(LOWER));
    out.push(pick(DIGITS));
    out.push(pick(SYMBOLS));
    while out.len() < effective_len {
        out.push(pick(ALL));
    }
    for i in (1..out.len()).rev() {
        let j = (next_u64() as usize) % (i + 1);
        out.swap(i, j);
    }
    String::from_utf8(out).expect("ASCII password")
}

pub fn generate_jwt_secret() -> String {
    let mut bytes = Zeroizing::new([0u8; 64]);
    OsRng.fill_bytes(&mut *bytes);
    URL_SAFE_NO_PAD.encode(&*bytes)
}

pub fn validate_sql_password(password: &str) -> Result<()> {
    if password.len() < 8 {
        bail!("رمز عبور SQL Server باید حداقل ۸ کاراکتر باشد.");
    }
    if password.chars().any(|c| {
        c.is_whitespace() || matches!(c, '$' | ';' | '\'' | '"' | '\\' | '#' | '`')
    }) {
        bail!(
            "رمز عبور SQL Server نباید شامل فاصله یا کاراکترهای $, ;, ', \", \\, #, ` باشد."
        );
    }
    let has_upper = password.chars().any(|c| c.is_ascii_uppercase());
    let has_lower = password.chars().any(|c| c.is_ascii_lowercase());
    let has_digit = password.chars().any(|c| c.is_ascii_digit());
    let has_sym = password.chars().any(|c| !c.is_ascii_alphanumeric());
    let classes = [has_upper, has_lower, has_digit, has_sym]
        .iter()
        .filter(|&&b| b)
        .count();
    if classes < 3 {
        bail!("رمز عبور SQL Server باید حداقل شامل ۳ گروه از حروف بزرگ، کوچک، اعداد و نمادها باشد.");
    }
    Ok(())
}

fn next_u64() -> u64 {
    let mut buf = [0u8; 8];
    OsRng.fill_bytes(&mut buf);
    u64::from_le_bytes(buf)
}

fn pick(alphabet: &[u8]) -> u8 {
    let idx = (next_u64() as usize) % alphabet.len();
    alphabet[idx]
}

#[derive(Debug, Clone)]
pub struct EnvFile {
    lines: Vec<String>,
    pub values: BTreeMap<String, String>,
}

impl EnvFile {
    pub fn load(path: &Path) -> Result<Self> {
        let content = std::fs::read_to_string(path)
            .with_context(|| format!("خطا در خواندن فایل {}", path.display()))?;
        Ok(Self::parse(&content))
    }

    pub fn load_or_example(env_path: &Path, example_path: &Path) -> Result<Self> {
        if env_path.is_file() {
            Self::load(env_path)
        } else if example_path.is_file() {
            Self::load(example_path)
        } else {
            Ok(Self::parse(""))
        }
    }

    pub fn parse(content: &str) -> Self {
        let mut lines = Vec::new();
        let mut values = BTreeMap::new();
        for raw_line in content.lines() {
            let line = raw_line.trim_end_matches('\r').to_string();
            let trimmed = line.trim();
            if !trimmed.is_empty() && !trimmed.starts_with('#') {
                if let Some((k, v)) = trimmed.split_once('=') {
                    let key = k.trim().to_string();
                    let val = v.trim().to_string();
                    values.insert(key, val);
                }
            }
            lines.push(line);
        }
        Self { lines, values }
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.values.get(key).map(|s| s.as_str())
    }

    pub fn set(&mut self, key: &str, value: &str) {
        self.values.insert(key.to_string(), value.to_string());
        let formatted = format!("{}={}", key, value);
        for line in &mut self.lines {
            let trimmed = line.trim();
            if !trimmed.starts_with('#') {
                if let Some((k, _)) = trimmed.split_once('=') {
                    if k.trim() == key {
                        *line = formatted;
                        return;
                    }
                }
            }
        }
        self.lines.push(formatted);
    }

    pub fn set_if_empty(&mut self, key: &str, value: &str) {
        let missing = self
            .values
            .get(key)
            .map(|v| v.trim().is_empty())
            .unwrap_or(true);
        if missing {
            self.set(key, value);
        }
    }

    pub fn render(&self) -> String {
        let mut out = self.lines.join("\n");
        if !out.ends_with('\n') {
            out.push('\n');
        }
        out
    }

    pub fn save_restricted(&self, path: &Path) -> Result<String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, self.render())
            .with_context(|| format!("خطا در ذخیره فایل {}", path.display()))?;
        restrict_file_permissions(path)
    }
}

pub fn restrict_file_permissions(path: &Path) -> Result<String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let perms = std::fs::Permissions::from_mode(0o600);
        std::fs::set_permissions(path, perms)
            .with_context(|| format!("خطا در تنظیم مجوز 0600 برای {}", path.display()))?;
        Ok("مجوز فایل روی 0600 (فقط مالک) تنظیم شد.".to_string())
    }
    #[cfg(windows)]
    {
        let user = std::env::var("USERNAME").unwrap_or_default();
        if !user.is_empty() {
            let domain = std::env::var("USERDOMAIN").unwrap_or_default();
            let principal = if domain.is_empty() {
                user
            } else {
                format!("{}\\{}", domain, user)
            };
            let status = std::process::Command::new("icacls")
                .arg(path)
                .args(["/inheritance:r", "/grant:r"])
                .arg(format!("{}:(R,W)", principal))
                .output();
            match status {
                Ok(out) if out.status.success() => {
                    return Ok("دسترسی فایل فقط به کاربر فعلی ویندوز محدود شد (icacls).".to_string());
                }
                _ => {
                    return Ok("هشدار: محدودسازی خودکار ACL ویندوز انجام نشد؛ مجوز فایل را دستی بررسی کنید.".to_string());
                }
            }
        }
        Ok("نام کاربر ویندوز شناسایی نشد.".to_string())
    }
}

pub fn check_file_permissions_restricted(path: &Path) -> bool {
    if !path.exists() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::metadata(path)
            .map(|m| (m.permissions().mode() & 0o077) == 0)
            .unwrap_or(false)
    }
    #[cfg(not(unix))]
    {
        true
    }
}

pub fn encrypt_bytes(plaintext: &[u8], passphrase: &str) -> Result<Vec<u8>> {
    if passphrase.len() < 6 {
        bail!("رمز عبور رمزگذاری باید حداقل ۶ کاراکتر باشد.");
    }
    let mut salt = [0u8; 16];
    let mut nonce_bytes = [0u8; 12];
    OsRng.fill_bytes(&mut salt);
    OsRng.fill_bytes(&mut nonce_bytes);

    let mut key = Zeroizing::new([0u8; 32]);
    pbkdf2::<Hmac<Sha256>>(passphrase.as_bytes(), &salt, PBKDF2_ITERS, &mut *key)
        .map_err(|_| anyhow::anyhow!("خطا در اشتقاق کلید رمزگذاری"))?;

    let cipher = Aes256Gcm::new_from_slice(&*key)
        .map_err(|_| anyhow::anyhow!("خطا در مقداردهی AES-256-GCM"))?;
    let nonce = Nonce::from_slice(&nonce_bytes);
    let ciphertext = cipher
        .encrypt(nonce, plaintext)
        .map_err(|_| anyhow::anyhow!("رمزگذاری فایل بکاپ ناموفق بود"))?;

    let mut out = Vec::with_capacity(8 + 16 + 12 + ciphertext.len());
    out.extend_from_slice(BACKUP_MAGIC);
    out.extend_from_slice(&salt);
    out.extend_from_slice(&nonce_bytes);
    out.extend_from_slice(&ciphertext);
    Ok(out)
}

pub fn decrypt_bytes(data: &[u8], passphrase: &str) -> Result<Vec<u8>> {
    if data.len() < 8 + 16 + 12 + 16 || &data[..8] != BACKUP_MAGIC {
        bail!("قالب فایل بکاپ رمزگذاری‌شده معتبر نیست.");
    }
    let salt = &data[8..24];
    let nonce_bytes = &data[24..36];
    let ciphertext = &data[36..];

    let mut key = Zeroizing::new([0u8; 32]);
    pbkdf2::<Hmac<Sha256>>(passphrase.as_bytes(), salt, PBKDF2_ITERS, &mut *key)
        .map_err(|_| anyhow::anyhow!("خطا در اشتقاق کلید رمزگشایی"))?;

    let cipher = Aes256Gcm::new_from_slice(&*key)
        .map_err(|_| anyhow::anyhow!("خطا در مقداردهی AES-256-GCM"))?;
    let nonce = Nonce::from_slice(nonce_bytes);
    cipher
        .decrypt(nonce, ciphertext)
        .map_err(|_| anyhow::anyhow!("رمز عبور اشتباه است یا فایل بکاپ آسیب دیده است."))
}

pub fn is_encrypted_backup(data: &[u8]) -> bool {
    data.len() >= 8 && &data[..8] == BACKUP_MAGIC
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_sql_password_passes_validation() {
        for _ in 0..20 {
            let pw = generate_sql_password(24);
            assert_eq!(pw.len(), 24);
            validate_sql_password(&pw).expect("generated password must be valid");
        }
    }

    #[test]
    fn env_preserves_existing_jwt_secret() {
        let mut env = EnvFile::parse("# comment\nJWT_SECRET=existing-secret\nSQL_SERVER_PASSWORD=\n");
        env.set_if_empty("JWT_SECRET", "new-should-not-replace");
        env.set_if_empty("SQL_SERVER_PASSWORD", "Generated!123");
        assert_eq!(env.get("JWT_SECRET"), Some("existing-secret"));
        assert_eq!(env.get("SQL_SERVER_PASSWORD"), Some("Generated!123"));
        let rendered = env.render();
        assert!(rendered.contains("# comment"));
        assert!(rendered.contains("JWT_SECRET=existing-secret"));
    }

    #[test]
    fn roundtrip_aes_gcm_backup_encryption() {
        let payload = b"secret-vohumanah-backup-data";
        let enc = encrypt_bytes(payload, "Str0ngPass!").unwrap();
        assert!(is_encrypted_backup(&enc));
        let dec = decrypt_bytes(&enc, "Str0ngPass!").unwrap();
        assert_eq!(dec, payload);
        assert!(decrypt_bytes(&enc, "wrong-pass").is_err());
    }
}
