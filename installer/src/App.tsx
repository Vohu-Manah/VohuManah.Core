import { useEffect, useState } from 'react';
import {
  ActionIcon,
  AppShell,
  Badge,
  Group,
  Image,
  NavLink,
  ScrollArea,
  Stack,
  Text,
  useMantineColorScheme,
} from '@mantine/core';
import {
  IconActivityHeartbeat,
  IconCloudDownload,
  IconDatabaseExport,
  IconMoon,
  IconRocket,
  IconSettings,
  IconShieldCheck,
  IconSun,
} from '@tabler/icons-react';
import type { InstallConfig, SystemInfo } from '@/app/models/installer';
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

export default function App() {
  const { colorScheme, toggleColorScheme } = useMantineColorScheme();
  const [activeTab, setActiveTab] = useState<TabKey>('setup');
  const [systemInfo, setSystemInfo] = useState<SystemInfo | null>(null);
  const [config, setConfig] = useState<InstallConfig | null>(null);

  useEffect(() => {
    Promise.all([installerApi.getSystemInfo(), installerApi.getDefaultConfig()])
      .then(([sys, cfg]) => {
        setSystemInfo(sys);
        setConfig(cfg);
      })
      .catch(() => {});
  }, []);

  const projectPath = config?.projectPath ?? '';

  return (
    <AppShell
      header={{ height: 64 }}
      navbar={{ width: 250, breakpoint: 'sm' }}
      padding="lg"
    >
      <AppShell.Header>
        <Group h="100%" px="lg" justify="space-between">
          <Group gap="sm">
            <Image src="/vohumanah-logo.png" h={34} w="auto" fit="contain" alt="VohuManah" />
            <div>
              <Text fw={700} size="md" lh={1.2}>
                نصب‌کننده وُهُومَنَهْ
              </Text>
              <Text size="xs" c="dimmed" lh={1.2}>
                مدیریت مولتی‌پلتفرم سامانه کتابخانه دیجیتال
              </Text>
            </div>
          </Group>
          <Group gap="sm">
            <Badge variant="light" color="blue">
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
