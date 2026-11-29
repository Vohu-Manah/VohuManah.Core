import { apiClient } from '@/app/services/api/client';

export type TotpEnrollment = {
  base32Secret: string;
  otpAuth: string;
  manualKey: string;
  issuer: string;
  accountName: string;
};

export type ConfirmResult = {
  recoveryCodes: string[] | null;
};

export type RegenerateResult = {
  recoveryCodes: string[];
};

export const authenticatorService = {
  setup: async (): Promise<TotpEnrollment> =>
    (await apiClient.post<TotpEnrollment>('/library/auth/authenticator/setup')).data,

  confirm: async (code: string): Promise<ConfirmResult> =>
    (await apiClient.post<ConfirmResult>('/library/auth/authenticator/confirm', { code })).data,

  disable: async (password: string): Promise<void> => {
    await apiClient.post('/library/auth/authenticator/disable', { password });
  },

  enable: async (): Promise<boolean> =>
    (await apiClient.post<boolean>('/library/auth/authenticator/enable')).data,
  revealQr: async (password: string): Promise<TotpEnrollment> =>
    (await apiClient.post<TotpEnrollment>('/library/auth/authenticator/reveal-qr', { password })).data,

  regenerateRecoveryCodes: async (): Promise<RegenerateResult> =>
    (await apiClient.post<RegenerateResult>('/library/auth/authenticator/regenerate-recovery-codes')).data,
};
