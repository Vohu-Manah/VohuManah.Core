import { useState, useEffect } from 'react';
import { getErrorParts, getErrorMessage } from '@/app/helpers/errorHandler';
import {
  Anchor,
  Box,
  Button,
  Checkbox,
  Container,
  Group,
  Paper,
  PasswordInput,
  PinInput,
  rem,
  Stack,
  Text,
  Title,
  Transition,
  Image,
} from '@mantine/core';
import { useNavigate } from 'react-router-dom';
import { useForm, isNotEmpty } from '@mantine/form';
import { useAuth } from '@/app/context/AuthContext';
import { useRedirect } from '@/app/context/RedirectContext';
import { appMessage } from '@/app/messages/appMessages';
import { SmartTextInput } from '@/app/components/common/SmartTextInput';
import StarBorder from '@/app/components/common/StarBorder';
import HumanVerifyButton from '@/app/components/common/HumanVerifyButton';
import ForgotPasswordFlow from '@/app/components/common/ForgotPasswordFlow';
import { verifyTotp } from '@/app/services/auth/authService';
import favicon from '@/assets/images/favicon.png';
import slideshow1 from '@/assets/images/slideshow/slideshow-1.jpg';
import slideshow2 from '@/assets/images/slideshow/slideshow-2.jpg';
import slideshow3 from '@/assets/images/slideshow/slideshow-3.jpeg';
import slideshow4 from '@/assets/images/slideshow/slideshow-4.jpg';
import slideshow5 from '@/assets/images/slideshow/slideshow-5.jpg';
import slideshow6 from '@/assets/images/slideshow/slideshow-6.jpg';
import slideshow7 from '@/assets/images/slideshow/slideshow-7.jpg';
import slideshow8 from '@/assets/images/slideshow/slideshow-8.jpg';
import slideshow9 from '@/assets/images/slideshow/slideshow-9.jpg';
import slideshow10 from '@/assets/images/slideshow/slideshow-10.jpg';
import slideshow11 from '@/assets/images/slideshow/slideshow-11.jpg';

const slideshowImages = [
  slideshow1,
  slideshow2,
  slideshow3,
  slideshow4,
  slideshow5,
  slideshow6,
  slideshow7,
  slideshow8,
  slideshow9,
  slideshow10,
  slideshow11,
];

