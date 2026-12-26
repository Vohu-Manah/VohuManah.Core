use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use installer_core::acme::{issue_and_bind_letsencrypt_cert, renew_acme_certs};
use installer_core::backup::{restore_backup, run_backup};
use installer_core::docker::{
    cleanup_for_fresh_install, compose_action, export_credentials_report, get_monitor_snapshot,
    install_stack,
};
use installer_core::models::{
    CleanupOptions, InstallConfig, InstallMode, ProgressEvent, PublishMode, SourceMode,
};
use installer_core::prereqs::{check_prerequisites, install_and_launch_prereq};
use installer_core::system::{detect_project_root, detect_system_info};
use installer_core::tls::check_domain_readiness;
use installer_core::updater::{apply_update, check_for_updates, rollback_to_commit};
use installer_core::{DOMAIN_PUBLISH_GUIDE_EN, DOMAIN_PUBLISH_WARNING_FA};
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap};
use ratatui::Terminal;
use std::io;
use std::path::Path;
use std::time::Duration;
use tokio::sync::mpsc;

const MENU_ITEMS: &[&str] = &[
    "1) Prerequisites Check (Docker / Compose v2 / Git / acme.sh)",
    "2) Install & Launch Prerequisite (Docker / Compose / Git)",
    "3) Install VohuManah (Automatic Mode — Production defaults)",
    "4) Install VohuManah (Advanced Mode — Custom DB/Ports/Proxy/Domain)",
    "5) Live Monitor (Containers, Health, CPU/RAM, Volumes)",
    "6) Start / Stop / Restart Services",
    "7) Domain & SSL via acme.sh (Let's Encrypt VPS Mode)",
    "8) Domain Publishing Guide (VPS Checklist + Live DNS/Port Check)",
    "9) Backup (Database .bak or Full Encrypted Archive)",
    "10) Restore Backup (.bak or Full Archive)",
    "11) Check & Apply Updates (Tags / master commit + Rollback)",
    "12) Cleanup for Fresh Install",
    "13) Quit",
];

struct AppState {
    project_path: String,
    list_state: ListState,
    status_lines: Vec<String>,
    busy: bool,
    last_commit_before_update: Option<String>,
    input_mode: Option<InputFlow>,
}

struct InputFlow {
    title: String,
    prompts: Vec<(String, String)>,
    current: usize,
    purpose: InputPurpose,
}

#[derive(Clone)]
enum InputPurpose {
    InstallPrereq,
    AdvancedInstall,
    AcmeSsl,
    DomainCheck,
    Backup,
    Restore,
    ServiceAction,
    UpdateOrRollback,
    Cleanup,
}

impl AppState {
    fn new(project_path: String) -> Self {
        let mut list_state = ListState::default();
        list_state.select(Some(0));
        Self {
            project_path,
            list_state,
            status_lines: vec![
                "VohuManah Linux VPS TUI Installer (Zero-GUI-Dependencies Mode)".into(),
                "Use Up/Down arrows + Enter to select, Q/Esc to quit.".into(),
                format!("Project root: {}", detect_project_root(None).unwrap_or_else(|| "(not detected yet — will clone on install)".into())),
            ],
            busy: false,
            last_commit_before_update: None,
            input_mode: None,
        }
    }

    fn push_log(&mut self, line: impl Into<String>) {
        self.status_lines.push(line.into());
        if self.status_lines.len() > 200 {
            let drain = self.status_lines.len() - 200;
            self.status_lines.drain(0..drain);
        }
    }

    fn next(&mut self) {
        let i = match self.list_state.selected() {
            Some(i) => (i + 1) % MENU_ITEMS.len(),
            None => 0,
        };
        self.list_state.select(Some(i));
    }

    fn previous(&mut self) {
        let i = match self.list_state.selected() {
            Some(i) => {
                if i == 0 {
                    MENU_ITEMS.len() - 1
                } else {
                    i - 1
                }
            }
            None => 0,
        };
        self.list_state.select(Some(i));
    }
}

