use std::collections::HashSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, OnceLock};

static CACHED_DOCKER_BIN: OnceLock<Mutex<Option<PathBuf>>> = OnceLock::new();
static CACHED_GIT_BIN: OnceLock<Mutex<Option<PathBuf>>> = OnceLock::new();

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn apply_windows_flags(cmd: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    {
        let _ = cmd;
    }
}

fn apply_windows_flags_async(cmd: &mut tokio::process::Command) {
    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    {
        let _ = cmd;
    }
}

pub fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
}

fn env_path(key: &str) -> Option<PathBuf> {
    std::env::var_os(key)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

pub fn is_executable_file(path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        path.metadata()
            .map(|m| m.permissions().mode() & 0o111 != 0)
            .unwrap_or(false)
    }
    #[cfg(not(unix))]
    {
        true
    }
}

fn push_unique(list: &mut Vec<PathBuf>, seen: &mut HashSet<PathBuf>, path: PathBuf) {
    if !path.as_os_str().is_empty() && seen.insert(path.clone()) {
        list.push(path);
    }
}

#[cfg(windows)]
fn expand_windows_env_vars(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let chars: Vec<char> = raw.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '%' {
            if let Some(rel_end) = chars[i + 1..].iter().position(|&c| c == '%') {
                let end = i + 1 + rel_end;
                let var_name: String = chars[i + 1..end].iter().collect();
                if !var_name.is_empty() {
                    if let Ok(val) = std::env::var(&var_name) {
                        out.push_str(&val);
                        i = end + 1;
                        continue;
                    }
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

#[cfg(windows)]
fn read_windows_registry_path_entries() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    let keys = [
        r"HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Environment",
        r"HKCU\Environment",
    ];
    for key in keys {
        let mut cmd = Command::new("reg");
        cmd.args(["query", key, "/v", "Path"]);
        apply_windows_flags(&mut cmd);
        let Ok(output) = cmd.output() else {
            continue;
        };
        if !output.status.success() {
            continue;
        }
        let text = String::from_utf8_lossy(&output.stdout);
        for line in text.lines() {
            let trimmed = line.trim();
            if let Some(idx) = trimmed.find("REG_") {
                let rest = &trimmed[idx..];
                if let Some(ws) = rest.find(char::is_whitespace) {
                    let val = rest[ws..].trim();
                    let expanded = expand_windows_env_vars(val);
                    for entry in std::env::split_paths(&OsString::from(expanded)) {
                        if !entry.as_os_str().is_empty() {
                            dirs.push(entry);
                        }
                    }
                }
            }
        }
    }
    dirs
}

pub fn platform_tool_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    let mut seen = HashSet::new();

    #[cfg(target_os = "macos")]
    {
        for p in [
            "/Applications/Docker.app/Contents/Resources/bin",
            "/opt/homebrew/bin",
            "/opt/homebrew/sbin",
            "/usr/local/bin",
            "/opt/local/bin",
            "/usr/bin",
            "/bin",
            "/usr/sbin",
            "/sbin",
        ] {
            push_unique(&mut dirs, &mut seen, PathBuf::from(p));
        }
        if let Some(home) = home_dir() {
            for rel in [".docker/bin", ".rd/bin", ".orbstack/bin", ".local/bin"] {
                push_unique(&mut dirs, &mut seen, home.join(rel));
            }
        }
    }

    #[cfg(target_os = "linux")]
    {
        for p in [
            "/usr/local/bin",
            "/usr/bin",
            "/bin",
            "/usr/sbin",
            "/sbin",
            "/snap/bin",
            "/opt/docker/bin",
            "/run/current-system/sw/bin",
        ] {
            push_unique(&mut dirs, &mut seen, PathBuf::from(p));
        }
        if let Some(home) = home_dir() {
            for rel in [".local/bin", ".nix-profile/bin", ".docker/bin"] {
                push_unique(&mut dirs, &mut seen, home.join(rel));
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        for base in [
            env_path("ProgramFiles"),
            env_path("ProgramFiles(x86)"),
            env_path("LOCALAPPDATA"),
        ]
        .into_iter()
        .flatten()
        {
            push_unique(
                &mut dirs,
                &mut seen,
                base.join(r"Docker\Docker\resources\bin"),
            );
            push_unique(&mut dirs, &mut seen, base.join(r"Git\cmd"));
            push_unique(&mut dirs, &mut seen, base.join(r"Git\bin"));
        }
        if let Some(local) = env_path("LOCALAPPDATA") {
            push_unique(
                &mut dirs,
                &mut seen,
                local.join(r"Programs\Docker\Docker\resources\bin"),
            );
            push_unique(&mut dirs, &mut seen, local.join(r"Programs\Git\cmd"));
            push_unique(
                &mut dirs,
                &mut seen,
                local.join(r"Microsoft\WindowsApps"),
            );
        }
        if let Some(profile) = env_path("USERPROFILE") {
            push_unique(&mut dirs, &mut seen, profile.join(r".docker\bin"));
        }
        for entry in read_windows_registry_path_entries() {
            push_unique(&mut dirs, &mut seen, entry);
        }
    }

    dirs
}

fn enriched_path_from_dirs(extra_dir: Option<&Path>, tool_dirs: &[PathBuf]) -> OsString {
    let mut dirs = Vec::new();
    let mut seen = HashSet::new();

    if let Some(dir) = extra_dir {
        push_unique(&mut dirs, &mut seen, dir.to_path_buf());
    }
    for dir in tool_dirs {
        push_unique(&mut dirs, &mut seen, dir.clone());
    }
    if let Some(current_path) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&current_path) {
            push_unique(&mut dirs, &mut seen, dir);
        }
    }

    std::env::join_paths(dirs).unwrap_or_else(|_| std::env::var_os("PATH").unwrap_or_default())
}

pub fn enriched_path(extra_dir: Option<&Path>) -> OsString {
    let tool_dirs = platform_tool_dirs();
    enriched_path_from_dirs(extra_dir, &tool_dirs)
}

fn path_candidates(exe_name: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Some(path) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path) {
            out.push(dir.join(exe_name));
        }
    }
    out
}

