import { useEffect, useState, type ReactNode } from 'react';
import {
  Accordion,
  Alert,
  Badge,
  Button,
  Card,
  Divider,
  Group,
  NumberInput,
  PasswordInput,
  Radio,
  SegmentedControl,
  Select,
  SimpleGrid,
  Stack,
  Text,
  TextInput,
  ThemeIcon,
  Title,
  Tooltip,
} from '@mantine/core';
import {
  IconAlertTriangle,
  IconCheck,
  IconDownload,
  IconExternalLink,
  IconFolder,
  IconPlayerPlay,
  IconPlayerStop,
  IconRefresh,
  IconRocket,
  IconSettings,
  IconTrash,
  IconX,
} from '@tabler/icons-react';
import { open } from '@tauri-apps/plugin-dialog';
import { openUrl } from '@tauri-apps/plugin-opener';
import { notifications } from '@mantine/notifications';
import type {
  InstallConfig,
  InstallReport,
  PrereqStatus,
  ProgressEvent,
  SystemInfo,
} from '@/app/models/installer';
import { installerApi } from '@/app/services/installerApi';
import { LogConsole } from '@/app/components/LogConsole';
import { CredentialsCard } from '@/app/components/CredentialsCard';
import { CleanupModal } from '@/app/components/CleanupModal';

interface SetupWizardPageProps {
  config: InstallConfig;
  setConfig: (next: InstallConfig) => void;
  systemInfo: SystemInfo | null;
}