enum WorkerMsg {
    Log(String),
    Done {
        summary: String,
        last_commit: Option<String>,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!(
            "vohumanah-installer-tui [PROJECT_PATH]\n\nHeadless Linux VPS Terminal UI for installing and managing VohuManah.\nIncludes acme.sh Let's Encrypt automation, GHCR pull with local build fallback, live monitoring, backups, and updates."
        );
        return Ok(());
    }

    let hint = args.get(1).map(|s| s.as_str());
    let project_path = detect_project_root(hint)
        .unwrap_or_else(|| {
            if let Ok(cwd) = std::env::current_dir() {
                cwd.join("VohuManah.Core").to_string_lossy().to_string()
            } else {
                "/opt/VohuManah.Core".to_string()
            }
        });

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = AppState::new(project_path);
    let (tx, mut rx) = mpsc::channel::<WorkerMsg>(256);

    loop {
        while let Ok(msg) = rx.try_recv() {
            match msg {
                WorkerMsg::Log(line) => app.push_log(line),
                WorkerMsg::Done {
                    summary,
                    last_commit,
                } => {
                    app.busy = false;
                    if last_commit.is_some() {
                        app.last_commit_before_update = last_commit;
                    }
                    app.push_log(format!("--- {} ---", summary));
                }
            }
        }

        terminal.draw(|f| draw_ui(f, &mut app))?;

        if event::poll(Duration::from_millis(120))? {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }

                if let Some(flow) = &mut app.input_mode {
                    match key.code {
                        KeyCode::Esc => {
                            app.input_mode = None;
                            app.push_log("Cancelled input.");
                        }
                        KeyCode::Backspace => {
                            if let Some((_, val)) = flow.prompts.get_mut(flow.current) {
                                val.pop();
                            }
                        }
                        KeyCode::Char(c) => {
                            if let Some((_, val)) = flow.prompts.get_mut(flow.current) {
                                val.push(c);
                            }
                        }
                        KeyCode::Enter => {
                            if flow.current + 1 < flow.prompts.len() {
                                flow.current += 1;
                            } else {
                                let finished = app.input_mode.take().unwrap();
                                launch_flow(&mut app, finished, tx.clone());
                            }
                        }
                        _ => {}
                    }
                    continue;
                }

                match key.code {
                    KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Esc => break,
                    KeyCode::Down | KeyCode::Char('j') => app.next(),
                    KeyCode::Up | KeyCode::Char('k') => app.previous(),
                    KeyCode::Enter if !app.busy => {
                        let idx = app.list_state.selected().unwrap_or(0);
                        if idx == MENU_ITEMS.len() - 1 {
                            break;
                        }
                        handle_menu_selection(&mut app, idx, tx.clone());
                    }
                    _ => {}
                }
            }
        }
    }

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    Ok(())
}

