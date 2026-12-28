import { useCallback, useEffect, useState } from 'react';
import {
  ActionIcon,
  AppShell,
  Badge,
  Button,
  Group,
  Image,
  NavLink,
  ScrollArea,
  Stack,
  Text,
  Tooltip,
  useMantineColorScheme,
} from '@mantine/core';
import {
  IconActivityHeartbeat,
  IconCloudDownload,
  IconDatabaseExport,
  IconExternalLink,
  IconMoon,
  IconRocket,
  IconSettings,
  IconShieldCheck,
  IconSun,
} from '@tabler/icons-react';
import { openUrl } from '@tauri-apps/plugin-opener';
import { notifications } from '@mantine/notifications';
import type { ContainerStatus, InstallConfig, SystemInfo } from '@/app/models/installer';
import { installerApi } from '@/app/services/installerApi';
import { SetupWizardPage } from '@/app/pages/SetupWizardPage';
import { DashboardPage } from '@/app/pages/DashboardPage';
import { BackupPage } from '@/app/pages/BackupPage';
import { DomainSslPage } from '@/app/pages/DomainSslPage';
import { UpdatesPage } from '@/app/pages/UpdatesPage';
import { SettingsPage } from '@/app/pages/SettingsPage';

type TabKey = 'setup' | 'dashboard' | 'backup' | 'ssl' | 'updates' | 'settings';

const NAV_ITEMS: Array<{ key: TabKey; label: string; icon: typeof IconRocket }> = [
  { key: 'setup', label: 'نصب و راه‌اندازی', icon: IconRocket },
  { key: 'dashboard', label: 'سلامت و مانیتورینگ', icon: IconActivityHeartbeat },
  { key: 'backup', label: 'بکاپ و بازگردانی', icon: IconDatabaseExport },
  { key: 'ssl', label: 'دامنه و SSL', icon: IconShieldCheck },
  { key: 'updates', label: 'بروزرسانی و Rollback', icon: IconCloudDownload },
  { key: 'settings', label: 'تنظیمات و .env', icon: IconSettings },
];

function isServiceReady(containers: ContainerStatus[], service: string): boolean {
  const found = containers.find((c) => c.service === service);
  return Boolean(found && found.state === 'running' && found.health === 'healthy');
}

