import { useState } from 'react';
import {
  Alert,
  Button,
  Checkbox,
  Group,
  Modal,
  Stack,
  Text,
} from '@mantine/core';
import { IconAlertTriangle, IconTrash } from '@tabler/icons-react';
import { notifications } from '@mantine/notifications';
import type { CleanupOptions, CleanupResult } from '@/app/models/installer';
import { installerApi } from '@/app/services/installerApi';

interface CleanupModalProps {
  opened: boolean;
  onClose: () => void;
  projectPath: string;
  onCompleted?: (result: CleanupResult) => void;
}

export function CleanupModal({ opened, onClose, projectPath, onCompleted }: CleanupModalProps) {
  const [options, setOptions] = useState<CleanupOptions>({
    removeVolumes: true,
    removeLocalImages: false,
    removeEnvFile: true,
    removeUploadsData: false,
    removeCaddyCerts: false,
  });
  const [busy, setBusy] = useState(false);

  const handleConfirm = async () => {
    setBusy(true);
    try {
      const result = await installerApi.cleanupInstall(projectPath, options);
      notifications.show({
        title: result.success ? 'پاکسازی انجام شد' : 'پاکسازی با هشدار پایان یافت',
        message: result.message,
        color: result.success ? 'teal' : 'orange',
      });
      onCompleted?.(result);
      onClose();
    } catch (err) {
      notifications.show({
        title: 'خطا در پاکسازی',
        message: String(err),
        color: 'red',
      });
    } finally {
      setBusy(false);
    }
  };

  return (
    <Modal
      opened={opened}
      onClose={busy ? () => {} : onClose}
      title="پاکسازی برای نصب تازه"
      centered
      size="md"
    >
      <Stack gap="md">
        <Alert color="red" icon={<IconAlertTriangle size={18} />} title="هشدار">
          این عملیات کانتینرها و شبکه پروژه را متوقف و حذف می‌کند. اگر گزینه حذف Volume‌ها یا
          فایل‌های آپلود فعال باشد، داده‌های ذخیره‌شده قابل بازیابی نخواهند بود.
        </Alert>

        <Text size="sm" fw={500}>
          مواردی که پاکسازی می‌شوند:
        </Text>

        <Stack gap="xs">
          <Checkbox
            checked
            disabled
            label="توقف و حذف کانتینرها و شبکه Docker پروژه (همیشه)"
          />
          <Checkbox
            checked={options.removeVolumes}
            onChange={(e) => setOptions({ ...options, removeVolumes: e.currentTarget.checked })}
            label="حذف حجم‌های ماندگار Docker (دیتابیس SQL Server و بکاپ‌های داخلی)"
            color="red"
          />
          <Checkbox
            checked={options.removeEnvFile}
            onChange={(e) => setOptions({ ...options, removeEnvFile: e.currentTarget.checked })}
            label="حذف فایل docker/.env (تولید رمز SQL و کلید JWT جدید در نصب بعدی)"
          />
          <Checkbox
            checked={options.removeLocalImages}
            onChange={(e) =>
              setOptions({ ...options, removeLocalImages: e.currentTarget.checked })
            }
            label="حذف ایمیج‌های محلی ساخته‌شده روی این سیستم"
          />
          <Checkbox
            checked={options.removeCaddyCerts}
            onChange={(e) =>
              setOptions({ ...options, removeCaddyCerts: e.currentTarget.checked })
            }
            label="پاکسازی گواهی‌های SSL ذخیره‌شده در docker/certs"
          />
          <Checkbox
            checked={options.removeUploadsData}
            onChange={(e) =>
              setOptions({ ...options, removeUploadsData: e.currentTarget.checked })
            }
            label="پاکسازی فایل‌های آپلودی میزبان (Uploads / /web-app/data)"
            color="red"
          />
        </Stack>

        <Group justify="flex-end" mt="xs">
          <Button variant="default" disabled={busy} onClick={onClose}>
            انصراف
          </Button>
          <Button
            color="red"
            loading={busy}
            leftSection={<IconTrash size={16} />}
            onClick={handleConfirm}
          >
            تایید و پاکسازی
          </Button>
        </Group>
      </Stack>
    </Modal>
  );
}