fn draw_ui(f: &mut ratatui::Frame, app: &mut AppState) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(14),
            Constraint::Length(if app.input_mode.is_some() { 5 } else { 2 }),
        ])
        .split(f.area());

    let title_state = if app.busy { " [RUNNING...]" } else { " [READY]" };
    let header = Paragraph::new(Line::from(vec![
        Span::styled(
            "VohuManah VPS Installer (Linux TUI)",
            Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            title_state,
            Style::default().fg(if app.busy { Color::Yellow } else { Color::Green }),
        ),
        Span::raw(format!("  |  Path: {}", app.project_path)),
    ]))
    .block(Block::default().borders(Borders::ALL).title("Status"));
    f.render_widget(header, chunks[0]);

    let body = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(42), Constraint::Percentage(58)])
        .split(chunks[1]);

    let items: Vec<ListItem> = MENU_ITEMS
        .iter()
        .map(|s| ListItem::new(Line::from(Span::raw(*s))))
        .collect();
    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title("Actions"))
        .highlight_style(
            Style::default()
                .bg(Color::Blue)
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("> ");
    f.render_stateful_widget(list, body[0], &mut app.list_state);

    let max_lines = body[1].height.saturating_sub(2) as usize;
    let start = app.status_lines.len().saturating_sub(max_lines.max(1));
    let log_text = app.status_lines[start..].join("\n");
    let logs = Paragraph::new(log_text)
        .block(Block::default().borders(Borders::ALL).title("Output / Logs"))
        .wrap(Wrap { trim: false });
    f.render_widget(logs, body[1]);

    if let Some(flow) = &app.input_mode {
        let (label, val) = &flow.prompts[flow.current];
        let prompt_widget = Paragraph::new(format!(
            "[Step {}/{}] {}: {}_",
            flow.current + 1,
            flow.prompts.len(),
            label,
            val
        ))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(flow.title.as_str())
                .border_style(Style::default().fg(Color::Yellow)),
        );
        f.render_widget(prompt_widget, chunks[2]);
    } else {
        let help = Paragraph::new(
            "Keys: Up/Down or j/k = Navigate  |  Enter = Execute  |  Esc/Q = Quit  |  acme.sh available on Linux VPS",
        )
        .style(Style::default().fg(Color::Gray));
        f.render_widget(help, chunks[2]);
    }
}

