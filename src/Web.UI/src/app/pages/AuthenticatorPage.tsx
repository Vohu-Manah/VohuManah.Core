import { useEffect, useRef, useState } from 'react';
import {
  Alert,
  Box,
  Button,
  Code,
  Container,
  Group,
  Paper,
  PasswordInput,
  PinInput,
  SimpleGrid,
  Stack,
  Stepper,
  Switch,
  Tabs,
  Text,
  ThemeIcon,
  Title,
} from '@mantine/core';
import { useForm } from '@mantine/form';
import { QRCodeSVG } from 'qrcode.react';
import { useNavigate } from 'react-router-dom';
import type { IconType } from 'react-icons';
import {
  FaAndroid,
  FaApple,
  FaArrowLeft,
  FaDownload,
  FaFingerprint,
  FaGoogle,
  FaMicrosoft,
  FaMobileAlt,
  FaShieldAlt,
} from 'react-icons/fa';
import { useAuth } from '@/app/context/AuthContext';
import { authenticatorService } from '@/app/services/library/authenticatorService';
import { userService } from '@/app/services/library/userService';
import { appMessage } from '@/app/messages/appMessages';
import { handleApiError } from '@/app/helpers/errorHandler';
import Threads from '@/app/components/effects/Threads';

type AuthApp = {
  name: string;
  desc: string;
  icon: IconType;
  url: string;
};

const androidApps: AuthApp[] = [
  {
    name: 'Google Authenticator',
    desc: 'برنامه رسمی گوگل',
    icon: FaGoogle,
    url: 'https://play.google.com/store/apps/details?id=com.google.android.apps.authenticator2',
  },
  {
    name: 'Microsoft Authenticator',
    desc: 'برنامه رسمی مایکروسافت',
    icon: FaMicrosoft,
    url: 'https://play.google.com/store/apps/details?id=com.azure.authenticator',
  },
  {
    name: 'Authy',
    desc: 'پشتیبان‌گیری ابری از کدها',
    icon: FaShieldAlt,
    url: 'https://play.google.com/store/apps/details?id=com.authy.authy',
  },
  {
    name: 'Proton Authenticator',
    desc: 'برنامه رسمی پروتون',
    icon: FaFingerprint,
    url: 'https://play.google.com/store/apps/details?id=me.proton.android.authenticator',
  },
  {
    name: 'Aegis Authenticator',
    desc: 'متن‌باز و رایگان با پشتیبان‌گیری',
    icon: FaShieldAlt,
    url: 'https://play.google.com/store/apps/details?id=com.beemdevelopment.aegis',
  },
  {
    name: '2FAS Authenticator',
    desc: 'متن‌باز با همگام‌سازی فضای ابری',
    icon: FaFingerprint,
    url: 'https://play.google.com/store/apps/details?id=com.twofasapp',
  },
];

const iosApps: AuthApp[] = [
  {
    name: 'Google Authenticator',
    desc: 'برنامه رسمی گوگل',
    icon: FaGoogle,
    url: 'https://apps.apple.com/us/app/google-authenticator/id388497605',
  },
  {
    name: 'Microsoft Authenticator',
    desc: 'برنامه رسمی مایکروسافت',
    icon: FaMicrosoft,
    url: 'https://apps.apple.com/us/app/microsoft-authenticator/id983156458',
  },
  {
    name: 'Authy',
    desc: 'پشتیبان‌گیری ابری از کدها',
    icon: FaShieldAlt,
    url: 'https://apps.apple.com/us/app/authy/id494168017',
  },
  {
    name: 'Proton Authenticator',
    desc: 'برنامه رسمی پروتون',
    icon: FaFingerprint,
    url: 'https://apps.apple.com/us/app/proton-authenticator/id6479596068',
  },
  {
    name: 'Raivo OTP',
    desc: 'متن‌باز و بومی iOS',
    icon: FaFingerprint,
    url: 'https://apps.apple.com/us/app/raivo-2fa-authenticator-app/id1459042137',
  },
  {
    name: '2Stable Authenticator',
    desc: 'اختصاصی iOS با همگام‌سازی iCloud',
    icon: FaShieldAlt,
    url: 'https://apps.apple.com/us/app/authenticator-app/id1538761576',
  },
];

