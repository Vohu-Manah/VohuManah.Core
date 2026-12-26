import { useCallback, useEffect, useState } from 'react';
import {
  ActionIcon,
  Alert,
  Button,
  Card,
  Code,
  Group,
  Stack,
  Table,
  Text,
  TextInput,
  Title,
} from '@mantine/core';
import {
  IconCopy,
  IconEye,
  IconEyeOff,
  IconFolder,
  IconRefresh,
  IconShieldLock,
} from '@tabler/icons-react';
import { open } from '@tauri-apps/plugin-dialog';
import { writeText } from '@tauri-apps/plugin-clipboard-manager';
import { notifications } from '@mantine/notifications';
import type { StoredEnvView } from '@/app/models/installer';
import { installerApi } from '@/app/services/installerApi';

const SENSITIVE_KEYS = ['PASSWORD', 'SECRET', 'TOKEN', 'KEY'];

export function SettingsPage({
  projectPath,
  setProjectPath,
}: {
  projectPath: string;
  setProjectPath: (p: string) => void;
}) {
  const [envView, setEnvView] = useState<StoredEnvView | null>(null);
  const [showSecrets, setShowSecrets] = useState(false);

  const loadEnv = useCallback(async () => {
    try {
      const data = await installerApi.loadEnvView(projectPath);
      setEnvView(data);
    } catch (err) {
      notifications.show({ title: 'خطا در خواندن .env', message: String(err), color: 'red' });
    }
  }, [projectPath]);

  useEffect(() => {
    loadEnv();
  }, [loadEnv]);

  const pickProject = async () => {
    const selected = await open({ directory: true, multiple: false });
    if (typeof selected === 'string') setProjectPath(selected);
  };

  const copy = async (val: string) => {
    await writeText(val);
    notifications.show({ message: 'کپی شد.', color: 'teal' });
  };

  return (
    <Stack gap="lg">
      <div>
        <Title order={2}>تنظیمات و مشاهده امن docker/.env</Title>
        <Text c="dimmed" size="sm">
          مسیر فعال پروژه را مدیریت کنید و مقادیر ثبت‌شده در فایل .env را به‌صورت امن مشاهده نمایید.
        </Text>
      </div>

      <Card withBorder padding="md">
        <Group align="flex-end">
          <TextInput
            label="مسیر پروژه VohuManah.Core"
            className="ltr-input"
            style={{ flex: 1 }}
            value={projectPath}
            onChange={(e) => setProjectPath(e.currentTarget.value)}
            rightSection={
              <Button variant="subtle" size="compact-xs" onClick={pickProject}>
                <IconFolder size={16} />
              </Button>
            }
          />
          <Button variant="light" leftSection={<IconRefresh size={16} />} onClick={loadEnv}>
            بازخوانی
          </Button>
        </Group>
      </Card>

      {envView && (
        <Card withBorder padding="md">
          <Stack gap="sm">
            <Group justify="space-between">
              <Group gap="xs">
                <IconShieldLock size={18} />
                <Text fw={600} className="ltr-text">
                  {envView.path}
                </Text>
              </Group>
              <Button
                size="xs"
                variant="subtle"
                leftSection={showSecrets ? <IconEyeOff size={14} /> : <IconEye size={14} />}
                onClick={() => setShowSecrets((v) => !v)}
              >
                {showSecrets ? 'مخفی کردن رمزها' : 'نمایش رمزها'}
              </Button>
            </Group>

            <Alert color="blue" variant="light">
              {envView.permissionsNote}
            </Alert>

            <Table striped>
              <Table.Thead>
                <Table.Tr>
                  <Table.Th>کلید</Table.Th>
                  <Table.Th>مقدار</Table.Th>
                  <Table.Th style={{ width: 60 }}></Table.Th>
                </Table.Tr>
              </Table.Thead>
              <Table.Tbody>
                {Object.entries(envView.entries).map(([k, v]) => {
                  const isSecret = SENSITIVE_KEYS.some((s) => k.toUpperCase().includes(s));
                  return (
                    <Table.Tr key={k}>
                      <Table.Td className="ltr-text">{k}</Table.Td>
                      <Table.Td className="ltr-text">
                        <Code>
                          {isSecret && !showSecrets && v
                            ? '••••••••••••••••'
                            : v || '(خالی)'}
                        </Code>
                      </Table.Td>
                      <Table.Td>
                        <ActionIcon variant="subtle" onClick={() => copy(v)} disabled={!v}>
                          <IconCopy size={14} />
                        </ActionIcon>
                      </Table.Td>
                    </Table.Tr>
                  );
                })}
              </Table.Tbody>
            </Table>
          </Stack>
        </Card>
      )}
    </Stack>
  );
}