fn build_candidates_from_dirs(
    override_env: Option<&str>,
    extra_files: Vec<PathBuf>,
    exe_name: &str,
    tool_dirs: &[PathBuf],
) -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    let mut seen = HashSet::new();

    if let Some(key) = override_env {
        if let Some(p) = env_path(key) {
            push_unique(&mut candidates, &mut seen, p);
        }
    }
    for file in extra_files {
        push_unique(&mut candidates, &mut seen, file);
    }
    for dir in tool_dirs {
        push_unique(&mut candidates, &mut seen, dir.join(exe_name));
    }
    for p in path_candidates(exe_name) {
        push_unique(&mut candidates, &mut seen, p);
    }

    candidates
}

fn run_capture_with_path(bin: &Path, args: &[&str], path_env: &OsString) -> Option<String> {
    let mut cmd = Command::new(bin);
    cmd.env("PATH", path_env);
    apply_windows_flags(&mut cmd);
    cmd.args(args);
    let output = cmd.output().ok()?;
    if !output.status.success() {
        return None;
    }
    let mut text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if text.is_empty() {
        text = String::from_utf8_lossy(&output.stderr).trim().to_string();
    }
    if text.is_empty() {
        None
    } else {
        Some(text)
    }
}

pub fn run_capture(bin: &Path, args: &[&str]) -> Option<String> {
    let path_env = enriched_path(bin.parent());
    run_capture_with_path(bin, args, &path_env)
}

fn resolve_validated(
    override_env: Option<&str>,
    extra_files: Vec<PathBuf>,
    exe_name: &str,
    validate_args: &[&str],
    fallback_name: &str,
) -> Option<PathBuf> {
    let tool_dirs = platform_tool_dirs();
    let base_path = enriched_path_from_dirs(None, &tool_dirs);
    for candidate in build_candidates_from_dirs(override_env, extra_files, exe_name, &tool_dirs) {
        if is_executable_file(&candidate) {
            let candidate_path = enriched_path_from_dirs(candidate.parent(), &tool_dirs);
            if run_capture_with_path(&candidate, validate_args, &candidate_path).is_some() {
                return Some(candidate);
            }
        }
    }
    if run_capture_with_path(Path::new(fallback_name), validate_args, &base_path).is_some() {
        return Some(PathBuf::from(fallback_name));
    }
    None
}

fn store_cache(slot: &'static OnceLock<Mutex<Option<PathBuf>>>, value: Option<PathBuf>) {
    if let Ok(mut guard) = slot.get_or_init(|| Mutex::new(None)).lock() {
        *guard = value;
    }
}