export default function LoginPage() {
  const { login, completeTwoFactor } = useAuth();
  const { redirectUrl, clearRedirectUrl } = useRedirect();
  const navigate = useNavigate();
  const [keepLoggedIn, setKeepLoggedIn] = useState(false);
  const [currentSlide, setCurrentSlide] = useState(0);
  const [humanToken, setHumanToken] = useState<string | null>(null);
  const [submitAttempt, setSubmitAttempt] = useState(0);
  const [forgotMode, setForgotMode] = useState(false);
  const [phase, setPhase] = useState<'login' | 'two-factor'>('login');
  const [verifying, setVerifying] = useState(false);

  useEffect(() => {
    const interval = setInterval(() => {
      setCurrentSlide((prev) => (prev + 1) % slideshowImages.length);
    }, 10000);

    return () => clearInterval(interval);
  }, []);

  const form = useForm({
    initialValues: {
      userName: '',
      password: '',
    },
    validate: {
      userName: isNotEmpty('نام کاربری یا ایمیل را بنویسید'),
      password: isNotEmpty('رمز عبور را بنویسید'),
    },
  });

  const codeForm = useForm({
    initialValues: { code: '' },
    validate: {
      code: (v: string) => (v.trim().length === 6 ? null : 'کد ۶ رقمی را وارد کنید'),
    },
  });

  const handleSubmit = async (values: typeof form.values) => {
    if (!humanToken) {
      appMessage.error('نشان دهید که ربات نیستید');
      return;
    }
    try {
      const outcome = await login({ ...values, humanVerifyToken: humanToken });
      if (outcome === 'setup-required') {
        navigate('/authenticator');
        return;
      }
      if (outcome === 'two-factor') {
        setPhase('two-factor');
        codeForm.reset();
        return;
      }
      const targetUrl = redirectUrl || '/';
      clearRedirectUrl();
      navigate(targetUrl);
    } catch (error) {
      setSubmitAttempt((n) => n + 1);
      const errParts = getErrorParts(error, 'چیزی نادرست پیش رفت؛ دوباره تلاش کنید');
      appMessage.error(errParts.title, errParts.detail);
    }
  };

  const handleBackToLogin = () => {
    setPhase('login');
    codeForm.reset();
  };

  const handleExitForgot = () => {
    setForgotMode(false);
  };

  const handleVerifyCode = async () => {
    if (codeForm.validate().hasErrors) return;

    const challengeToken = sessionStorage.getItem('login_challenge_token');
    if (!challengeToken) {
      appMessage.error('جلسه ورود منقضی شده است؛ دوباره وارد شوید');
      setPhase('login');
      return;
    }

    try {
      setVerifying(true);
      const result = await verifyTotp(challengeToken, codeForm.values.code.trim());
      sessionStorage.removeItem('login_challenge_token');
      sessionStorage.removeItem('login_user_name');
      await completeTwoFactor(result.userName, result.fullName);
      const targetUrl = redirectUrl || '/';
      clearRedirectUrl();
      navigate(targetUrl);
    } catch (error) {
      const message = getErrorMessage(error, 'کد نامعتبر است');
      if (message.includes('منقضی')) {
        sessionStorage.removeItem('login_challenge_token');
        sessionStorage.removeItem('login_user_name');
        codeForm.reset();
        setPhase('login');
        appMessage.error(message);
      } else {
        codeForm.setFieldError('code', message);
      }
    } finally {
      setVerifying(false);
    }
  };

  return (
    <Box className="login-shell">
      <Box className="login-image-section">
        {slideshowImages.map((img, index) => (
          <Box
            key={index}
            className={`login-slide ${index === currentSlide ? 'login-slide--active' : ''}`}
            style={{ backgroundImage: `url(${img})` }}
          />
        ))}
        <Box className="login-overlay" />
        <Box className="login-hero">
          <Title className="login-hero-title" order={1} size={rem(48)} fw={900} mb="lg">
            به پنل مدیریتی خوش آمدید!
          </Title>
          <Text className="login-hero-text" size={rem(25)} fw={500} opacity={0.9}>
            سیستم مدیریت کتابخانه
          </Text>
        </Box>
      </Box>

      <Container size={420} className="login-form-col">
        <Group justify="center" gap="xs" mb="md">
          <Image src={favicon} alt="favicon" width={45} height={45} />
          <Title ta="center" fw={900}>
            وُهُومَنَهْ
          </Title>
        </Group>

        <StarBorder
          as="div"
          className="star-border--card star-border--login login-form-shell"
          theme="light"
          color="#111827"
          trailColor="#4b5563"
          backgroundColor="#f1f5f9"
          thickness={2.5}
          radius={12}
          stars={2}
          duration={5}
          trailLength={0.22}
          glow={0.55}
          sparkle={false}
          hover="lap"
          clickPulse={false}
        >
          <Paper withBorder shadow="md" p={30} radius="md" className="login-paper">
            {forgotMode ? (
              <ForgotPasswordFlow onBackToLogin={handleExitForgot} />
            ) : (
            <Box className="login-phase-wrap">
            <Transition mounted={phase === 'login'} transition="fade" duration={300} timingFunction="ease" keepMounted>
              {(styles) => (
                <Box style={styles} className="login-phase">
                  <form noValidate onSubmit={form.onSubmit(handleSubmit)}>
                    <SmartTextInput
                      label="نام کاربری یا ایمیل"
                      placeholder="نام کاربری یا ایمیل خود را وارد کنید"
                      required
                      fieldName="userName"
                      {...form.getInputProps('userName')}
                    />

                    <PasswordInput
                      label="رمز عبور"
                      placeholder="رمز عبور خود را وارد کنید"
                      required
                      mt="md"
                      dir="ltr"
                      {...form.getInputProps('password')}
                    />

                    <Group justify="space-between" mt="lg">
                      <Checkbox
                        label="مرا به خاطر بسپار"
                        checked={keepLoggedIn}
                        onChange={(event) => setKeepLoggedIn(event.currentTarget.checked)}
                      />
                      <Anchor
                        component="button"
                        type="button"
                        size="sm"
                        onClick={(e) => {
                          e.preventDefault();
                          setForgotMode(true);
                        }}
                      >
                        رمز عبور را فراموش کرده‌اید؟
                      </Anchor>
                    </Group>

                    <HumanVerifyButton onVerified={setHumanToken} resetKey={submitAttempt} />
                    {!humanToken && (
                      <Text size="xs" c="dimmed" ta="center" mt="xs">
                        برای ورود، گامِ پذیرش انسانی را برآورده کنید
                      </Text>
                    )}
                    <Button
                      fullWidth
                      mt="xl"
                      type="submit"
                      loading={form.submitting}
                      disabled={!humanToken}
                      color="#000"
                    >
                      ورود
                    </Button>
                  </form>
                </Box>
              )}
            </Transition>
            <Transition mounted={phase === 'two-factor'} transition="slide-up" duration={350} timingFunction="ease" keepMounted>
              {(styles) => (
                <Box style={styles} className="login-phase">
                  <Box className="two-factor-stack">
                    <Box flex="1" />
                    <Stack gap="sm" align="center">
                      <Text size="sm" c="dimmed" ta="center">
                        کد ۶ رقمی را از برنامه احراز هویت وارد کنید
                      </Text>
                      <PinInput
                        length={6}
                        oneTimeCode
                        size="md"
                        gap={6}
                        className="login-pin"
                        success={codeForm.values.code.length === 6}
                        error={!!codeForm.errors.code}
                        value={codeForm.values.code}
                        onChange={(v) => codeForm.setFieldValue('code', v)}
                      />
                    </Stack>
                    <Box flex="1" />
                    <Stack gap="md" align="center">
                      <Anchor
                        component="button"
                        type="button"
                        size="sm"
                        ta="center"
                        onClick={handleBackToLogin}
                      >
                        بازگشت به ورود
                      </Anchor>
                      <Button
                        fullWidth
                        onClick={handleVerifyCode}
                        loading={verifying}
                        color="#000"
                      >
                        تایید کد
                      </Button>
                    </Stack>
                  </Box>
                </Box>
              )}
            </Transition>
            </Box>
            )}
          </Paper>
        </StarBorder>
      </Container>

      <style>{`
        @media (min-width: 768px) {
          .login-image-section {
            display: flex !important;
          }
        }
      `}</style>
    </Box>
  );
}