export default function App() {
  const { colorScheme, toggleColorScheme } = useMantineColorScheme();
  const [activeTab, setActiveTab] = useState<TabKey>('setup');
  const [systemInfo, setSystemInfo] = useState<SystemInfo | null>(null);
  const [config, setConfig] = useState<InstallConfig | null>(null);
  const [httpsActive, setHttpsActive] = useState(false);
  const [webUiReady, setWebUiReady] = useState(false);

  useEffect(() => {
    Promise.all([installerApi.getSystemInfo(), installerApi.getDefaultConfig()])
      .then(([sys, cfg]) => {
        setSystemInfo(sys);
        setConfig(cfg);
      })
      .catch(() => {});
  }, []);

  const projectPath = config?.projectPath ?? '';

  const refreshHttpsFlag = useCallback(() => {
    if (!projectPath) return;
    installerApi
      .loadEnvView(projectPath)
      .then((view) => {
        setHttpsActive(view.entries['COOKIE_SECURE'] === '1');
      })
      .catch(() => {});
  }, [projectPath]);

  useEffect(() => {
    refreshHttpsFlag();
  }, [refreshHttpsFlag, activeTab]);

  const checkStackReady = useCallback(() => {
    if (!projectPath) {
      setWebUiReady(false);
      return;
    }
    installerApi
      .getMonitor(projectPath)
      .then((snap) => {
        const apiOk = isServiceReady(snap.containers, 'web-api');
        const uiOk = isServiceReady(snap.containers, 'web-ui');
        setWebUiReady(apiOk && uiOk);
      })
      .catch(() => {
        setWebUiReady(false);
      });
  }, [projectPath]);

  useEffect(() => {
    checkStackReady();
    if (!projectPath) return;
    const id = setInterval(checkStackReady, 5000);
    return () => clearInterval(id);
  }, [checkStackReady, projectPath, activeTab]);

  const localIp = systemInfo?.recommendedLanIp || config?.lanIp || '127.0.0.1';
  const webUiUrl = (() => {
    const port = config?.webUiPort ?? 5002;
    const httpsPort = config?.httpsPort ?? 443;
    if (httpsActive) {
      return httpsPort === 443 ? `https://${localIp}` : `https://${localIp}:${httpsPort}`;
    }
    return `http://${localIp}:${port}`;
  })();

  const handleOpenWebUi = async () => {
    if (!webUiReady) return;
    try {
      await openUrl(webUiUrl);
    } catch (err) {
      notifications.show({
        title: 'خطا در باز کردن مرورگر',
        message: String(err),
        color: 'red',
      });
    }
  };

  return (
    <AppShell
      header={{ height: 64 }}
      navbar={{ width: 240, breakpoint: 'sm' }}
      padding="lg"
    >
      <AppShell.Header>
        <Group h="100%" px="md" justify="space-between" wrap="nowrap" gap="sm">
          <Group gap="sm" wrap="nowrap" style={{ minWidth: 0 }}>
            <Image
              src="/vohumanah-logo.png"
              h={34}
              w="auto"
              fit="contain"
              alt="VohuManah"
              style={{ flexShrink: 0 }}
            />
            <div style={{ minWidth: 0 }}>
              <Text fw={700} size="md" lh={1.2} truncate>
                نصب‌کننده وُهُومَنَهْ
              </Text>
              <Text size="xs" c="dimmed" lh={1.2} truncate>
                مدیریت مولتی‌پلتفرم سامانه کتابخانه دیجیتال
              </Text>
            </div>
          </Group>
          <Group gap="xs" wrap="nowrap" style={{ flexShrink: 0 }}>
            <Tooltip
              label={
                webUiReady
                  ? webUiUrl
                  : 'تا زمانی که کانتینرهای برنامه اجرا و سالم نباشند، این دکمه غیرفعال است.'
              }
              withArrow
            >
              <span>
                <Button
                  variant="light"
                  size="sm"
                  disabled={!webUiReady}
                  leftSection={<IconExternalLink size={16} />}
                  onClick={handleOpenWebUi}
                >
                  باز کردن وب‌اپ ({localIp})
                </Button>
              </span>
            </Tooltip>
            <Badge variant="light" color="blue" style={{ flexShrink: 0 }}>
              Production · SQL Server 2025
            </Badge>
            <ActionIcon
              variant="default"
              size="lg"
              aria-label="تغییر پوسته"
              onClick={() => toggleColorScheme()}
            >
              {colorScheme === 'dark' ? <IconSun size={18} /> : <IconMoon size={18} />}
            </ActionIcon>
          </Group>
        </Group>
      </AppShell.Header>

      <AppShell.Navbar p="md">
        <AppShell.Section grow component={ScrollArea}>
          <Stack gap={6}>
            {NAV_ITEMS.map((item) => {
              const Icon = item.icon;
              return (
                <NavLink
                  key={item.key}
                  active={activeTab === item.key}
                  label={item.label}
                  leftSection={<Icon size={18} />}
                  onClick={() => setActiveTab(item.key)}
                />
              );
            })}
          </Stack>
        </AppShell.Section>
        <AppShell.Section>
          <Text size="xs" c="dimmed" ta="center">
            GPL-3.0 · VohuManah v1.0.0
          </Text>
        </AppShell.Section>
      </AppShell.Navbar>

      <AppShell.Main>
        {!config ? (
          <Text c="dimmed">در حال بارگذاری اطلاعات سیستم...</Text>
        ) : (
          <>
            {activeTab === 'setup' && (
              <SetupWizardPage config={config} setConfig={setConfig} systemInfo={systemInfo} />
            )}
            {activeTab === 'dashboard' && <DashboardPage projectPath={projectPath} />}
            {activeTab === 'backup' && <BackupPage projectPath={projectPath} />}
            {activeTab === 'ssl' && (
              <DomainSslPage
                projectPath={projectPath}
                defaultLanIp={systemInfo?.recommendedLanIp ?? '127.0.0.1'}
              />
            )}
            {activeTab === 'updates' && <UpdatesPage projectPath={projectPath} />}
            {activeTab === 'settings' && (
              <SettingsPage
                projectPath={projectPath}
                setProjectPath={(p) => setConfig({ ...config, projectPath: p })}
              />
            )}
          </>
        )}
      </AppShell.Main>
    </AppShell>
  );
}
