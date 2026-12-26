import { useEffect, useState } from 'react';
import {
  Alert,
  Badge,
  Button,
  Card,
  Checkbox,
  Group,
  SimpleGrid,
  Stack,
  Text,
  TextInput,
  Title,
} from '@mantine/core';
import {
  IconArrowBackUp,
  IconCloudDownload,
  IconRefresh,
} from '@tabler/icons-react';
import { notifications } from '@mantine/notifications';
import type {
  ProgressEvent,
  UpdateApplyResult,
  UpdateCheckResult,
} from '@/app/models/installer';
import { installerApi } from '@/app/services/installerApi';
import { LogConsole } from '@/app/components/LogConsole';

export function UpdatesPage({ projectPath }: { projectPath: string }) {
  const [checkInfo, setCheckInfo] = useState<UpdateCheckResult | null>(null);
  const [checking, setChecking] = useState(false);
  const [applying, setApplying] = useState(false);
  const [backupBefore, setBackupBefore] = useState(true);
  const [applyResult, setApplyResult] = useState<UpdateApplyResult | null>(null);
  const [rollbackRef, setRollbackRef] = useState('');
  const [logs, setLogs] = useState<ProgressEvent[]>([]);
  const [percent, setPercent] = useState(0);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    installerApi
      .onProgress((ev) => {
        if (ev.step.startsWith('update') || ev.step.startsWith('rollback') || ev.step.includes('pull') || ev.step.includes('build')) {
          setPercent(ev.percent);
          setLogs((prev) => [...prev.slice(-150), ev]);
        }
      })
      .then((fn) => {
        unlisten = fn;
      });
    return () => {
      if (unlisten) unlisten();
    };
  }, []);

  const handleCheck = async () => {
    setChecking(true);
    try {
      const res = await installerApi.checkUpdates(projectPath);
      setCheckInfo(res);
    } catch (err) {
      notifications.show({ title: 'خطا در بررسی نسخه جدید', message: String(err), color: 'red' });
    } finally {
      setChecking(false);
    }
  };

  const handleApply = async () => {
    setApplying(true);
    setLogs([]);
    setPercent(5);
    setApplyResult(null);
    try {
      const res = await installerApi.performUpdate(
        projectPath,
        checkInfo?.latestRef,
        backupBefore,
      );
      setApplyResult(res);
      setRollbackRef(res.previousCommit);
      notifications.show({
        title: res.success ? 'ارتقا انجام شد' : 'ارتقا با هشدار',
        message: res.message,
        color: res.success ? 'teal' : 'orange',
      });
    } catch (err) {
      notifications.show({ title: 'خطا در ارتقا', message: String(err), color: 'red' });
    } finally {
      setApplying(false);
    }
  };

  const handleRollback = async () => {
    if (!rollbackRef.trim()) return;
    setApplying(true);
    setLogs([]);
    setPercent(10);
    try {
      const msg = await installerApi.rollbackUpdate(projectPath, rollbackRef.trim());
      notifications.show({ title: 'بازگشت انجام شد', message: msg, color: 'teal' });
    } catch (err) {
      notifications.show({ title: 'خطا در بازگشت', message: String(err), color: 'red' });
    } finally {
      setApplying(false);
    }
  };

  return (
    <Stack gap="lg">
      <div>
        <Title order={2}>بررسی آپدیت و ارتقای ایمیج‌ها</Title>
        <Text c="dimmed" size="sm">
          ابتدا تگ‌های Semver / GitHub Releases بررسی می‌شوند و در صورت نبود تگ، آخرین commit روی
          شاخه master ملاک قرار می‌گیرد. کلید JWT و رمزهای دیتابیس در آپدیت حفظ می‌شوند.
        </Text>
      </div>

      <Card withBorder padding="lg">
        <Stack gap="md">
          <Group justify="space-between">
            <Title order={4}>بررسی نسخه جدید</Title>
            <Button
              loading={checking}
              leftSection={<IconRefresh size={16} />}
              onClick={handleCheck}
            >
              بررسی GitHub
            </Button>
          </Group>

          {checkInfo && (
            <SimpleGrid cols={{ base: 1, sm: 3 }}>
              <Card withBorder padding="sm">
                <Text size="xs" c="dimmed">
                  منبع بررسی
                </Text>
                <Badge mt={4} variant="light">
                  {checkInfo.source}
                </Badge>
              </Card>
              <Card withBorder padding="sm">
                <Text size="xs" c="dimmed">
                  نسخه فعلی
                </Text>
                <Text className="ltr-text" fw={600} mt={4}>
                  {checkInfo.currentRef}
                </Text>
              </Card>
              <Card withBorder padding="sm">
                <Text size="xs" c="dimmed">
                  جدیدترین نسخه
                </Text>
                <Group mt={4} gap="xs">
                  <Text className="ltr-text" fw={600}>
                    {checkInfo.latestRef}
                  </Text>
                  <Badge color={checkInfo.updateAvailable ? 'orange' : 'teal'}>
                    {checkInfo.updateAvailable ? 'آپدیت موجود است' : 'بروز هستید'}
                  </Badge>
                </Group>
              </Card>
            </SimpleGrid>
          )}

          {checkInfo?.notes && (
            <Alert color="blue" variant="light">
              {checkInfo.notes}
            </Alert>
          )}

          <Checkbox
            label="تهیه خودکار بکاپ دیتابیس قبل از ارتقا (توصیه‌شده)"
            checked={backupBefore}
            onChange={(e) => setBackupBefore(e.currentTarget.checked)}
          />

          <Group justify="flex-end">
            <Button
              disabled={!checkInfo?.updateAvailable}
              loading={applying}
              leftSection={<IconCloudDownload size={16} />}
              onClick={handleApply}
            >
              اجرای ارتقا (GHCR با Fallback ساخت محلی)
            </Button>
          </Group>
        </Stack>
      </Card>

      {applyResult && (
        <Alert color={applyResult.success ? 'teal' : 'orange'} title="نتیجه ارتقا">
          <Text size="sm">{applyResult.message}</Text>
          <Text size="xs" c="dimmed" className="ltr-text" mt={4}>
            {applyResult.previousCommit} -&gt; {applyResult.currentCommit}
            {applyResult.backupPath ? ` | Backup: ${applyResult.backupPath}` : ''}
          </Text>
        </Alert>
      )}

      <Card withBorder padding="lg">
        <Stack gap="sm">
          <Title order={4}>بازگشت به نسخه قبلی (Rollback)</Title>
          <TextInput
            label="شناسه commit یا تگ قبلی"
            placeholder="مثلاً 79b0309"
            className="ltr-input"
            value={rollbackRef}
            onChange={(e) => setRollbackRef(e.currentTarget.value)}
          />
          <Group justify="flex-end">
            <Button
              color="orange"
              variant="light"
              loading={applying}
              disabled={!rollbackRef.trim()}
              leftSection={<IconArrowBackUp size={16} />}
              onClick={handleRollback}
            >
              بازگشت (Rollback)
            </Button>
          </Group>
        </Stack>
      </Card>

      <LogConsole logs={logs} percent={percent} active={applying} />
    </Stack>
  );
}
