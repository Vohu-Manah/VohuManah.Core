import { useState } from 'react';
import {
  ActionIcon,
  Alert,
  Anchor,
  Badge,
  Button,
  Card,
  Code,
  Group,
  SimpleGrid,
  Stack,
  Text,
  Tooltip,
} from '@mantine/core';
import {
  IconCheck,
  IconCopy,
  IconDeviceFloppy,
  IconEye,
  IconEyeOff,
  IconExternalLink,
  IconInfoCircle,
} from '@tabler/icons-react';
import { save } from '@tauri-apps/plugin-dialog';
import { writeText } from '@tauri-apps/plugin-clipboard-manager';
import { openUrl } from '@tauri-apps/plugin-opener';
import { notifications } from '@mantine/notifications';
import type { CredentialsSummary } from '@/app/models/installer';
import { installerApi } from '@/app/services/installerApi';

interface CredentialsCardProps {
  credentials: CredentialsSummary;
}

export function CredentialsCard({ credentials }: CredentialsCardProps) {
  const [revealSql, setRevealSql] = useState(false);
  const [copiedKey, setCopiedKey] = useState<string | null>(null);

  const copyValue = async (key: string, value: string) => {
    try {
      await writeText(value);
      setCopiedKey(key);
      setTimeout(() => setCopiedKey(null), 1600);
      notifications.show({ message: 'در حافظه کپی شد.', color: 'teal' });
    } catch {
      notifications.show({ message: 'کپی کردن انجام نشد.', color: 'red' });
    }
  };

  const handleSaveReport = async () => {
    try {
      const target = await save({
        defaultPath: 'install-report.txt',
        filters: [{ name: 'Text Report', extensions: ['txt'] }],
      });
      if (!target) return;
      const note = await installerApi.saveCredentialsReport(credentials, target);
      notifications.show({
        title: 'گزارش ذخیره شد',
        message: note,
        color: 'teal',
      });
    } catch (err) {
      notifications.show({
        title: 'خطا در ذخیره گزارش',
        message: String(err),
        color: 'red',
      });
    }
  };

  return (
    <Card withBorder padding="lg" radius="md">
      <Stack gap="md">
        <Group justify="space-between" align="center">
          <Group gap="xs">
            <Text fw={700} size="lg">
              اطلاعات دسترسی و اعتبارنامه‌ها
            </Text>
            {credentials.usedLocalBuildFallback && (
              <Badge color="orange" variant="light">
                ساخته‌شده روی میزبان (Fallback)
              </Badge>
            )}
          </Group>
          <Button
            variant="light"
            leftSection={<IconDeviceFloppy size={16} />}
            onClick={handleSaveReport}
          >
            ذخیره گزارش امن (.txt)
          </Button>
        </Group>

        <Alert color="blue" icon={<IconInfoCircle size={18} />}>
          پس از اولین ورود با کاربر پیش‌فرض <b>admin</b> و رمز <b>1234</b>، سامانه تغییر رمز عبور را
          الزامی می‌کند. رمز عبور SQL Server به‌صورت تصادفی تولید شده است و در هیچ‌جای سورس ذخیره
          نمی‌شود.
        </Alert>

        <SimpleGrid cols={{ base: 1, sm: 2 }} spacing="md">
          <Card withBorder padding="sm" bg="var(--mantine-color-default-hover)">
            <Stack gap={6}>
              <Text size="xs" c="dimmed">
                آدرس‌های دسترسی سامانه وب
              </Text>
              {credentials.accessUrls.map((url) => {
                const clickable = url.startsWith('http') && !url.includes('(');
                return (
                  <Group key={url} gap="xs" justify="space-between" wrap="nowrap">
                    {clickable ? (
                      <Anchor
                        size="sm"
                        className="ltr-text"
                        onClick={() => openUrl(url)}
                        style={{ cursor: 'pointer' }}
                      >
                        {url} <IconExternalLink size={12} />
                      </Anchor>
                    ) : (
                      <Text size="sm" className="ltr-text">
                        {url}
                      </Text>
                    )}
                    <ActionIcon
                      variant="subtle"
                      onClick={() => copyValue(url, url.split(' ')[0])}
                    >
                      {copiedKey === url ? <IconCheck size={14} /> : <IconCopy size={14} />}
                    </ActionIcon>
                  </Group>
                );
              })}
            </Stack>
          </Card>

          <Card withBorder padding="sm" bg="var(--mantine-color-default-hover)">
            <Stack gap={6}>
              <Text size="xs" c="dimmed">
                ورود مدیر سامانه (پیش‌فرض)
              </Text>
              <Group justify="space-between">
                <Text size="sm">نام کاربری:</Text>
                <Code className="ltr-text">{credentials.adminUsername}</Code>
              </Group>
              <Group justify="space-between">
                <Text size="sm">رمز عبور اولیه:</Text>
                <Group gap={4}>
                  <Code className="ltr-text">{credentials.adminDefaultPassword}</Code>
                  <ActionIcon
                    variant="subtle"
                    onClick={() => copyValue('admin-pw', credentials.adminDefaultPassword)}
                  >
                    {copiedKey === 'admin-pw' ? <IconCheck size={14} /> : <IconCopy size={14} />}
                  </ActionIcon>
                </Group>
              </Group>
            </Stack>
          </Card>

          <Card withBorder padding="sm" bg="var(--mantine-color-default-hover)">
            <Stack gap={6}>
              <Text size="xs" c="dimmed">
                SQL Server 2025 ({credentials.databaseName})
              </Text>
              <Group justify="space-between">
                <Text size="sm">کاربر:</Text>
                <Code className="ltr-text">{credentials.sqlUser}</Code>
              </Group>
              <Group justify="space-between" wrap="nowrap">
                <Text size="sm">رمز عبور:</Text>
                <Group gap={4} wrap="nowrap">
                  <Code className="ltr-text">
                    {revealSql ? credentials.sqlPassword : '••••••••••••••••••••'}
                  </Code>
                  <Tooltip label={revealSql ? 'مخفی کردن' : 'نمایش'}>
                    <ActionIcon variant="subtle" onClick={() => setRevealSql((v) => !v)}>
                      {revealSql ? <IconEyeOff size={15} /> : <IconEye size={15} />}
                    </ActionIcon>
                  </Tooltip>
                  <ActionIcon
                    variant="subtle"
                    onClick={() => copyValue('sql-pw', credentials.sqlPassword)}
                  >
                    {copiedKey === 'sql-pw' ? <IconCheck size={14} /> : <IconCopy size={14} />}
                  </ActionIcon>
                </Group>
              </Group>
            </Stack>
          </Card>

          <Card withBorder padding="sm" bg="var(--mantine-color-default-hover)">
            <Stack gap={6}>
              <Text size="xs" c="dimmed">
                امنیت و ذخیره‌سازی
              </Text>
              <Group justify="space-between">
                <Text size="sm">کلید JWT:</Text>
                <Badge color={credentials.jwtSecretSet ? 'teal' : 'red'} variant="light">
                  {credentials.jwtSecretSet ? 'تولید امن (۵۱۲ بیت)' : 'تنظیم نشده'}
                </Badge>
              </Group>
              <Group justify="space-between" wrap="nowrap">
                <Text size="sm">مسیر آپلودها:</Text>
                <Code className="ltr-text">{credentials.uploadsHostPath}</Code>
              </Group>
              <Text size="xs" c="dimmed">
                {credentials.envPermissionsNote}
              </Text>
            </Stack>
          </Card>
        </SimpleGrid>
      </Stack>
    </Card>
  );
}
