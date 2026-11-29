import { useState } from 'react';
import { Stack, TextInput, Text, Button, Anchor, PinInput, Transition, Box, PasswordInput } from '@mantine/core';
import { useForm } from '@mantine/form';
import { resetPasswordService } from '@/app/services/auth/resetPasswordService';
import { appMessage } from '@/app/messages/appMessages';
import { getErrorParts } from '@/app/helpers/errorHandler';

type ForgotPasswordFlowProps = {
  onBackToLogin: () => void;
};

export default function ForgotPasswordFlow({ onBackToLogin }: ForgotPasswordFlowProps) {
  const [step, setStep] = useState(1);
  const [loading, setLoading] = useState(false);
  const [resetToken, setResetToken] = useState('');

  const requestForm = useForm({
    initialValues: { account: '' },
    validate: {
      account: (v: string) => (v.trim() ? null : 'نام کاربری یا ایمیل را بنویسید'),
    },
  });

  const verifyForm = useForm({
    initialValues: { code: '' },
    validate: {
      code: (v: string) => (v.trim().length === 6 ? null : 'کد ۶ رقمی را وارد کنید'),
    },
  });

  const resetForm = useForm({
    initialValues: { newPassword: '', confirmPassword: '' },
    validate: {
      newPassword: (value: string) => {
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
      confirmPassword: (value: string, values) =>
        value !== values.newPassword ? 'رمز عبور جدید و تکرار آن باید یکسان باشند' : null,
    },
  });

  const handleRequest = async (values: typeof requestForm.values) => {
    try {
      setLoading(true);
      await resetPasswordService.request({ userId: values.account.trim() });
      verifyForm.reset();
      setStep(2);
    } catch (error) {
      const errParts = getErrorParts(error, 'خطا در ارسال درخواست بازیابی رمز');
      appMessage.error(errParts.title, errParts.detail);
    } finally {
      setLoading(false);
    }
  };

  const handleVerify = async () => {
    if (verifyForm.validate().hasErrors) return;
    try {
      setLoading(true);
      const result = await resetPasswordService.verify({
        userId: requestForm.values.account.trim(),
        code: verifyForm.values.code.trim(),
      });
      setResetToken(result.resetToken);
      resetForm.reset();
      setStep(3);
    } catch (error) {
      const errParts = getErrorParts(error, 'کد بازیابی نامعتبر است');
      appMessage.error(errParts.title, errParts.detail);
    } finally {
      setLoading(false);
    }
  };

  const handleReset = async () => {
    try {
      setLoading(true);
      await resetPasswordService.reset({ resetToken, newPassword: resetForm.values.newPassword });
      appMessage.success('رمز عبور شما با موفقیت تغییر کرد.');
      onBackToLogin();
    } catch (error) {
      const errParts = getErrorParts(error, 'خطا در تغییر رمز عبور');
      appMessage.error(errParts.title, errParts.detail);
    } finally {
      setLoading(false);
    }
  };

  const handleSubmit = () => {
    if (step === 1) {
      if (!requestForm.validate().hasErrors) handleRequest(requestForm.values);
    } else if (step === 2) {
      handleVerify();
    } else {
      if (!resetForm.validate().hasErrors) handleReset();
    }
  };

  const submitLabel = step === 1 ? 'درخواست بازیابی' : step === 2 ? 'تایید کد' : 'تغییر رمز عبور';

  return (
    <Box className="login-phase-wrap">
      <Transition mounted={step === 1} transition="fade" duration={300} timingFunction="ease" keepMounted>
        {(styles) => (
          <Box style={styles} className="login-phase">
            <Stack gap="md">
              <Text size="sm" c="dimmed">
                برای بازیابی رمز عبور، نام کاربری یا ایمیل خود را وارد کنید.
              </Text>
              <TextInput
                label="نام کاربری یا ایمیل"
                placeholder="نام کاربری یا ایمیل خود را وارد کنید"
                withAsterisk
                {...requestForm.getInputProps('account')}
              />
            </Stack>
          </Box>
        )}
      </Transition>

      <Transition mounted={step === 2} transition="slide-up" duration={350} timingFunction="ease" keepMounted>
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
                  success={verifyForm.values.code.length === 6}
                  error={!!verifyForm.errors.code}
                  value={verifyForm.values.code}
                  onChange={(v) => verifyForm.setFieldValue('code', v)}
                />
              </Stack>
              <Box flex="1" />
            </Box>
          </Box>
        )}
      </Transition>

      <Transition mounted={step === 3} transition="slide-up" duration={350} timingFunction="ease" keepMounted>
        {(styles) => (
          <Box style={styles} className="login-phase">
            <Stack gap="md">
              <PasswordInput
                label="رمز عبور جدید"
                withAsterisk
                dir="ltr"
                className="password-input-ltr"
                {...resetForm.getInputProps('newPassword')}
              />
              <PasswordInput
                label="تکرار رمز عبور جدید"
                withAsterisk
                dir="ltr"
                className="password-input-ltr"
                {...resetForm.getInputProps('confirmPassword')}
              />
              <Text size="xs" c="dimmed">
                رمز عبور باید شامل حروف بزرگ، حروف کوچک، عدد و کاراکتر خاص باشد و حداقل ۸ کاراکتر باشد
              </Text>
            </Stack>
          </Box>
        )}
      </Transition>

      {step < 3 && (
        <Anchor component="button" type="button" size="sm" onClick={onBackToLogin} className="login-back-link">
          بازگشت به ورود
        </Anchor>
      )}

      <Button fullWidth mt="xl" color="#000" onClick={handleSubmit} loading={loading}>
        {submitLabel}
      </Button>
    </Box>
  );
}