fn handle_menu_selection(app: &mut AppState, idx: usize, tx: mpsc::Sender<WorkerMsg>) {
    match idx {
        0 => {
            app.busy = true;
            let _ = tx.try_send(WorkerMsg::Log("Checking prerequisites...".into()));
            tokio::spawn(async move {
                let sys = detect_system_info();
                let pre = check_prerequisites();
                let _ = tx.send(WorkerMsg::Log(format!("OS: {} ({}) | RAM: {} MB | Free Disk: {} GB", sys.os_version, sys.arch, sys.total_memory_mb, sys.available_disk_gb))).await;
                let _ = tx.send(WorkerMsg::Log(format!("LAN IP: {} | Headless Linux: {}", sys.recommended_lan_ip, sys.is_headless_linux))).await;
                let _ = tx.send(WorkerMsg::Log(format!("Docker: {} ({:?}) | Running: {}", pre.docker_installed, pre.docker_version, pre.docker_running))).await;
                let _ = tx.send(WorkerMsg::Log(format!("Compose v2: {} ({:?})", pre.compose_v2_installed, pre.compose_version))).await;
                let _ = tx.send(WorkerMsg::Log(format!("Git: {} ({:?})", pre.git_installed, pre.git_version))).await;
                let _ = tx.send(WorkerMsg::Log(format!("acme.sh: {} ({:?})", pre.acme_sh_installed, pre.acme_sh_path))).await;
                if let Some(p) = pre.permission_issue {
                    let _ = tx.send(WorkerMsg::Log(format!("PERMISSION WARNING: {}", p))).await;
                }
                let _ = tx.send(WorkerMsg::Done { summary: "Prerequisites check finished".into(), last_commit: None }).await;
            });
        }
        1 => {
            app.input_mode = Some(InputFlow {
                title: "Install & Launch Prerequisite".into(),
                prompts: vec![(
                    "Target (docker / docker-launch / compose / git)".into(),
                    "docker".into(),
                )],
                current: 0,
                purpose: InputPurpose::InstallPrereq,
            });
        }
        2 => {
            app.busy = true;
            let project_path = app.project_path.clone();
            tokio::spawn(async move {
                let sys = detect_system_info();
                let mut cfg = InstallConfig::default_for(
                    project_path.clone(),
                    sys.default_uploads_path,
                    sys.recommended_lan_ip,
                );
                cfg.mode = InstallMode::Automatic;
                if !Path::new(&project_path).join("docker").join("docker-compose.yml").is_file() {
                    cfg.source_mode = SourceMode::CloneRepo;
                }
                let tx_e = tx.clone();
                match install_stack(&cfg, move |e| {
                    let _ = tx_e.try_send(WorkerMsg::Log(format!("[{}%] {}", e.percent, e.message)));
                })
                .await
                {
                    Ok(report) => {
                        let _ = tx.send(WorkerMsg::Log(format!("URLs: {}", report.credentials.access_urls.join(", ")))).await;
                        let _ = tx.send(WorkerMsg::Log(format!("DB User: {} | SQL Password: {}", report.credentials.sql_user, report.credentials.sql_password))).await;
                        let _ = tx.send(WorkerMsg::Log(format!("Admin: {} / {} (must change on first login)", report.credentials.admin_username, report.credentials.admin_default_password))).await;
                        let _ = tx.send(WorkerMsg::Log(format!("Uploads path: {}", report.credentials.uploads_host_path))).await;
                        let _ = tx.send(WorkerMsg::Log(format!("Used local build fallback: {}", report.credentials.used_local_build_fallback))).await;
                        let report_path = Path::new(&project_path).join("installer").join("install-report.txt");
                        if let Ok(note) = export_credentials_report(&report.credentials, &report_path) {
                            let _ = tx.send(WorkerMsg::Log(format!("Saved report: {} ({})", report_path.display(), note))).await;
                        }
                        for w in report.warnings {
                            let _ = tx.send(WorkerMsg::Log(format!("WARNING: {}", w))).await;
                        }
                        let _ = tx.send(WorkerMsg::Done { summary: if report.success { "Install succeeded".into() } else { "Install finished with warnings".into() }, last_commit: None }).await;
                    }
                    Err(e) => {
                        let _ = tx.send(WorkerMsg::Done { summary: format!("INSTALL ERROR: {}", e), last_commit: None }).await;
                    }
                }
            });
        }
        3 => {
            let sys = detect_system_info();
            app.input_mode = Some(InputFlow {
                title: "Advanced Install Configuration (Enter for next, Esc to cancel)".into(),
                prompts: vec![
                    ("Project Path".into(), app.project_path.clone()),
                    ("Uploads Host Path".into(), sys.default_uploads_path),
                    ("Database Name".into(), "Library".into()),
                    ("SQL Server PID (Express/Developer)".into(), "Express".into()),
                    ("Web UI Port".into(), "5002".into()),
                    ("Domain (optional, blank for LAN HTTP)".into(), String::new()),
                    ("HTTP/HTTPS Proxy (optional)".into(), String::new()),
                    ("Docker Registry (default ghcr.io/vohu-manah/)".into(), installer_core::DEFAULT_DOCKER_REGISTRY.into()),
                ],
                current: 0,
                purpose: InputPurpose::AdvancedInstall,
            });
        }
        4 => {
            app.busy = true;
            let project_path = app.project_path.clone();
            tokio::spawn(async move {
                match get_monitor_snapshot(&project_path).await {
                    Ok(snap) => {
                        let _ = tx.send(WorkerMsg::Log(format!("API Health ({}): {} [HTTP {:?}]", snap.api_health.url, snap.api_health.overall_status, snap.api_health.status_code))).await;
                        for c in snap.containers {
                            let _ = tx.send(WorkerMsg::Log(format!("  [{}] {} — {} ({})", c.health, c.service, c.status, c.ports))).await;
                        }
                        for s in snap.stats {
                            let _ = tx.send(WorkerMsg::Log(format!("  STATS {} | CPU: {} | MEM: {} ({}) | NET: {}", s.name, s.cpu_percent, s.mem_usage, s.mem_percent, s.net_io))).await;
                        }
                        for v in snap.volumes {
                            let _ = tx.send(WorkerMsg::Log(format!("  VOL {} — {}", v.name, v.size))).await;
                        }
                        let _ = tx.send(WorkerMsg::Log(format!("  UPLOADS {} — {:.2} MB", snap.uploads_host_path, snap.uploads_size_mb))).await;
                        let _ = tx.send(WorkerMsg::Done { summary: "Monitor snapshot refreshed".into(), last_commit: None }).await;
                    }
                    Err(e) => {
                        let _ = tx.send(WorkerMsg::Done { summary: format!("MONITOR ERROR: {}", e), last_commit: None }).await;
                    }
                }
            });
        }
        5 => {
            app.input_mode = Some(InputFlow {
                title: "Service Lifecycle Action".into(),
                prompts: vec![("Action (start / stop / restart / up / down)".into(), "restart".into())],
                current: 0,
                purpose: InputPurpose::ServiceAction,
            });
        }
        6 => {
            app.input_mode = Some(InputFlow {
                title: "acme.sh Let's Encrypt Setup (Linux VPS)".into(),
                prompts: vec![
                    ("Domain (e.g. library.example.com)".into(), String::new()),
                    ("Email for Let's Encrypt".into(), String::new()),
                    ("DNS provider plugin (blank = standalone HTTP-01, or 'renew' as domain to renew)".into(), String::new()),
                ],
                current: 0,
                purpose: InputPurpose::AcmeSsl,
            });
        }
        7 => {
            app.push_log("----------------------------------------");
            app.push_log(DOMAIN_PUBLISH_WARNING_FA);
            app.push_log("----------------------------------------");
            for line in DOMAIN_PUBLISH_GUIDE_EN.lines() {
                app.push_log(line);
            }
            app.input_mode = Some(InputFlow {
                title: "Check Domain DNS & Ports".into(),
                prompts: vec![("Domain to verify (Esc to skip)".into(), String::new())],
                current: 0,
                purpose: InputPurpose::DomainCheck,
            });
        }
        8 => {
            app.input_mode = Some(InputFlow {
                title: "Create Backup".into(),
                prompts: vec![
                    ("Destination folder".into(), format!("{}/backups", app.project_path)),
                    ("Full backup (db+uploads+.env)? (yes/no)".into(), "yes".into()),
                    ("Encryption passphrase (optional, >=6 chars)".into(), String::new()),
                ],
                current: 0,
                purpose: InputPurpose::Backup,
            });
        }
        9 => {
            app.input_mode = Some(InputFlow {
                title: "Restore Backup".into(),
                prompts: vec![
                    ("Path to .bak / .tar.gz / .vhm-backup.enc".into(), String::new()),
                    ("Encryption passphrase (if encrypted)".into(), String::new()),
                    ("Restore uploads too? (yes/no)".into(), "yes".into()),
                ],
                current: 0,
                purpose: InputPurpose::Restore,
            });
        }
        10 => {
            let prev = app.last_commit_before_update.clone().unwrap_or_default();
            app.input_mode = Some(InputFlow {
                title: "Updates / Rollback".into(),
                prompts: vec![(
                    "Mode (check / apply / rollback)".into(),
                    if prev.is_empty() { "check".into() } else { "rollback".into() },
                ), (
                    "Target ref (blank=latest, or commit/tag for rollback)".into(),
                    prev,
                )],
                current: 0,
                purpose: InputPurpose::UpdateOrRollback,
            });
        }
        11 => {
            app.input_mode = Some(InputFlow {
                title: "Cleanup for Fresh Install".into(),
                prompts: vec![
                    ("Remove DB/backup volumes? (yes/no)".into(), "no".into()),
                    ("Remove docker/.env? (yes/no)".into(), "no".into()),
                    ("Remove local images? (yes/no)".into(), "no".into()),
                    ("Remove uploads folder contents? (yes/no)".into(), "no".into()),
                    ("Remove docker/certs? (yes/no)".into(), "no".into()),
                ],
                current: 0,
                purpose: InputPurpose::Cleanup,
            });
        }
        _ => {}
    }
}

