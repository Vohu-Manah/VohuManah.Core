import { useState, useEffect } from 'react';
import {
  Alert,
  Button,
  Card,
  Code,
  Divider,
  Group,
  Modal,
  PasswordInput,
  Stack,
  Switch,
  Text,
  TextInput,
  Title,
  Avatar,
  FileButton,
} from '@mantine/core';
import { SmartTextInput } from '@/app/components/common/SmartTextInput';
import { useForm } from '@mantine/form';
import { useAuth } from '@/app/context/AuthContext';
import { settingsService } from '@/app/services/library/settingsService';
import { attachmentService } from '@/app/services/library/attachmentService';
import { appMessage } from '@/app/messages/appMessages';
import { handleApiError } from '@/app/helpers/errorHandler';
import { useUserSettings } from '@/app/context/UserSettingsContext';
import type { UpdateUserSettingsRequest } from '@/app/models/settings';
import { getFullImageUrl } from '@/app/helpers/imageUrl';
import { authenticatorService } from '@/app/services/library/authenticatorService';
import type { TotpEnrollment } from '@/app/services/library/authenticatorService';
import { QRCodeSVG } from 'qrcode.react';

export default function ProfileSection() {
  const { user, refreshProfile } = useAuth();
  const { userSettings, loading: settingsLoading, reload } = useUserSettings();
  const [uploading, setUploading] = useState(false);
  const [twoFactorEnabled, setTwoFactorEnabled] = useState(!!user?.isAuthenticatorEnabled);
  const [profileImageFile, setProfileImageFile] = useState<File | null>(null);
  const [profileImagePreview, setProfileImagePreview] = useState<string>('');

  const [disableOpen, setDisableOpen] = useState(false);
  const [disableLoading, setDisableLoading] = useState(false);

  const [revealOpen, setRevealOpen] = useState(false);
  const [revealEnrollment, setRevealEnrollment] = useState<TotpEnrollment | null>(null);
  const [revealLoading, setRevealLoading] = useState(false);

  const form = useForm({
    initialValues: {
      fullName: user?.fullName || '',
    },
  });

  const disableForm = useForm({
    initialValues: { password: '' },
    validate: {
      password: (v: string) => (v ? null : 'رمز عبور الزامی است'),
    },
  });

  const revealForm = useForm({
    initialValues: { password: '' },
    validate: {
      password: (v: string) => (v ? null : 'رمز عبور الزامی است'),
    },
  });

  useEffect(() => {
    if (userSettings?.profileImageUrl) {
      const fullUrl = getFullImageUrl(userSettings.profileImageUrl);
      setProfileImagePreview(fullUrl || '');
    } else if (!profileImageFile) {
      setProfileImagePreview('');
    }
  }, [userSettings, profileImageFile]);

  useEffect(() => {
    setTwoFactorEnabled(!!user?.isAuthenticatorEnabled);
  }, [user]);

  const handleProfileImageChange = (file: File | null) => {
    if (file) {
      setProfileImageFile(file);
      const reader = new FileReader();
      reader.onloadend = () => setProfileImagePreview(reader.result as string);
      reader.readAsDataURL(file);
    } else {
      setProfileImageFile(null);
      setProfileImagePreview(userSettings?.profileImageUrl ? getFullImageUrl(userSettings.profileImageUrl) || '' : '');
    }
  };

  const handleSaveProfileImage = async () => {
    try {
      if (settingsLoading || !userSettings) {
        appMessage.warning('لطفاً صبر کنید تا تنظیمات کاربر بارگذاری شود...');
        return;
      }
      if (!profileImageFile) return;
      if (!userSettings.id) {
        appMessage.error('خطا: تنظیمات کاربر یافت نشد. لطفاً صفحه را رفرش کنید.');
        return;
      }
      setUploading(true);
      try {
        const attachmentId = await attachmentService.upload(
          'User',
          userSettings.userId,
          profileImageFile,
          'Profile Image',
          true,
        );
        await settingsService.updateUserSettings({ profileImageAttachmentId: attachmentId } satisfies UpdateUserSettingsRequest);
        appMessage.success('عکس پروفایل با موفقیت به‌روزرسانی شد');
        await reload();
        setProfileImageFile(null);
      } catch (error) {
        handleApiError(error, 'خطا در آپلود عکس');
      } finally {
        setUploading(false);
      }
    } catch (error) {
      handleApiError(error, 'خطا در ذخیره عکس پروفایل');
    }
  };

  const handleDisableConfirm = async () => {
    if (disableForm.validate().hasErrors) return;
    try {
      setDisableLoading(true);
      await authenticatorService.disable(disableForm.values.password);
      setTwoFactorEnabled(false);
      await refreshProfile();
      setDisableOpen(false);
      disableForm.reset();
      appMessage.success('احراز هویت دو مرحله‌ای غیرفعال شد');
    } catch (error) {
      handleApiError(error, 'خطا در غیرفعال کردن');
    } finally {
      setDisableLoading(false);
    }
  };

  const handleRevealQr = async () => {
    if (revealForm.validate().hasErrors) return;
    try {
      setRevealLoading(true);
      const result = await authenticatorService.revealQr(revealForm.values.password);
      setRevealEnrollment(result);
    } catch (error) {
      handleApiError(error, 'خطا در نمایش کد QR');
    } finally {
      setRevealLoading(false);
    }
  };

  const handleToggleTwoFactor = async (checked: boolean) => {
    if (checked) {
      try {
        await authenticatorService.enable();
        setTwoFactorEnabled(true);
        await refreshProfile();
      } catch (error) {
        handleApiError(error, 'خطا در فعال‌سازی احراز هویت');
      }
    } else {
      setDisableOpen(true);
    }
  };

  const initials = user?.fullName?.split(' ')?.filter(Boolean)?.[0]?.[0] ?? 'U';

  return (
    <Card withBorder>
      <Stack gap="md">
        <Title order={4}>ویرایش پروفایل</Title>

        <Group justify="center">
          <Avatar src={profileImagePreview} size={120} radius="xl">
            {!profileImagePreview && initials}
          </Avatar>
        </Group>

        <Group justify="center">
          <FileButton onChange={handleProfileImageChange} accept="image/*">
            {(props) => <Button {...props} disabled={uploading}>انتخاب عکس</Button>}
          </FileButton>
        </Group>

        {profileImageFile && (
          <Group justify="center">
            <Button onClick={handleSaveProfileImage} loading={uploading}>
              ذخیره تغییر عکس پروفایل
            </Button>
          </Group>
        )}

        <SmartTextInput
          label="نام و نام خانوادگی"
          fieldName="fullName"
          value={form.values.fullName}
          disabled
        />

        <TextInput
          label="نام کاربری"
          value={user?.userName || ''}
          disabled
        />

        <Divider my="xs" />

        <Stack gap="sm">
          <Title order={5}>احراز هویت دو مرحله‌ای</Title>
          <Group justify="space-between">
            <Text size="sm">کد OTP برای ورود امن‌تر</Text>
            <Switch
              checked={twoFactorEnabled}
              onChange={(event) => handleToggleTwoFactor(event.currentTarget.checked)}
              label={twoFactorEnabled ? 'فعال' : 'غیرفعال'}
            />
          </Group>
          <Button
            variant="light"
            color="blue"
            size="xs"
            onClick={() => setRevealOpen(true)}
          >
            نمایش بارکد authenticator
          </Button>
        </Stack>
      </Stack>

      <Modal opened={disableOpen} onClose={() => setDisableOpen(false)} title="غیرفعال‌سازی احراز هویت دو مرحله‌ای">
        <Stack gap="md">
          <Alert color="yellow" variant="light">
            با غیرفعال‌سازی، حساب شما فقط با رمز عبور محافظت می‌شود.
          </Alert>
          <PasswordInput
            label="رمز عبور"
            placeholder="رمز عبور خود را وارد کنید"
            withAsterisk
            dir="ltr"
            {...disableForm.getInputProps('password')}
          />
          <Group justify="flex-end">
            <Button color="red" onClick={handleDisableConfirm} loading={disableLoading}>
              غیرفعال کردن
            </Button>
          </Group>
        </Stack>
      </Modal>

      <Modal opened={revealOpen} onClose={() => { setRevealOpen(false); setRevealEnrollment(null); revealForm.reset(); }} title="نمایش بارکد authenticator">
        <Stack gap="md">
          <Text size="sm" c="dimmed">
            این بارکد مربوط به حساب شماست؛ هر وقت خواستید می‌توانید دوباره در برنامه احراز هویت اسکن کنید.
          </Text>
          {revealEnrollment ? (
            <>
              <Group justify="center">
                <QRCodeSVG value={revealEnrollment.otpAuth} size={200} />
              </Group>
              <Code block ta="center">کد دستی : {revealEnrollment.manualKey}</Code>
            </>
          ) : (
            <>
              <PasswordInput
                label="رمز عبور"
                placeholder="برای مشاهده بارکد، رمز عبور خود را وارد کنید"
                withAsterisk
                dir="ltr"
                {...revealForm.getInputProps('password')}
              />
              <Group justify="flex-end">
                <Button onClick={handleRevealQr} loading={revealLoading}>
                  نمایش بارکد
                </Button>
              </Group>
            </>
          )}
        </Stack>
      </Modal>
    </Card>
  );
}

