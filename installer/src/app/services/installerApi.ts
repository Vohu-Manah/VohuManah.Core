import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type {
  BackupResult,
  CleanupOptions,
  CleanupResult,
  CredentialsSummary,
  DomainCheckReport,
  DomainGuides,
  InstallConfig,
  InstallReport,
  MonitorSnapshot,
  PrereqStatus,
  ProgressEvent,
  StoredEnvView,
  SystemInfo,
  TlsCertStatus,
  UpdateApplyResult,
  UpdateCheckResult,
} from '@/app/models/installer';

export const installerApi = {
  getSystemInfo: () => invoke<SystemInfo>('get_system_info'),
  getDefaultConfig: (hintPath?: string) =>
    invoke<InstallConfig>('get_default_config', { hintPath: hintPath ?? null }),
  checkPrereqs: () => invoke<PrereqStatus>('check_prereqs'),
  installDockerAuto: () => invoke<string>('install_docker_auto'),
  installOrLaunchPrereq: (target: 'docker' | 'docker-launch' | 'compose' | 'git' | 'rosetta') =>
    invoke<string>('install_or_launch_prereq', { target }),
  cancelOperation: () => invoke<void>('cancel_active_operation'),
  checkPortAvailable: (bindIp: string, port: number) =>
    invoke<boolean>('check_port_available', { bindIp, port }),
  runInstall: (config: InstallConfig) => invoke<InstallReport>('run_install', { config }),
  cleanupInstall: (projectPath: string, options: CleanupOptions) =>
    invoke<CleanupResult>('cleanup_install', { projectPath, options }),
  saveCredentialsReport: (credentials: CredentialsSummary, targetPath: string) =>
    invoke<string>('save_credentials_report', { credentials, targetPath }),
  loadEnvView: (projectPath: string) => invoke<StoredEnvView>('load_env_view', { projectPath }),
  getMonitor: (projectPath: string) => invoke<MonitorSnapshot>('get_monitor', { projectPath }),
  runServiceAction: (projectPath: string, action: string) =>
    invoke<string>('run_service_action', { projectPath, action }),
  getLogs: (projectPath: string, service: string, tail = 150) =>
    invoke<string>('get_logs', { projectPath, service, tail }),
  createBackup: (
    projectPath: string,
    destinationDir: string,
    fullBackup: boolean,
    passphrase?: string,
  ) =>
    invoke<BackupResult>('create_backup', {
      projectPath,
      destinationDir,
      fullBackup,
      passphrase: passphrase || null,
    }),
  applyRestore: (
    projectPath: string,
    backupFile: string,
    passphrase: string | undefined,
    restoreUploads: boolean,
  ) =>
    invoke<string>('apply_restore', {
      projectPath,
      backupFile,
      passphrase: passphrase || null,
      restoreUploads,
    }),
  getDomainGuides: () => invoke<DomainGuides>('get_domain_guides'),
  checkDomain: (domain: string) => invoke<DomainCheckReport>('check_domain', { domain }),
  getTlsStatus: (projectPath: string) => invoke<TlsCertStatus>('get_tls_status', { projectPath }),
  configureTls: (projectPath: string, mode: 'domain' | 'ip' | 'custom' | 'http', value: string) =>
    invoke<string>('configure_tls', { projectPath, mode, value }),
  exportRootCa: (projectPath: string, destPath: string) =>
    invoke<string>('export_root_ca', { projectPath, destPath }),
  checkUpdates: (projectPath: string) => invoke<UpdateCheckResult>('check_updates', { projectPath }),
  performUpdate: (projectPath: string, targetRef: string | undefined, backupBefore: boolean) =>
    invoke<UpdateApplyResult>('perform_update', {
      projectPath,
      targetRef: targetRef || null,
      backupBefore,
    }),
  rollbackUpdate: (projectPath: string, commitOrTag: string) =>
    invoke<string>('rollback_update', { projectPath, commitOrTag }),
  onProgress: (handler: (event: ProgressEvent) => void): Promise<UnlistenFn> =>
    listen<ProgressEvent>('installer-progress', (ev) => handler(ev.payload)),
};