export function SetupWizardPage({ config, setConfig, systemInfo }: SetupWizardPageProps) {
  const [prereqs, setPrereqs] = useState<PrereqStatus | null>(null);
  const [checkingPrereqs, setCheckingPrereqs] = useState(false);
  const [busyPrereq, setBusyPrereq] = useState<string | null>(null);
  const [running, setRunning] = useState(false);
  const [stopping, setStopping] = useState(false);
  const [cleanupOpen, setCleanupOpen] = useState(false);
  const [progress, setProgress] = useState(0);
  const [logs, setLogs] = useState<ProgressEvent[]>([]);
  const [report, setReport] = useState<InstallReport | null>(null);

  const runPrereqCheck = async (manual = false) => {
    setCheckingPrereqs(true);
    try {
      const status = await installerApi.checkPrereqs();
      setPrereqs(status);
      if (manual) {
        notifications.show({
          title: 'بررسی پیش‌نیازها انجام شد',
          message: status.dockerInstalled
            ? status.dockerRunning
              ? 'Docker شناسایی شد و آماده است.'
              : 'Docker نصب است اما متوقف است.'
            : 'Docker روی سیستم شناسایی نشد.',
          color: status.dockerInstalled && status.dockerRunning ? 'teal' : 'orange',
        });
      }
    } catch (err) {
      notifications.show({ title: 'خطا در بررسی پیش‌نیازها', message: String(err), color: 'red' });
    } finally {
      setCheckingPrereqs(false);
    }
  };

  useEffect(() => {
    runPrereqCheck();
  }, []);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    installerApi
      .onProgress((ev) => {
        setProgress(ev.percent);
        setLogs((prev) => [...prev.slice(-180), ev]);
      })
      .then((fn) => {
        unlisten = fn;
      });
    return () => {
      if (unlisten) unlisten();
    };
  }, []);

  const pickProjectDir = async () => {
    const selected = await open({ directory: true, multiple: false });
    if (typeof selected === 'string') {
      setConfig({ ...config, projectPath: selected });
    }
  };

  const pickUploadsDir = async () => {
    const selected = await open({ directory: true, multiple: false });
    if (typeof selected === 'string') {
      setConfig({ ...config, uploadsHostPath: selected });
    }
  };

  const handlePrereqAction = async (
    target: 'docker' | 'docker-launch' | 'compose' | 'git' | 'rosetta',
    title: string,
  ) => {
    setBusyPrereq(target);
    setLogs([]);
    setProgress(5);
    try {
      const msg = await installerApi.installOrLaunchPrereq(target);
      notifications.show({ title, message: msg, color: 'teal' });
      await runPrereqCheck();
    } catch (err) {
      notifications.show({ title: `خطا در ${title}`, message: String(err), color: 'red' });
    } finally {
      setBusyPrereq(null);
    }
  };

  const handleStopInstall = async () => {
    setStopping(true);
    try {
      await installerApi.cancelOperation();
      notifications.show({
        title: 'درخواست توقف ثبت شد',
        message: 'فرآیند نصب در حال متوقف شدن است...',
        color: 'orange',
      });
    } finally {
      setStopping(false);
    }
  };

  const handleInstall = async () => {
    setRunning(true);
    setReport(null);
    setLogs([]);
    setProgress(2);
    try {
      const res = await installerApi.runInstall(config);
      setReport(res);
      notifications.show({
        title: res.success ? 'نصب تکمیل شد' : 'نصب با هشدار پایان یافت',
        message: res.success
          ? 'همه سرویس‌ها آماده و سالم هستند.'
          : 'برخی سرویس‌ها هنوز آماده نیستند؛ جزئیات را بررسی کنید.',
        color: res.success ? 'teal' : 'orange',
      });
    } catch (err) {
      notifications.show({
        title: 'خطا در فرآیند نصب',
        message: String(err),
        color: 'red',
      });
      setLogs((prev) => [
        ...prev,
        { step: 'error', percent: progress, level: 'error', message: String(err) },
      ]);
    } finally {
      setRunning(false);
    }
  };

  const lanIpOptions = (systemInfo?.interfaces ?? [])
    .filter((i) => i.isIpv4 && !i.isLoopback)
    .map((i) => ({ value: i.ip, label: `${i.ip} (${i.name})` }));
  if (!lanIpOptions.some((o) => o.value === config.lanIp)) {
    lanIpOptions.unshift({ value: config.lanIp, label: config.lanIp });
  }

  return (
    <Stack gap="lg">
      <Group justify="space-between" align="flex-end">
        <div>
          <Title order={2}>راه‌اندازی و نصب سامانه وُهُومَنَهْ</Title>
          <Text c="dimmed" size="sm">
            در حالت خودکار، تمام رمزهای SQL و کلیدهای JWT امن تولید شده و بدون پرسش فنی راه‌اندازی
            انجام می‌شود.
          </Text>
        </div>
        {systemInfo && (
          <Badge size="lg" variant="light" color="blue">
            {systemInfo.os} ({systemInfo.arch}) · {Math.round(systemInfo.totalMemoryMb / 1024)} GB
            RAM · {systemInfo.availableDiskGb} GB آزاد
          </Badge>
        )}
      </Group>

      {systemInfo?.isAppleSilicon && (
        <Alert
          color={systemInfo.rosettaDetected ? 'blue' : 'orange'}
          icon={<IconAlertTriangle size={18} />}
          title="توجه ویژه برای مک با پردازنده Apple Silicon"
        >
          SQL Server 2025 به‌صورت linux/amd64 اجرا می‌شود. در Docker Desktop حتماً گزینه{' '}
          <b>Use Rosetta for x86_64/amd64 emulation on Apple Silicon</b> را فعال کنید.
          {systemInfo.rosettaDetected === false && ' (Rosetta 2 روی این سیستم شناسایی نشد.)'}
        </Alert>
      )}

      <Card withBorder padding="md">
        <Stack gap="sm">
          <Group justify="space-between">
            <Text fw={600}>۱. بررسی پیش‌نیازها</Text>
            <Button
              size="xs"
              variant="light"
              loading={checkingPrereqs}
              leftSection={<IconRefresh size={14} />}
              onClick={() => runPrereqCheck(true)}
            >
              بررسی مجدد
            </Button>
          </Group>

          {prereqs && (
            <SimpleGrid cols={{ base: 1, sm: 3 }} spacing="sm">
              <PrereqTile
                label="Docker Engine / Desktop"
                ok={prereqs.dockerInstalled && prereqs.dockerRunning}
                tooltip={prereqs.dockerBinary ?? undefined}
                detail={
                  !prereqs.dockerInstalled
                    ? 'نصب نیست'
                    : !prereqs.dockerRunning
                      ? `${prereqs.dockerVersion} (متوقف)`
                      : prereqs.dockerVersion || 'فعال'
                }
                action={
                  !prereqs.dockerInstalled ? (
                    <Group gap="xs" mt={6}>
                      {prereqs.canAutoInstallDocker && (
                        <Button
                          size="xs"
                          color="orange"
                          loading={busyPrereq === 'docker'}
                          disabled={busyPrereq !== null && busyPrereq !== 'docker'}
                          leftSection={<IconDownload size={14} />}
                          onClick={() => handlePrereqAction('docker', 'نصب و اجرای Docker')}
                        >
                          دانلود، نصب و اجرا
                        </Button>
                      )}
                      <Button
                        size="xs"
                        variant="subtle"
                        leftSection={<IconExternalLink size={14} />}
                        onClick={() => openUrl(prereqs.dockerDownloadUrl)}
                      >
                        صفحه دانلود
                      </Button>
                    </Group>
                  ) : !prereqs.dockerRunning ? (
                    <Button
                      size="xs"
                      mt={6}
                      color="blue"
                      loading={busyPrereq === 'docker-launch'}
                      disabled={busyPrereq !== null && busyPrereq !== 'docker-launch'}
                      leftSection={<IconPlayerPlay size={14} />}
                      onClick={() => handlePrereqAction('docker-launch', 'اجرای Docker')}
                    >
                      اجرای Docker
                    </Button>
                  ) : undefined
                }
              />
              <PrereqTile
                label="Docker Compose v2"
                ok={prereqs.composeV2Installed}
                detail={prereqs.composeVersion || 'یافت نشد'}
                action={
                  !prereqs.composeV2Installed && prereqs.canAutoInstallCompose ? (
                    <Button
                      size="xs"
                      mt={6}
                      color="orange"
                      loading={busyPrereq === 'compose'}
                      disabled={busyPrereq !== null && busyPrereq !== 'compose'}
                      leftSection={<IconDownload size={14} />}
                      onClick={() => handlePrereqAction('compose', 'نصب Compose v2')}
                    >
                      نصب و فعال‌سازی
                    </Button>
                  ) : undefined
                }
              />
              <PrereqTile
                label="Git"
                ok={prereqs.gitInstalled}
                tooltip={prereqs.gitBinary ?? undefined}
                detail={prereqs.gitVersion || 'یافت نشد (برای Clone لازم است)'}
                action={
                  !prereqs.gitInstalled ? (
                    <Group gap="xs" mt={6}>
                      {prereqs.canAutoInstallGit && (
                        <Button
                          size="xs"
                          color="orange"
                          loading={busyPrereq === 'git'}
                          disabled={busyPrereq !== null && busyPrereq !== 'git'}
                          leftSection={<IconDownload size={14} />}
                          onClick={() => handlePrereqAction('git', 'نصب Git')}
                        >
                          دانلود و نصب
                        </Button>
                      )}
                      <Button
                        size="xs"
                        variant="subtle"
                        leftSection={<IconExternalLink size={14} />}
                        onClick={() => openUrl(prereqs.gitDownloadUrl)}
                      >
                        صفحه دانلود
                      </Button>
                    </Group>
                  ) : undefined
                }
              />
              {prereqs.isAppleSilicon && prereqs.rosettaInstalled === false && (
                <PrereqTile
                  label="Rosetta 2 (macOS ARM64)"
                  ok={false}
                  detail="برای اجرای SQL Server 2025 لازم است"
                  action={
                    <Button
                      size="xs"
                      mt={6}
                      color="orange"
                      loading={busyPrereq === 'rosetta'}
                      disabled={busyPrereq !== null && busyPrereq !== 'rosetta'}
                      leftSection={<IconDownload size={14} />}
                      onClick={() => handlePrereqAction('rosetta', 'نصب Rosetta 2')}
                    >
                      نصب Rosetta 2
                    </Button>
                  }
                />
              )}
            </SimpleGrid>
          )}
          {prereqs && (!prereqs.dockerInstalled || !prereqs.dockerRunning) && (
            <Alert color="yellow" icon={<IconAlertTriangle size={16} />}>
              {prereqs.permissionIssue || prereqs.daemonError || prereqs.dockerInstallHint}
            </Alert>
          )}
        </Stack>
      </Card>

      <Card withBorder padding="md">
        <Stack gap="md">
          <Text fw={600}>۲. انتخاب حالت نصب</Text>
          <SegmentedControl
            fullWidth
            value={config.mode}
            onChange={(val) => setConfig({ ...config, mode: val as InstallConfig['mode'] })}
            data={[
              {
                value: 'automatic',
                label: (
                  <Group gap={6} justify="center">
                    <IconRocket size={16} />
                    <span>حالت خودکار (توصیه‌شده — «فقط اجرا کن»)</span>
                  </Group>
                ),
              },
              {
                value: 'advanced',
                label: (
                  <Group gap={6} justify="center">
                    <IconSettings size={16} />
                    <span>حالت پیشرفته (کنترل کامل تنظیمات)</span>
                  </Group>
                ),
              },
            ]}
          />

          <Divider />

          <Radio.Group
            label="منبع پروژه"
            value={config.sourceMode}
            onChange={(val) =>
              setConfig({ ...config, sourceMode: val as InstallConfig['sourceMode'] })
            }
          >
            <Group mt="xs">
              <Radio value="localPath" label="استفاده از مسیر محلی پروژه" />
              <Radio value="cloneRepo" label="دریافت مستقیم از GitHub (Clone)" />
            </Group>
          </Radio.Group>

          <SimpleGrid cols={{ base: 1, sm: 2 }} spacing="sm">
            <TextInput
              label={config.sourceMode === 'cloneRepo' ? 'مسیر مقصد برای Clone' : 'مسیر پروژه VohuManah.Core'}
              className="ltr-input"
              value={config.projectPath}
              onChange={(e) => setConfig({ ...config, projectPath: e.currentTarget.value })}
              rightSection={
                <Button variant="subtle" size="compact-xs" onClick={pickProjectDir}>
                  <IconFolder size={16} />
                </Button>
              }
            />
            {config.sourceMode === 'cloneRepo' && (
              <TextInput
                label="آدرس مخزن GitHub"
                className="ltr-input"
                value={config.repoUrl}
                onChange={(e) => setConfig({ ...config, repoUrl: e.currentTarget.value })}
              />
            )}
          </SimpleGrid>

          {config.mode === 'automatic' && (
            <Alert color="teal" variant="light">
              در حالت خودکار: محیط <b>Production</b>، پورت‌های پیش‌فرض (وب: <b>5002</b>، API:{' '}
              <b>5000</b> داخلی، SQL Server 2025 Express: <b>1433</b> داخلی، Seq: <b>8081</b>{' '}
              داخلی)، مسیر ذخیره‌سازی آپلودها روی <b className="ltr-text">{config.uploadsHostPath}</b>{' '}
              اعمال می‌شود و رمزهای عبور امن به‌صورت خودکار ساخته می‌شوند. ایمیج‌ها ابتدا از GHCR
              دریافت و در صورت هرگونه خطا روی همین سیستم ساخته می‌شوند.
            </Alert>
          )}

          {config.mode === 'advanced' && (
            <Accordion variant="separated" defaultValue="network">
              <Accordion.Item value="network">
                <Accordion.Control>انتشار، شبکه و SSL</Accordion.Control>
                <Accordion.Panel>
                  <Stack gap="sm">
                    <Select
                      label="نحوه انتشار سرویس"
                      value={config.publishMode}
                      onChange={(val) =>
                        setConfig({
                          ...config,
                          publishMode: (val || 'lanHttp') as InstallConfig['publishMode'],
                        })
                      }
                      data={[
                        { value: 'lanHttp', label: 'HTTP داخل شبکه (بدون SSL)' },
                        {
                          value: 'ipSelfSignedHttps',
                          label: 'IP شبکه با HTTPS داخلی (Self-Signed Caddy)',
                        },
                        {
                          value: 'domainLetsEncrypt',
                          label: "دامنه عمومی با Let's Encrypt خودکار (نیازمند VPS)",
                        },
                      ]}
                    />
                    <SimpleGrid cols={{ base: 1, sm: 2 }}>
                      <Select
                        label="آدرس IP شبکه محلی (برای دسترسی LAN)"
                        data={lanIpOptions}
                        value={config.lanIp}
                        onChange={(val) => setConfig({ ...config, lanIp: val || config.lanIp })}
                      />
                      {config.publishMode === 'domainLetsEncrypt' && (
                        <TextInput
                          label="نام دامنه (Domain)"
                          placeholder="library.example.com"
                          className="ltr-input"
                          value={config.domain ?? ''}
                          onChange={(e) => setConfig({ ...config, domain: e.currentTarget.value })}
                        />
                      )}
                    </SimpleGrid>
                    <SimpleGrid cols={{ base: 2, sm: 4 }}>
                      <NumberInput
                        label="پورت Web UI"
                        value={config.webUiPort}
                        min={1}
                        max={65535}
                        onChange={(v) => setConfig({ ...config, webUiPort: Number(v) || 5002 })}
                      />
                      <NumberInput
                        label="پورت Web API"
                        value={config.webApiPort}
                        min={1}
                        max={65535}
                        onChange={(v) => setConfig({ ...config, webApiPort: Number(v) || 5000 })}
                      />
                      <NumberInput
                        label="پورت SQL Server"
                        value={config.sqlServerPort}
                        min={1}
                        max={65535}
                        onChange={(v) => setConfig({ ...config, sqlServerPort: Number(v) || 1433 })}
                      />
                      <NumberInput
                        label="پورت Seq"
                        value={config.seqPort}
                        min={1}
                        max={65535}
                        onChange={(v) => setConfig({ ...config, seqPort: Number(v) || 8081 })}
                      />
                    </SimpleGrid>
                    <SimpleGrid cols={{ base: 1, sm: 3 }}>
                      <TextInput
                        label="Bind IP برای Web UI"
                        className="ltr-input"
                        value={config.webUiBindIp}
                        onChange={(e) =>
                          setConfig({ ...config, webUiBindIp: e.currentTarget.value })
                        }
                      />
                      <TextInput
                        label="Bind IP برای SQL Server (امن: 127.0.0.1)"
                        className="ltr-input"
                        value={config.sqlServerBindIp}
                        onChange={(e) =>
                          setConfig({ ...config, sqlServerBindIp: e.currentTarget.value })
                        }
                      />
                      <TextInput
                        label="Bind IP برای Seq (امن: 127.0.0.1)"
                        className="ltr-input"
                        value={config.seqBindIp}
                        onChange={(e) => setConfig({ ...config, seqBindIp: e.currentTarget.value })}
                      />
                    </SimpleGrid>
                  </Stack>
                </Accordion.Panel>
              </Accordion.Item>

              <Accordion.Item value="database">
                <Accordion.Control>دیتابیس، ذخیره‌سازی و محیط اجرا</Accordion.Control>
                <Accordion.Panel>
                  <Stack gap="sm">
                    <SimpleGrid cols={{ base: 1, sm: 3 }}>
                      <TextInput
                        label="نام دیتابیس"
                        className="ltr-input"
                        value={config.sqlServerDatabase}
                        onChange={(e) =>
                          setConfig({ ...config, sqlServerDatabase: e.currentTarget.value })
                        }
                      />
                      <Select
                        label="نسخه SQL Server PID"
                        value={config.sqlServerPid}
                        onChange={(v) => setConfig({ ...config, sqlServerPid: v || 'Express' })}
                        data={[
                          { value: 'Express', label: 'Express (رایگان برای تولید، سقف ۵۰ گیگ)' },
                          { value: 'Developer', label: 'Developer (فقط توسعه/تست)' },
                        ]}
                      />
                      <Select
                        label="ASPNETCORE_ENVIRONMENT"
                        value={config.aspnetEnvironment}
                        onChange={(v) =>
                          setConfig({ ...config, aspnetEnvironment: v || 'Production' })
                        }
                        data={[
                          { value: 'Production', label: 'Production (توصیه‌شده)' },
                          { value: 'Development', label: 'Development (فعال‌سازی Swagger)' },
                        ]}
                      />
                    </SimpleGrid>
                    <SimpleGrid cols={{ base: 1, sm: 2 }}>
                      <TextInput
                        label="مسیر میزبان فایل‌های آپلود (/app/wwwroot/uploads)"
                        className="ltr-input"
                        value={config.uploadsHostPath}
                        onChange={(e) =>
                          setConfig({ ...config, uploadsHostPath: e.currentTarget.value })
                        }
                        rightSection={
                          <Button variant="subtle" size="compact-xs" onClick={pickUploadsDir}>
                            <IconFolder size={16} />
                          </Button>
                        }
                      />
                      <PasswordInput
                        label="رمز سفارشی SQL Server (خالی = تولید تصادفی امن)"
                        className="ltr-input"
                        value={config.overrideSqlPassword ?? ''}
                        onChange={(e) =>
                          setConfig({
                            ...config,
                            overrideSqlPassword: e.currentTarget.value || null,
                          })
                        }
                      />
                    </SimpleGrid>
                    <Text size="xs" c="dimmed">
                      توجه: سرویس لاگ‌گیری Seq همیشه به‌صورت بلادرنگ نصب می‌شود (بدون حجم ماندگار
                      /data). کلید JWT در اولین نصب به‌صورت امن تولید شده و در آپدیت‌های بعدی تغییر
                      نمی‌کند تا احراز هویت دومرحله‌ای کاربران حفظ شود.
                    </Text>
                  </Stack>
                </Accordion.Panel>
              </Accordion.Item>

              <Accordion.Item value="registry">
                <Accordion.Control>رجیستری GHCR، میرور و پراکسی</Accordion.Control>
                <Accordion.Panel>
                  <SimpleGrid cols={{ base: 1, sm: 2 }}>
                    <TextInput
                      label="آدرس رجیستری Docker"
                      className="ltr-input"
                      value={config.dockerRegistry}
                      onChange={(e) =>
                        setConfig({ ...config, dockerRegistry: e.currentTarget.value })
                      }
                    />
                    <TextInput
                      label="تگ ایمیج برنامه"
                      className="ltr-input"
                      value={config.appImageTag}
                      onChange={(e) => setConfig({ ...config, appImageTag: e.currentTarget.value })}
                    />
                    <TextInput
                      label="HTTP Proxy (اختیاری)"
                      placeholder="http://127.0.0.1:7890"
                      className="ltr-input"
                      value={config.httpProxy}
                      onChange={(e) => setConfig({ ...config, httpProxy: e.currentTarget.value })}
                    />
                    <TextInput
                      label="HTTPS Proxy (اختیاری)"
                      placeholder="http://127.0.0.1:7890"
                      className="ltr-input"
                      value={config.httpsProxy}
                      onChange={(e) => setConfig({ ...config, httpsProxy: e.currentTarget.value })}
                    />
                  </SimpleGrid>
                </Accordion.Panel>
              </Accordion.Item>
            </Accordion>
          )}

          <Group justify="space-between">
            <Button
              variant="light"
              color="red"
              disabled={running}
              leftSection={<IconTrash size={16} />}
              onClick={() => setCleanupOpen(true)}
            >
              پاکسازی برای نصب تازه
            </Button>
            <Group>
              {running && (
                <Button
                  size="md"
                  color="red"
                  loading={stopping}
                  leftSection={<IconPlayerStop size={18} />}
                  onClick={handleStopInstall}
                >
                  توقف عملیات
                </Button>
              )}
              <Button
                size="md"
                loading={running}
                disabled={!prereqs?.dockerInstalled || !prereqs?.dockerRunning}
                leftSection={<IconPlayerPlay size={18} />}
                onClick={handleInstall}
              >
                شروع نصب و راه‌اندازی
              </Button>
            </Group>
          </Group>
        </Stack>
      </Card>

      <CleanupModal
        opened={cleanupOpen}
        onClose={() => setCleanupOpen(false)}
        projectPath={config.projectPath}
        onCompleted={() => {
          setReport(null);
          setProgress(0);
        }}
      />

      <LogConsole logs={logs} percent={progress} active={running || busyPrereq !== null} />

      {report && (
        <Stack gap="md">
          {report.warnings.length > 0 && (
            <Alert color="orange" title="هشدارهای پس از نصب" icon={<IconAlertTriangle size={18} />}>
              <Stack gap={4}>
                {report.warnings.map((w, i) => (
                  <Text size="sm" key={i}>
                    • {w}
                  </Text>
                ))}
              </Stack>
            </Alert>
          )}
          <CredentialsCard credentials={report.credentials} />
        </Stack>
      )}
    </Stack>
  );
}

function PrereqTile({
  label,
  ok,
  detail,
  tooltip,
  action,
}: {
  label: string;
  ok: boolean;
  detail: string;
  tooltip?: string;
  action?: ReactNode;
}) {
  return (
    <Card withBorder padding="sm">
      <Stack gap={4}>
        <Group gap="sm" wrap="nowrap">
          <ThemeIcon color={ok ? 'teal' : 'red'} variant="light" radius="xl">
            {ok ? <IconCheck size={16} /> : <IconX size={16} />}
          </ThemeIcon>
          <div style={{ minWidth: 0 }}>
            <Text size="sm" fw={600}>
              {label}
            </Text>
            {tooltip ? (
              <Tooltip label={tooltip} withArrow>
                <Text size="xs" c="dimmed" className="ltr-text" truncate>
                  {detail}
                </Text>
              </Tooltip>
            ) : (
              <Text size="xs" c="dimmed" className="ltr-text" truncate>
                {detail}
              </Text>
            )}
          </div>
        </Group>
        {action}
      </Stack>
    </Card>
  );
}