fn get_cached_or_resolve(
    slot: &'static OnceLock<Mutex<Option<PathBuf>>>,
    resolver: fn() -> Option<PathBuf>,
) -> Option<PathBuf> {
    if let Ok(guard) = slot.get_or_init(|| Mutex::new(None)).lock() {
        if let Some(ref p) = *guard {
            if p.components().count() == 1 || is_executable_file(p) {
                return Some(p.clone());
            }
        }
    }
    resolver()
}

pub fn resolve_docker_binary() -> Option<PathBuf> {
    let exe = if cfg!(windows) { "docker.exe" } else { "docker" };
    let resolved = resolve_validated(
        Some("VOHUMANAH_DOCKER_BIN"),
        Vec::new(),
        exe,
        &["--version"],
        "docker",
    );
    store_cache(&CACHED_DOCKER_BIN, resolved.clone());
    resolved
}

pub fn resolve_git_binary() -> Option<PathBuf> {
    let exe = if cfg!(windows) { "git.exe" } else { "git" };
    let resolved = resolve_validated(
        Some("VOHUMANAH_GIT_BIN"),
        Vec::new(),
        exe,
        &["--version"],
        "git",
    );
    store_cache(&CACHED_GIT_BIN, resolved.clone());
    resolved
}

pub fn resolve_brew_binary() -> Option<PathBuf> {
    if !cfg!(target_os = "macos") {
        return None;
    }
    resolve_validated(None, Vec::new(), "brew", &["--version"], "brew")
}

pub fn resolve_winget_binary() -> Option<PathBuf> {
    if !cfg!(windows) {
        return None;
    }
    resolve_validated(None, Vec::new(), "winget.exe", &["--version"], "winget")
}

pub fn find_binary_in_system(name: &str) -> Option<PathBuf> {
    let exe = if cfg!(windows) && !name.to_ascii_lowercase().ends_with(".exe") {
        format!("{}.exe", name)
    } else {
        name.to_string()
    };
    let tool_dirs = platform_tool_dirs();
    build_candidates_from_dirs(None, Vec::new(), &exe, &tool_dirs)
        .into_iter()
        .find(|p| is_executable_file(p))
}

pub fn command_with_enriched_path(bin: &Path) -> Command {
    let mut cmd = Command::new(bin);
    cmd.env("PATH", enriched_path(bin.parent()));
    apply_windows_flags(&mut cmd);
    cmd
}

pub fn async_command_with_enriched_path(bin: &Path) -> tokio::process::Command {
    let mut cmd = tokio::process::Command::new(bin);
    cmd.env("PATH", enriched_path(bin.parent()));
    apply_windows_flags_async(&mut cmd);
    cmd
}

pub fn docker_command() -> Command {
    let bin = get_cached_or_resolve(&CACHED_DOCKER_BIN, resolve_docker_binary)
        .unwrap_or_else(|| PathBuf::from("docker"));
    command_with_enriched_path(&bin)
}

pub fn docker_async_command() -> tokio::process::Command {
    let bin = get_cached_or_resolve(&CACHED_DOCKER_BIN, resolve_docker_binary)
        .unwrap_or_else(|| PathBuf::from("docker"));
    async_command_with_enriched_path(&bin)
}

pub fn git_async_command() -> tokio::process::Command {
    let bin = get_cached_or_resolve(&CACHED_GIT_BIN, resolve_git_binary)
        .unwrap_or_else(|| PathBuf::from("git"));
    async_command_with_enriched_path(&bin)
}

pub fn brew_command() -> Command {
    let bin = resolve_brew_binary().unwrap_or_else(|| PathBuf::from("brew"));
    command_with_enriched_path(&bin)
}

pub fn winget_command() -> Command {
    let bin = resolve_winget_binary().unwrap_or_else(|| PathBuf::from("winget"));
    command_with_enriched_path(&bin)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enriched_path_preserves_extra_dir_first() {
        let extra = if cfg!(windows) {
            PathBuf::from(r"C:\CustomDocker\bin")
        } else {
            PathBuf::from("/custom/docker/bin")
        };
        let joined = enriched_path(Some(&extra));
        let first = std::env::split_paths(&joined).next();
        assert_eq!(first, Some(extra));
    }

    #[cfg(windows)]
    #[test]
    fn expands_windows_percent_vars() {
        std::env::set_var("VHM_TEST_DIR", r"C:\Tools");
        assert_eq!(
            expand_windows_env_vars(r"%VHM_TEST_DIR%\bin"),
            r"C:\Tools\bin"
        );
        std::env::remove_var("VHM_TEST_DIR");
    }
}
