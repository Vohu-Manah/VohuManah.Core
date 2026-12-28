import { useCallback, useEffect, useState } from 'react';
import {
  Badge,
  Box,
  Button,
  Card,
  Group,
  Select,
  SimpleGrid,
  Stack,
  Switch,
  Table,
  Text,
  Title,
} from '@mantine/core';
import {
  IconPlayerPlay,
  IconPlayerStop,
  IconRefresh,
  IconReload,
  IconTerminal2,
  IconTrash,
} from '@tabler/icons-react';
import { notifications } from '@mantine/notifications';
import type { MonitorSnapshot } from '@/app/models/installer';
import { installerApi } from '@/app/services/installerApi';
import { CleanupModal } from '@/app/components/CleanupModal';

export function DashboardPage({ projectPath }: { projectPath: string }) {
  const [snapshot, setSnapshot] = useState<MonitorSnapshot | null>(null);
  const [autoRefresh, setAutoRefresh] = useState(true);
  const [loading, setLoading] = useState(false);
  const [busyAction, setBusyAction] = useState<string | null>(null);
  const [logService, setLogService] = useState('web-api');
  const [logs, setLogs] = useState('');
  const [cleanupOpen, setCleanupOpen] = useState(false);

  const refresh = useCallback(async () => {
    setLoading(true);
    try {
      const snap = await installerApi.getMonitor(projectPath);
      setSnapshot(snap);
    } catch (err) {
      notifications.show({ title: 'خطا در دریافت وضعیت', message: String(err), color: 'red' });
    } finally {
      setLoading(false);
    }
  }, [projectPath]);

  useEffect(() => {
    refresh();
  }, [refresh]);

  useEffect(() => {
    if (!autoRefresh) return;
    const id = setInterval(() => {
      installerApi
        .getMonitor(projectPath)
        .then(setSnapshot)
        .catch(() => {});
    }, 2000);
    return () => clearInterval(id);
  }, [autoRefresh, projectPath]);

  const handleAction = async (action: string) => {
    setBusyAction(action);
    try {
      const msg = await installerApi.runServiceAction(projectPath, action);
      notifications.show({ title: 'انجام شد', message: msg, color: 'teal' });
      await refresh();
    } catch (err) {
      notifications.show({ title: 'خطا در عملیات', message: String(err), color: 'red' });
    } finally {
      setBusyAction(null);
    }
  };

  const loadLogs = async () => {
    try {
      const txt = await installerApi.getLogs(projectPath, logService, 180);
      setLogs(txt || '(خروجی خالی است)');
    } catch (err) {
      notifications.show({ title: 'خطا در خواندن لاگ', message: String(err), color: 'red' });
    }
  };

  return (
    <Stack gap="lg">
      <Group justify="space-between" align="flex-end">
        <div>
          <Title order={2}>وضعیت سلامت، مانیتورینگ و منابع</Title>
          <Text c="dimmed" size="sm">
            پایش زنده کانتینرها، مصرف CPU/حافظه/شبکه/دیسک، حجم‌ها و endpoint سلامت بک‌اند.
          </Text>
        </div>
        <Group>
          <Switch
            label="بروزرسانی زنده (هر ۲ ثانیه)"
            checked={autoRefresh}
            onChange={(e) => setAutoRefresh(e.currentTarget.checked)}
          />
          <Button
            variant="light"
            loading={loading}
            leftSection={<IconRefresh size={16} />}
            onClick={refresh}
          >
            تازه‌سازی
          </Button>
        </Group>
      </Group>

      <Group>
        <Button
          color="teal"
          leftSection={<IconPlayerPlay size={16} />}
          loading={busyAction === 'start'}
          onClick={() => handleAction('start')}
        >
          شروع سرویس‌ها
        </Button>
        <Button
          color="blue"
          leftSection={<IconReload size={16} />}
          loading={busyAction === 'restart'}
          onClick={() => handleAction('restart')}
        >
          راه‌اندازی مجدد
        </Button>
        <Button
          color="orange"
          variant="light"
          leftSection={<IconPlayerStop size={16} />}
          loading={busyAction === 'stop'}
          onClick={() => handleAction('stop')}
        >
          توقف سرویس‌ها
        </Button>
        <Button
          color="red"
          variant="light"
          leftSection={<IconTrash size={16} />}
          onClick={() => setCleanupOpen(true)}
        >
          پاکسازی برای نصب تازه
        </Button>
      </Group>

      <CleanupModal
        opened={cleanupOpen}
        onClose={() => setCleanupOpen(false)}
        projectPath={projectPath}
        onCompleted={() => refresh()}
      />

      {snapshot && (
        <SimpleGrid cols={{ base: 1, sm: 3 }}>
          <Card withBorder padding="md">
            <Text size="xs" c="dimmed">
              سلامت بک‌اند (GET /health)
            </Text>
            <Group mt="xs" justify="space-between">
              <Badge
                size="lg"
                color={
                  snapshot.apiHealth.statusCode === 200
                    ? 'teal'
                    : snapshot.apiHealth.reachable
                      ? 'orange'
                      : 'red'
                }
              >
                {snapshot.apiHealth.overallStatus}
              </Badge>
              <Text size="xs" className="ltr-text" c="dimmed">
                HTTP {snapshot.apiHealth.statusCode ?? '-'}
              </Text>
            </Group>
          </Card>

          <Card withBorder padding="md">
            <Text size="xs" c="dimmed">
              کانتینرهای فعال
            </Text>
            <Text fw={700} size="xl" mt="xs">
              {snapshot.containers.filter((c) => c.state === 'running').length} /{' '}
              {snapshot.containers.length}
            </Text>
          </Card>

          <Card withBorder padding="md">
            <Text size="xs" c="dimmed">
              فضای فایل‌های آپلود میزبان
            </Text>
            <Text fw={700} size="xl" mt="xs">
              {snapshot.uploadsSizeMb.toFixed(2)} MB
            </Text>
            <Text size="xs" c="dimmed" className="ltr-text" truncate>
              {snapshot.uploadsHostPath}
            </Text>
          </Card>
        </SimpleGrid>
      )}

      <Card withBorder padding="md">
        <Title order={4} mb="sm">
          کانتینرها و وضعیت سلامت
        </Title>
        <Table.ScrollContainer minWidth={560}>
          <Table striped highlightOnHover>
            <Table.Thead>
              <Table.Tr>
                <Table.Th>سرویس</Table.Th>
                <Table.Th>نام کانتینر</Table.Th>
                <Table.Th>وضعیت</Table.Th>
                <Table.Th>سلامت</Table.Th>
                <Table.Th>پورت‌ها</Table.Th>
              </Table.Tr>
            </Table.Thead>
            <Table.Tbody>
              {(snapshot?.containers ?? []).length === 0 ? (
                <Table.Tr>
                  <Table.Td colSpan={5}>
                    <Text c="dimmed" ta="center">
                      کانتینری برای این پروژه یافت نشد.
                    </Text>
                  </Table.Td>
                </Table.Tr>
              ) : (
                snapshot?.containers.map((c) => (
                  <Table.Tr key={c.name}>
                    <Table.Td>{c.service}</Table.Td>
                    <Table.Td className="ltr-text">{c.name}</Table.Td>
                    <Table.Td className="ltr-text">{c.status}</Table.Td>
                    <Table.Td>
                      <Badge
                        color={
                          c.health === 'healthy'
                            ? 'teal'
                            : c.health === 'starting'
                              ? 'yellow'
                              : c.health === 'unhealthy'
                                ? 'red'
                                : 'gray'
                        }
                        variant="light"
                      >
                        {c.health}
                      </Badge>
                    </Table.Td>
                    <Table.Td className="ltr-text">{c.ports || '-'}</Table.Td>
                  </Table.Tr>
                ))
              )}
            </Table.Tbody>
          </Table>
        </Table.ScrollContainer>
      </Card>

      <SimpleGrid cols={{ base: 1, lg: 2 }}>
        <Card withBorder padding="md">
          <Title order={4} mb="sm">
            مصرف منابع (زنده)
          </Title>
          <Table.ScrollContainer minWidth={420}>
            <Table striped>
              <Table.Thead>
                <Table.Tr>
                  <Table.Th>کانتینر</Table.Th>
                  <Table.Th>CPU</Table.Th>
                  <Table.Th>حافظه</Table.Th>
                  <Table.Th>شبکه</Table.Th>
                  <Table.Th>دیسک</Table.Th>
                </Table.Tr>
              </Table.Thead>
              <Table.Tbody>
                {(snapshot?.stats ?? []).map((s) => (
                  <Table.Tr key={s.name}>
                    <Table.Td className="ltr-text">{s.name}</Table.Td>
                    <Table.Td className="ltr-text">{s.cpuPercent}</Table.Td>
                    <Table.Td className="ltr-text">
                      {s.memUsage} ({s.memPercent})
                    </Table.Td>
                    <Table.Td className="ltr-text">{s.netIo}</Table.Td>
                    <Table.Td className="ltr-text">{s.blockIo}</Table.Td>
                  </Table.Tr>
                ))}
              </Table.Tbody>
            </Table>
          </Table.ScrollContainer>
        </Card>

        <Card withBorder padding="md">
          <Title order={4} mb="sm">
            وضعیت حجم‌های ماندگار (Volumes)
          </Title>
          <Table.ScrollContainer minWidth={360}>
            <Table striped>
              <Table.Thead>
                <Table.Tr>
                  <Table.Th>نام Volume</Table.Th>
                  <Table.Th>حجم</Table.Th>
                  <Table.Th>درایور</Table.Th>
                </Table.Tr>
              </Table.Thead>
              <Table.Tbody>
                {(snapshot?.volumes ?? []).length === 0 ? (
                  <Table.Tr>
                    <Table.Td colSpan={3}>
                      <Text c="dimmed" ta="center">
                        هنوز حجمی ثبت نشده است.
                      </Text>
                    </Table.Td>
                  </Table.Tr>
                ) : (
                  snapshot?.volumes.map((v) => (
                    <Table.Tr key={v.name}>
                      <Table.Td className="ltr-text">{v.name}</Table.Td>
                      <Table.Td className="ltr-text">{v.size}</Table.Td>
                      <Table.Td className="ltr-text">{v.driver}</Table.Td>
                    </Table.Tr>
                  ))
                )}
              </Table.Tbody>
            </Table>
          </Table.ScrollContainer>
        </Card>
      </SimpleGrid>

      <Card withBorder padding="md">
        <Group justify="space-between" mb="sm">
          <Title order={4}>لاگ سرویس‌ها</Title>
          <Group>
            <Select
              value={logService}
              onChange={(v) => setLogService(v || 'web-api')}
              data={[
                { value: 'web-api', label: 'web-api' },
                { value: 'web-ui', label: 'web-ui' },
                { value: 'sql-server', label: 'sql-server' },
                { value: 'seq', label: 'seq' },
                { value: 'caddy', label: 'caddy' },
                { value: 'all', label: 'همه سرویس‌ها' },
              ]}
            />
            <Button
              variant="light"
              leftSection={<IconTerminal2 size={16} />}
              onClick={loadLogs}
            >
              دریافت لاگ
            </Button>
          </Group>
        </Group>
        <Box className="log-console">{logs || 'برای مشاهده لاگ‌ها روی «دریافت لاگ» کلیک کنید.'}</Box>
      </Card>
    </Stack>
  );
}
