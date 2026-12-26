import { useEffect, useState } from 'react';
import {
  Alert,
  Button,
  Card,
  Checkbox,
  Divider,
  Group,
  PasswordInput,
  Radio,
  Stack,
  Text,
  TextInput,
  Title,
} from '@mantine/core';
import {
  IconDatabaseExport,
  IconDatabaseImport,
  IconFileZip,
  IconFolder,
  IconShieldLock,
} from '@tabler/icons-react';
import { open } from '@tauri-apps/plugin-dialog';
import { notifications } from '@mantine/notifications';
import type { BackupResult, ProgressEvent } from '@/app/models/installer';
import { installerApi } from '@/app/services/installerApi';
import { LogConsole } from '@/app/components/LogConsole';

export function BackupPage({ projectPath }: { projectPath: string }) {
  const [destDir, setDestDir] = useState(`${projectPath}/backups`);
  const [backupType, setBackupType] = useState<'full' | 'db'>('full');
  const [backupPass, setBackupPass] = useState('');
  const [runningBackup, setRunningBackup] = useState(false);
  const [lastBackup, setLastBackup] = useState<BackupResult | null>(null);

  const [restoreFile, setRestoreFile] = useState('');
  const [restorePass, setRestorePass] = useState('');
  const [restoreUploads, setRestoreUploads] = useState(true);
  const [runningRestore, setRunningRestore] = useState(false);

  const [logs, setLogs] = useState<ProgressEvent[]>([]);
  const [percent, setPercent] = useState(0);

  useEffect(() => {
    setDestDir(`${projectPath}/backups`);
  }, [projectPath]);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    installerApi
      .onProgress((ev) => {
        if (ev.step.startsWith('backup') || ev.step.startsWith('restore')) {
          setPercent(ev.percent);
          setLogs((prev) => [...prev.slice(-120), ev]);
        }
      })
      .then((fn) => {
        unlisten = fn;
      });
    return () => {
      if (unlisten) unlisten();
    };
  }, []);

  const pickDest = async () => {
    const selected = await open({ directory: true, multiple: false });
    if (typeof selected === 'string') setDestDir(selected);
  };

  const pickRestoreFile = async () => {
    const selected = await open({
      multiple: false,
      filters: [
        { name: 'VohuManah Backup', extensions: ['bak', 'gz', 'enc'] },
        { name: 'All Files', extensions: ['*'] },
      ],
    });
    if (typeof selected === 'string') setRestoreFile(selected);
  };

  const handleBackup = async () => {
    setRunningBackup(true);
    setLogs([]);
    setPercent(5);
    setLastBackup(null);
    try {
      const res = await installerApi.createBackup(
        projectPath,
        destDir,
        backupType === 'full',
        backupType === 'full' && backupPass.trim() ? backupPass.trim() : undefined,
      );
      setLastBackup(res);
      notifications.show({ title: 'بکاپ موفق', message: res.message, color: 'teal' });
    } catch (err) {
      notifications.show({ title: 'خطا در بکاپ', message: String(err), color: 'red' });
    } finally {
      setRunningBackup(false);
    }
  };

  const handleRestore = async () => {
    if (!restoreFile.trim()) {
      notifications.show({ message: 'ابتدا فایل بکاپ را انتخاب کنید.', color: 'orange' });
      return;
    }
    setRunningRestore(true);
    setLogs([]);
    setPercent(5);
    try {
      const msg = await installerApi.applyRestore(
        projectPath,
        restoreFile.trim(),
        restorePass.trim() || undefined,
        restoreUploads,
      );
      notifications.show({ title: 'بازگردانی موفق', message: msg, color: 'teal' });
    } catch (err) {
      notifications.show({ title: 'خطا در بازگردانی', message: String(err), color: 'red' });
    } finally {
      setRunningRestore(false);
    }
  };

  return (
    <Stack gap="lg">
      <div>
        <Title order={2}>پشتیبان‌گیری و بازگردانی (Backup & Restore)</Title>
        <Text c="dimmed" size="sm">
          اجرای مستقیم stored procedure پروژه (dbo.usp_BackupDatabase) و امکان تهیه بکاپ کامل همراه
          با فایل‌های آپلود و .env.
        </Text>
      </div>

      <Card withBorder padding="lg">
        <Stack gap="md">
          <Group gap="xs">
            <IconDatabaseExport size={20} />
            <Title order={4}>تهیه نسخه پشتیبان جدید</Title>
          </Group>

          <Radio.Group
            label="نوع بکاپ"
            value={backupType}
            onChange={(v) => setBackupType(v as 'full' | 'db')}
          >
            <Stack gap="xs" mt="xs">
              <Radio value="full" label="بکاپ کامل (دیتابیس .bak + فایل‌های آپلود + فایل .env)" />
              <Radio value="db" label="فقط دیتابیس (فایل .bak)" />
            </Stack>
          </Radio.Group>

          <TextInput
            label="مسیر مقصد ذخیره بکاپ"
            className="ltr-input"
            value={destDir}
            onChange={(e) => setDestDir(e.currentTarget.value)}
            rightSection={
              <Button variant="subtle" size="compact-xs" onClick={pickDest}>
                <IconFolder size={16} />
              </Button>
            }
          />

          {backupType === 'full' && (
            <PasswordInput
              label="رمز عبور رمزگذاری AES-256-GCM (اختیاری — توصیه‌شده چون شامل .env است)"
              description="در صورت پر کردن این فیلد (حداقل ۶ کاراکتر)، آرشیو بکاپ با رمز شما قفل می‌شود."
              leftSection={<IconShieldLock size={16} />}
              className="ltr-input"
              value={backupPass}
              onChange={(e) => setBackupPass(e.currentTarget.value)}
            />
          )}

          <Group justify="flex-end">
            <Button
              loading={runningBackup}
              leftSection={<IconFileZip size={16} />}
              onClick={handleBackup}
            >
              شروع بکاپ‌گیری
            </Button>
          </Group>

          {lastBackup && (
            <Alert color="teal" title="بکاپ ذخیره شد">
              <Text size="sm">{lastBackup.message}</Text>
              <Text size="xs" c="dimmed" mt={4} className="ltr-text">
                {lastBackup.filePath} ({(lastBackup.sizeBytes / (1024 * 1024)).toFixed(2)} MB)
              </Text>
            </Alert>
          )}
        </Stack>
      </Card>

      <Divider />

      <Card withBorder padding="lg">
        <Stack gap="md">
          <Group gap="xs">
            <IconDatabaseImport size={20} />
            <Title order={4}>بازگردانی از فایل بکاپ (Restore)</Title>
          </Group>

          <Alert color="orange" variant="light">
            توجه: بازگردانی دیتابیس، داده‌های فعلی دیتابیس را با محتوای فایل بکاپ جایگزین می‌کند. پس
            از بازگردانی ممکن است لازم باشد دوباره وارد برنامه وب شوید.
          </Alert>

          <TextInput
            label="فایل بکاپ (.bak / .tar.gz / .vhm-backup.enc)"
            className="ltr-input"
            value={restoreFile}
            onChange={(e) => setRestoreFile(e.currentTarget.value)}
            rightSection={
              <Button variant="subtle" size="compact-xs" onClick={pickRestoreFile}>
                <IconFolder size={16} />
              </Button>
            }
          />

          <PasswordInput
            label="رمز عبور بکاپ (فقط اگر فایل رمزگذاری‌شده است)"
            className="ltr-input"
            value={restorePass}
            onChange={(e) => setRestorePass(e.currentTarget.value)}
          />

          <Checkbox
            label="در بکاپ‌های کامل، فایل‌های آپلود میزبان هم بازگردانی شوند"
            checked={restoreUploads}
            onChange={(e) => setRestoreUploads(e.currentTarget.checked)}
          />

          <Group justify="flex-end">
            <Button
              color="orange"
              loading={runningRestore}
              leftSection={<IconDatabaseImport size={16} />}
              onClick={handleRestore}
            >
              اجرای بازگردانی
            </Button>
          </Group>
        </Stack>
      </Card>

      <LogConsole logs={logs} percent={percent} active={runningBackup || runningRestore} />
    </Stack>
  );
}
