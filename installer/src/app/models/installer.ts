export type InstallMode = 'automatic' | 'advanced';
export type SourceMode = 'localPath' | 'cloneRepo';
export type PublishMode = 'lanHttp' | 'ipSelfSignedHttps' | 'domainLetsEncrypt' | 'domainAcmeSh';

export interface NetworkInterfaceInfo {
  name: string;
  ip: string;
  isIpv4: boolean;
  isLoopback: boolean;
}

export interface SystemInfo {
  os: string;
  osVersion: string;
  arch: string;
  linuxDistro: string | null;
  isAppleSilicon: boolean;
  rosettaDetected: boolean | null;
  isHeadlessLinux: boolean;
  totalMemoryMb: number;
  availableDiskGb: number;
  defaultUploadsPath: string;
  interfaces: NetworkInterfaceInfo[];
  recommendedLanIp: string;
}

export interface PrereqStatus {
  dockerInstalled: boolean;
  dockerBinary: string | null;
  dockerVersion: string | null;
  dockerRunning: boolean;
  daemonError: string | null;
  composeV2Installed: boolean;
  composeVersion: string | null;
  gitInstalled: boolean;
  gitBinary: string | null;
  gitVersion: string | null;
  acmeShInstalled: boolean;
  acmeShPath: string | null;
  isAppleSilicon: boolean;
  rosettaInstalled: boolean | null;
  canAutoInstallDocker: boolean;
  dockerInstallHint: string;
  dockerDownloadUrl: string;
  canAutoInstallCompose: boolean;
  composeInstallHint: string;
  canAutoInstallGit: boolean;
  gitInstallHint: string;
  gitDownloadUrl: string;
  permissionIssue: string | null;
}

export interface InstallConfig {
  mode: InstallMode;
  sourceMode: SourceMode;
  projectPath: string;
  repoUrl: string;
  aspnetEnvironment: string;
  sqlServerImage: string;
  sqlServerPid: string;
  sqlServerDatabase: string;
  sqlServerPort: number;
  sqlServerBindIp: string;
  webApiPort: number;
  webApiBindIp: string;
  webUiPort: number;
  webUiBindIp: string;
  seqPort: number;
  seqBindIp: string;
  httpPort: number;
  httpsPort: number;
  httpsBindIp: string;
  uploadsHostPath: string;
  backupVolumeName: string;
  publishMode: PublishMode;
  domain: string | null;
  acmeEmail: string | null;
  lanIp: string;
  dockerRegistry: string;
  appImageTag: string;
  httpProxy: string;
  httpsProxy: string;
  timezone: string;
  overrideSqlPassword: string | null;
}

export interface CredentialsSummary {
  accessUrls: string[];
  apiHealthUrl: string;
  seqUrl: string;
  databaseName: string;
  sqlUser: string;
  sqlPassword: string;
  jwtSecretSet: boolean;
  jwtIssuer: string;
  jwtAudience: string;
  adminUsername: string;
  adminDefaultPassword: string;
  adminMustChangePassword: boolean;
  uploadsHostPath: string;
  backupVolumeName: string;
  envPath: string;
  envPermissionsNote: string;
  usedLocalBuildFallback: boolean;
}

export interface ContainerStatus {
  name: string;
  service: string;
  state: string;
  status: string;
  health: string;
  image: string;
  ports: string;
}

export interface InstallReport {
  success: boolean;
  credentials: CredentialsSummary;
  containers: ContainerStatus[];
  apiHealthOk: boolean;
  warnings: string[];
}

export interface ProgressEvent {
  step: string;
  percent: number;
  level: string;
  message: string;
}

export interface ContainerStats {
  name: string;
  cpuPercent: string;
  memUsage: string;
  memPercent: string;
  netIo: string;
  blockIo: string;
  pids: string;
}

export interface VolumeUsage {
  name: string;
  driver: string;
  size: string;
  mountpoint: string;
  links: string;
}

export interface ApiHealthReport {
  url: string;
  reachable: boolean;
  statusCode: number | null;
  overallStatus: string;
  rawBody: string;
}

export interface MonitorSnapshot {
  timestamp: string;
  containers: ContainerStatus[];
  stats: ContainerStats[];
  volumes: VolumeUsage[];
  apiHealth: ApiHealthReport;
  uploadsHostPath: string;
  uploadsSizeMb: number;
}

export interface BackupResult {
  filePath: string;
  sizeBytes: number;
  includesUploads: boolean;
  includesEnv: boolean;
  encrypted: boolean;
  message: string;
}

export interface TlsCertStatus {
  configuredMode: string;
  certPath: string | null;
  subject: string | null;
  issuer: string | null;
  notAfter: string | null;
  daysRemaining: number | null;
  renewalWarning: boolean;
  keyPermissionsOk: boolean;
  caddyRunning: boolean;
}

export interface DomainCheckReport {
  domain: string;
  resolvedIps: string[];
  dnsOk: boolean;
  port80OpenLocal: boolean;
  port443OpenLocal: boolean;
  httpsReachable: boolean;
  httpsStatusCode: number | null;
  warningFa: string;
  guideEn: string;
}

export interface UpdateCheckResult {
  source: string;
  currentRef: string;
  latestRef: string;
  currentCommit: string;
  latestCommit: string | null;
  updateAvailable: boolean;
  notes: string | null;
}

export interface UpdateApplyResult {
  success: boolean;
  previousCommit: string;
  currentCommit: string;
  backupPath: string | null;
  usedLocalBuildFallback: boolean;
  healthOk: boolean;
  message: string;
}

export interface StoredEnvView {
  path: string;
  entries: Record<string, string>;
  permissionsNote: string;
}

export interface CleanupOptions {
  removeVolumes: boolean;
  removeLocalImages: boolean;
  removeEnvFile: boolean;
  removeUploadsData: boolean;
  removeCaddyCerts: boolean;
}

export interface CleanupResult {
  success: boolean;
  actions: string[];
  warnings: string[];
  message: string;
}

export interface DomainGuides {
  warningFa: string;
  guideEn: string;
}