function AuthAppRow({ app }: { app: AuthApp }) {
  const Icon = app.icon;
  return (
    <Group className="auth-app-row" wrap="nowrap" gap="sm">
      <ThemeIcon variant="light" radius="md" size="lg" color="teal">
        <Icon size={16} />
      </ThemeIcon>
      <Stack gap={0} miw={0} className="auth-app-row-label">
        <Text size="sm" fw={500} className="auth-app-row-title">
          {app.name}
        </Text>
        <Text size="xs" c="dimmed" className="auth-app-row-desc">
          {app.desc}
        </Text>
      </Stack>
      <Button
        component="a"
        href={app.url}
        target="_blank"
        rel="noreferrer"
        size="xs"
        variant="light"
        className="auth-download-btn"
        rightSection={<FaDownload size={12} />}
      >
        <span className="auth-download-text">دانلود</span>
      </Button>
    </Group>
  );
}

export default function AuthenticatorPage() {
  const { authenticatorSetupRequired, logout, markAuthenticatorSetupComplete, refreshProfile, user, loading } = useAuth();
  const navigate = useNavigate();
  const [entered, setEntered] = useState(false);
  const [leaving, setLeaving] = useState(false);
  const [step, setStep] = useState<'setup' | 'confirm' | 'done'>('setup');
  const [twoFactorOn, setTwoFactorOn] = useState(true);
  const [enrollment, setEnrollment] = useState<{
    base32Secret: string;
    otpAuth: string;
    manualKey: string;
    issuer: string;
    accountName: string;
  } | null>(null);
  const [recoveryCodes, setRecoveryCodes] = useState<string[] | null>(null);
  const [submitting, setSubmitting] = useState(false);
  const setupStartedRef = useRef(false);
  const regenerateStartedRef = useRef(false);
  const codeRef = useRef('');

  useEffect(() => {
    document.title = 'تایید دو مرحله‌ای';
    const raf = requestAnimationFrame(() => setEntered(true));
    return () => cancelAnimationFrame(raf);
  }, []);

  const startSetup = async () => {
    try {
      setSubmitting(true);
      const result = await authenticatorService.setup();
      setEnrollment(result);
      setStep('confirm');
    } catch (error) {
      handleApiError(error, 'خطا در شروع تنظیم');
    } finally {
      setSubmitting(false);
    }
  };

  useEffect(() => {
    if (authenticatorSetupRequired && !setupStartedRef.current) {
      setupStartedRef.current = true;
      void startSetup();
    }
  }, [authenticatorSetupRequired]);

  useEffect(() => {
    if (loading) return;
    if (authenticatorSetupRequired) return;
    if (user?.mustChangePassword) {
      if (step === 'setup') {
        setStep('done');
      }
      if (!recoveryCodes && !regenerateStartedRef.current) {
        regenerateStartedRef.current = true;
        authenticatorService
          .regenerateRecoveryCodes()
          .then((res) => setRecoveryCodes(res.recoveryCodes))
          .catch((error) => handleApiError(error, 'خطا در دریافت کدهای بازیابی'));
      }
    } else {
      navigate('/');
    }
  }, [loading, authenticatorSetupRequired, user?.mustChangePassword, step, recoveryCodes, navigate]);

  const handleBack = () => {
    if (leaving) return;
    setLeaving(true);
    window.setTimeout(() => {
      void logout().finally(() => navigate('/login'));
    }, 430);
  };

  const confirmForm = useForm({
    initialValues: { code: '' },
  });

  const passwordForm = useForm({
    initialValues: { newPassword: '', confirmPassword: '' },
    validate: {
      newPassword: (value) => {
        if (!value) return 'رمز عبور جدید الزامی است';
        if (value.length < 8) return 'رمز عبور باید حداقل ۸ کاراکتر باشد';
        if (value.length > 50) return 'رمز عبور باید حداکثر ۵۰ کاراکتر باشد';
        const hasUpper = /[A-Z]/.test(value);
        const hasLower = /[a-z]/.test(value);
        const hasDigit = /\d/.test(value);
        const hasSpecial = /[!@#$%^&*(),.?":{}|<>]/.test(value);
        if (!hasUpper || !hasLower || !hasDigit || !hasSpecial) {
          return 'رمز عبور باید شامل حروف بزرگ، حروف کوچک، عدد و کاراکتر خاص باشد';
        }
        return null;
      },
      confirmPassword: (value, values) =>
        value !== values.newPassword ? 'رمز عبور جدید و تکرار آن باید یکسان باشند' : null,
    },
  });

  const handleConfirm = async () => {
    const code = codeRef.current.trim();
    if (code.length !== 6) {
      appMessage.error('کد ۶ رقمی را کامل وارد کنید');
      return;
    }
    try {
      setSubmitting(true);
      const result = await authenticatorService.confirm(code);
      setRecoveryCodes(result.recoveryCodes);
      setStep('done');
      await markAuthenticatorSetupComplete();
      appMessage.success('تایید دو مرحله‌ای فعال شد');
    } catch (error) {
      handleApiError(error, 'کد نامعتبر است');
    } finally {
      setSubmitting(false);
    }
  };

  const handleEnterDashboard = async () => {
    const valid = passwordForm.validate();
    if (valid.hasErrors) {
      appMessage.error('برای ورود به داشبورد ابتدا باید رمز عبور خود را تغییر دهید');
      return;
    }
    try {
      setSubmitting(true);
      await userService.changePassword({
        newPassword: passwordForm.values.newPassword,
      });
      appMessage.success('رمز عبور با موفقیت تغییر یافت');
      if (!twoFactorOn) {
        await authenticatorService.disable('');
      }
      await refreshProfile();
      navigate('/');
    } catch (error) {
      handleApiError(error, 'خطا در ذخیره تنظیمات');
    } finally {
      setSubmitting(false);
    }
  };

  return (
    <Box className={`auth-shell ${entered ? '' : 'auth-enter'} ${leaving ? 'auth-leave' : ''}`}>
      {' '}
      <Threads
        color={[0, 0, 0]}
        accentColor={[0.15, 0.15, 0.18]}
        lineCount={100}
        thickness={0.7}
        softness={1.2}
        amplitude={1.8}
        distance={0.45}
        speed={0.55}
        waves={1.1}
        angle={28}
        taper={0.9}
        brightness={1.5}
        fade={0.15}
        opacity={1}
        enableMouseInteraction
        className="auth-threads"
      />
      <Container size="xl" className="auth-container">
        <Paper className="auth-paper" radius="lg" p={0} withBorder>
          <Box className="auth-grid">
            <Stack gap="lg" className="auth-main-col" p="xl">
              <Group justify="space-between" wrap="nowrap">
                {step !== 'done' && (
                  <Button
                    variant="subtle"
                    color="gray"
                    size="sm"
                    leftSection={<FaArrowLeft size={14} />}
                    onClick={handleBack}
                    className="auth-back-btn"
                  >
                    بازگشت به ورود
                  </Button>
                )}
              </Group>

              <Box>
                <Group gap="xs" mb={4}>
                  <ThemeIcon variant="light" radius="md" size="lg" color="violet">
                    <FaShieldAlt size={18} />
                  </ThemeIcon>
                  <Title order={2}>تایید دو مرحله‌ای</Title>
                </Group>
                <Text size="sm" c="dimmed" className="auth-otp-copy justify-text">
                  تایید دو مرحله‌ای (OTP) به دلایل امنیتی و استفاده در اجزاء سیستم الزامی است؛ برنامه‌ای مثل Google Authenticator یک کد ۶ رقمی موقتی می‌سازد که هر ۳۰ ثانیه تازه می‌شود. این کد فقط روی موبایل شما تولید می‌شود.
                </Text>
              </Box>

              {authenticatorSetupRequired || step !== 'setup' ? (
                <Stepper active={step === 'done' ? 1 : 0} size="sm" className="auth-stepper">
                  <Stepper.Step
                    label={
                      <>
                        <span className="auth-stp-full">اسکن و تایید کد QR</span>
                        <span className="auth-stp-short">اسکن و تایید QR</span>
                      </>
                    }
                  />
                  <Stepper.Step
                    label={
                      <>
                        <span className="auth-stp-full">ذخیره کدهای بازیابی</span>
                        <span className="auth-stp-short">ذخیره کدهای بازیابی</span>
                      </>
                    }
                  />
                </Stepper>
              ) : null}

              {step === 'setup' && (
                <Stack gap="md" className="auth-step-card">
                  <Group gap="sm">
                    <ThemeIcon variant="light" radius="md" size="lg">
                      <FaMobileAlt size={18} />
                    </ThemeIcon>
                    <Text>در حال آماده‌سازی…</Text>
                  </Group>
                </Stack>
              )}

              {step === 'confirm' && enrollment && (
                <Stack gap="md" className="auth-step-card">
                  <Title order={4}>کد QR را با برنامه‌ای احراز هویت اسکن کنید</Title>
                  <SimpleGrid cols={{ base: 1, xs: 2 }} spacing="lg" className="auth-confirm-grid">
                    <Stack align="center" justify="center" gap="sm">
                      <QRCodeSVG value={enrollment.otpAuth} size={180} className="auth-qr" />
                      <Code block ta="right" className="manual-entry-key">
                        کلید دستی: {enrollment.manualKey}
                      </Code>
                    </Stack>
                    <Stack justify="space-around" gap="md">
                      <Text fw={500} size="sm" className="ta-center">
                        کد ۶ رقمی را از برنامه احراز هویت وارد کنید:
                      </Text>
                      <Group justify="center">
                        <PinInput
                          length={6}
                          type="number"
                          oneTimeCode
                          size="lg"
                          value={confirmForm.values.code}
                          onChange={(v) => {
                            codeRef.current = v;
                            confirmForm.setFieldValue('code', v);
                          }}
                          onComplete={() => handleConfirm()}
                        />
                      </Group>
                      <Group justify="center">
                        <Button
                          onClick={handleConfirm}
                          loading={submitting}
                          leftSection={<FaShieldAlt size={14} />}
                          color="#000"
                        >
                          تایید و فعال‌سازی
                        </Button>
                      </Group>
                    </Stack>
                  </SimpleGrid>
                </Stack>
              )}

              {step === 'done' && (
                <Stack gap="md" className="auth-step-card">
                  <Title order={4}>تنظیمات حساب شما تکمیل شد</Title>
                  {recoveryCodes && recoveryCodes.length > 0 && (
                    <>
                      <Text size="sm" className="justify-text">
                        کدهای بازیابی خود را در جای امن ذخیره کنید. بدون این کدها اگر به تلفن خود
                        دسترسی نداشته باشید نمی‌توانید وارد شوید.
                      </Text>
                      <Alert color="yellow" title="کدهای بازیابی">
                        <Group gap="xs" justify="center">
                          {recoveryCodes.map((code) => (
                            <Code key={code} className="recovery-code">
                              {code}
                            </Code>
                          ))}
                        </Group>
                      </Alert>
                    </>
                  )}
                  <Group justify="space-between" wrap="nowrap">
                    <Text size="sm">فعال کردن ورود دو مرحله‌ای برای ورودهای بعدی</Text>
                    <Switch
                      checked={twoFactorOn}
                      onChange={(event) => setTwoFactorOn(event.currentTarget.checked)}
                    />
                  </Group>

                  <Group gap="xs" mt="sm">
                    <ThemeIcon variant="light" radius="md" size="lg" color="blue">
                      <FaShieldAlt size={16} />
                    </ThemeIcon>
                    <Text fw={500} size="sm">تغییر رمز عبور</Text>
                  </Group>
                  <PasswordInput
                    label="رمز عبور جدید"
                    withAsterisk
                    dir="ltr"
                    className="password-input-ltr"
                    {...passwordForm.getInputProps('newPassword')}
                  />
                  <PasswordInput
                    label="تکرار رمز عبور جدید"
                    withAsterisk
                    dir="ltr"
                    className="password-input-ltr"
                    {...passwordForm.getInputProps('confirmPassword')}
                  />
                  <Text size="xs" c="dimmed">
                    رمز عبور باید شامل حروف بزرگ، حروف کوچک، عدد و کاراکتر خاص باشد و حداقل ۸ کاراکتر باشد
                  </Text>
                  <Group justify="flex-end">
                    <Button onClick={handleEnterDashboard} loading={submitting} color="#000">
                      ثبت و ورود به داشبورد
                    </Button>
                  </Group>
                </Stack>
              )}
            </Stack>

            <Box className="auth-side-col">
              <Stack gap="md">
                <Title order={4}>برنامه‌های احراز هویت</Title>
                <Text size="sm" c="dimmed" className="justify-text">
                  برای دریافت کد OTP با یکی از این برنامه‌ها کد QR را اسکن کنید.
                </Text>
                <Tabs defaultValue="android" className="auth-tabs">
                  <Tabs.List className="auth-tabs-list">
                    <Tabs.Tab value="android">
                      <FaAndroid size={14} /> اندروید
                    </Tabs.Tab>
                    <Tabs.Tab value="ios">
                      <FaApple size={14} /> iOS
                    </Tabs.Tab>
                  </Tabs.List>
                  <Tabs.Panel value="android">
                    <Stack gap="xs" mt="md">
                      {androidApps.map((app) => (
                        <AuthAppRow key={app.name} app={app} />
                      ))}
                    </Stack>
                  </Tabs.Panel>
                  <Tabs.Panel value="ios">
                    <Stack gap="xs" mt="md">
                      {iosApps.map((app) => (
                        <AuthAppRow key={app.name} app={app} />
                      ))}
                    </Stack>
                  </Tabs.Panel>
                </Tabs>
              </Stack>
            </Box>
          </Box>
        </Paper>
      </Container>
    </Box>
  );
}