fn launch_flow(app: &mut AppState, flow: InputFlow, tx: mpsc::Sender<WorkerMsg>) {
    app.busy = true;
    let project_path = app.project_path.clone();
    match flow.purpose {
        InputPurpose::InstallPrereq => {
            let target = flow.prompts[0].1.trim().to_lowercase();
            tokio::spawn(async move {
                let tx_e = tx.clone();
                let res = install_and_launch_prereq(&target, move |e: ProgressEvent| {
                    let _ = tx_e.try_send(WorkerMsg::Log(format!("[{}%] {}", e.percent, e.message)));
                });
                let msg = match res {
                    Ok(s) => s,
                    Err(e) => format!("ERROR: {}", e),
                };
                let _ = tx.send(WorkerMsg::Done { summary: msg, last_commit: None }).await;
            });
        }
        InputPurpose::Cleanup => {
            let yes = |s: &str| s.trim().eq_ignore_ascii_case("yes") || s.trim().eq_ignore_ascii_case("y");
            let opts = CleanupOptions {
                remove_volumes: yes(&flow.prompts[0].1),
                remove_env_file: yes(&flow.prompts[1].1),
                remove_local_images: yes(&flow.prompts[2].1),
                remove_uploads_data: yes(&flow.prompts[3].1),
                remove_caddy_certs: yes(&flow.prompts[4].1),
            };
            tokio::spawn(async move {
                let tx_e = tx.clone();
                match cleanup_for_fresh_install(&project_path, &opts, move |e: ProgressEvent| {
                    let _ = tx_e.try_send(WorkerMsg::Log(format!("[{}%] {}", e.percent, e.message)));
                })
                .await
                {
                    Ok(res) => {
                        for a in res.actions {
                            let _ = tx.send(WorkerMsg::Log(format!("OK: {}", a))).await;
                        }
                        for w in res.warnings {
                            let _ = tx.send(WorkerMsg::Log(format!("WARN: {}", w))).await;
                        }
                        let _ = tx.send(WorkerMsg::Done { summary: res.message, last_commit: None }).await;
                    }
                    Err(e) => {
                        let _ = tx.send(WorkerMsg::Done { summary: format!("CLEANUP ERROR: {}", e), last_commit: None }).await;
                    }
                }
            });
        }
        InputPurpose::AdvancedInstall => {
            let pp = flow.prompts[0].1.trim().to_string();
            let uploads = flow.prompts[1].1.trim().to_string();
            let db = flow.prompts[2].1.trim().to_string();
            let pid = flow.prompts[3].1.trim().to_string();
            let ui_port: u16 = flow.prompts[4].1.trim().parse().unwrap_or(5002);
            let domain = flow.prompts[5].1.trim().to_string();
            let proxy = flow.prompts[6].1.trim().to_string();
            let registry = flow.prompts[7].1.trim().to_string();
            app.project_path = pp.clone();
            tokio::spawn(async move {
                let sys = detect_system_info();
                let mut cfg = InstallConfig::default_for(pp.clone(), uploads, sys.recommended_lan_ip);
                cfg.mode = InstallMode::Advanced;
                if !Path::new(&pp).join("docker").join("docker-compose.yml").is_file() {
                    cfg.source_mode = SourceMode::CloneRepo;
                }
                cfg.sql_server_database = db;
                cfg.sql_server_pid = pid;
                cfg.web_ui_port = ui_port;
                cfg.http_proxy = proxy.clone();
                cfg.https_proxy = proxy;
                cfg.docker_registry = registry;
                if !domain.is_empty() {
                    cfg.domain = Some(domain);
                    cfg.publish_mode = PublishMode::DomainLetsEncrypt;
                }
                let tx_e = tx.clone();
                match install_stack(&cfg, move |e| {
                    let _ = tx_e.try_send(WorkerMsg::Log(format!("[{}%] {}", e.percent, e.message)));
                })
                .await
                {
                    Ok(report) => {
                        let _ = tx.send(WorkerMsg::Log(format!("SQL Password: {}", report.credentials.sql_password))).await;
                        let _ = tx.send(WorkerMsg::Log(format!("URLs: {}", report.credentials.access_urls.join(", ")))).await;
                        let _ = tx.send(WorkerMsg::Log(format!("API Healthy: {} | Local build fallback: {}", report.api_health_ok, report.credentials.used_local_build_fallback))).await;
                        let report_path = Path::new(&pp).join("installer").join("install-report.txt");
                        if let Ok(note) = export_credentials_report(&report.credentials, &report_path) {
                            let _ = tx.send(WorkerMsg::Log(format!("Saved report: {} ({})", report_path.display(), note))).await;
                        }
                        for w in report.warnings {
                            let _ = tx.send(WorkerMsg::Log(format!("WARNING: {}", w))).await;
                        }
                        let _ = tx.send(WorkerMsg::Done { summary: if report.success { "Advanced install complete".into() } else { "Advanced install finished with warnings".into() }, last_commit: None }).await;
                    }
                    Err(e) => {
                        let _ = tx.send(WorkerMsg::Done { summary: format!("ERROR: {}", e), last_commit: None }).await;
                    }
                }
            });
        }
        InputPurpose::AcmeSsl => {
            let domain = flow.prompts[0].1.trim().to_string();
            let email = flow.prompts[1].1.trim().to_string();
            let dns = flow.prompts[2].1.trim().to_string();
            tokio::spawn(async move {
                if domain.eq_ignore_ascii_case("renew") {
                    let res = renew_acme_certs().await;
                    let msg = res.unwrap_or_else(|e| format!("ERROR: {}", e));
                    let _ = tx.send(WorkerMsg::Done { summary: msg, last_commit: None }).await;
                    return;
                }
                let dns_opt = if dns.is_empty() { None } else { Some(dns.as_str()) };
                let tx_e = tx.clone();
                let res = issue_and_bind_letsencrypt_cert(&project_path, &domain, &email, dns_opt, move |e| {
                    let _ = tx_e.try_send(WorkerMsg::Log(format!("[{}%] {}", e.percent, e.message)));
                })
                .await;
                let msg = res.unwrap_or_else(|e| format!("ACME ERROR: {}", e));
                let _ = tx.send(WorkerMsg::Done { summary: msg, last_commit: None }).await;
            });
        }
        InputPurpose::DomainCheck => {
            let domain = flow.prompts[0].1.trim().to_string();
            tokio::spawn(async move {
                let r = check_domain_readiness(&domain).await;
                let _ = tx.send(WorkerMsg::Log(format!("DNS OK: {} ({:?})", r.dns_ok, r.resolved_ips))).await;
                let _ = tx.send(WorkerMsg::Log(format!("Port 80 local: {} | Port 443 local: {}", r.port_80_open_local, r.port_443_open_local))).await;
                let _ = tx.send(WorkerMsg::Log(format!("HTTPS reachable: {} (HTTP {:?})", r.https_reachable, r.https_status_code))).await;
                let _ = tx.send(WorkerMsg::Done { summary: "Domain check complete".into(), last_commit: None }).await;
            });
        }
        InputPurpose::Backup => {
            let dest = flow.prompts[0].1.trim().to_string();
            let full = flow.prompts[1].1.trim().eq_ignore_ascii_case("yes")
                || flow.prompts[1].1.trim().eq_ignore_ascii_case("y");
            let pass = flow.prompts[2].1.clone();
            tokio::spawn(async move {
                let pass_opt = if pass.trim().is_empty() { None } else { Some(pass.as_str()) };
                let tx_e = tx.clone();
                let res = run_backup(&project_path, &dest, full, pass_opt, move |e| {
                    let _ = tx_e.try_send(WorkerMsg::Log(format!("[{}%] {}", e.percent, e.message)));
                })
                .await;
                let msg = match res {
                    Ok(r) => format!("{} ({} bytes)", r.message, r.size_bytes),
                    Err(e) => format!("BACKUP ERROR: {}", e),
                };
                let _ = tx.send(WorkerMsg::Done { summary: msg, last_commit: None }).await;
            });
        }
        InputPurpose::Restore => {
            let file = flow.prompts[0].1.trim().to_string();
            let pass = flow.prompts[1].1.clone();
            let restore_up = flow.prompts[2].1.trim().eq_ignore_ascii_case("yes")
                || flow.prompts[2].1.trim().eq_ignore_ascii_case("y");
            tokio::spawn(async move {
                let pass_opt = if pass.trim().is_empty() { None } else { Some(pass.as_str()) };
                let tx_e = tx.clone();
                let res = restore_backup(&project_path, &file, pass_opt, restore_up, move |e| {
                    let _ = tx_e.try_send(WorkerMsg::Log(format!("[{}%] {}", e.percent, e.message)));
                })
                .await;
                let msg = res.unwrap_or_else(|e| format!("RESTORE ERROR: {}", e));
                let _ = tx.send(WorkerMsg::Done { summary: msg, last_commit: None }).await;
            });
        }
        InputPurpose::ServiceAction => {
            let action = flow.prompts[0].1.trim().to_lowercase();
            tokio::spawn(async move {
                let res = compose_action(&project_path, &action).await;
                let msg = res.unwrap_or_else(|e| format!("ERROR: {}", e));
                let _ = tx.send(WorkerMsg::Done { summary: msg, last_commit: None }).await;
            });
        }
        InputPurpose::UpdateOrRollback => {
            let mode = flow.prompts[0].1.trim().to_lowercase();
            let target = flow.prompts[1].1.trim().to_string();
            tokio::spawn(async move {
                match mode.as_str() {
                    "check" => match check_for_updates(&project_path).await {
                        Ok(u) => {
                            let _ = tx.send(WorkerMsg::Log(format!("Source: {} | Current: {} | Latest: {} | Update available: {}", u.source, u.current_ref, u.latest_ref, u.update_available))).await;
                            if let Some(n) = u.notes {
                                let _ = tx.send(WorkerMsg::Log(n)).await;
                            }
                            let _ = tx.send(WorkerMsg::Done { summary: "Update check finished".into(), last_commit: None }).await;
                        }
                        Err(e) => {
                            let _ = tx.send(WorkerMsg::Done { summary: format!("CHECK ERROR: {}", e), last_commit: None }).await;
                        }
                    },
                    "apply" => {
                        let tx_e = tx.clone();
                        let t_opt = if target.is_empty() { None } else { Some(target.as_str()) };
                        match apply_update(&project_path, t_opt, true, move |e| {
                            let _ = tx_e.try_send(WorkerMsg::Log(format!("[{}%] {}", e.percent, e.message)));
                        })
                        .await
                        {
                            Ok(r) => {
                                let _ = tx.send(WorkerMsg::Log(format!("Prev: {} -> Now: {} | Backup: {:?}", r.previous_commit, r.current_commit, r.backup_path))).await;
                                let _ = tx.send(WorkerMsg::Done { summary: r.message, last_commit: Some(r.previous_commit) }).await;
                            }
                            Err(e) => {
                                let _ = tx.send(WorkerMsg::Done { summary: format!("UPDATE ERROR: {}", e), last_commit: None }).await;
                            }
                        }
                    }
                    "rollback" => {
                        let tx_e = tx.clone();
                        match rollback_to_commit(&project_path, &target, move |e| {
                            let _ = tx_e.try_send(WorkerMsg::Log(format!("[{}%] {}", e.percent, e.message)));
                        })
                        .await
                        {
                            Ok(msg) => {
                                let _ = tx.send(WorkerMsg::Done { summary: msg, last_commit: None }).await;
                            }
                            Err(e) => {
                                let _ = tx.send(WorkerMsg::Done { summary: format!("ROLLBACK ERROR: {}", e), last_commit: None }).await;
                            }
                        }
                    }
                    _ => {
                        let _ = tx.send(WorkerMsg::Done { summary: "Invalid mode (use check / apply / rollback)".into(), last_commit: None }).await;
                    }
                }
            });
        }
    }
}
