import { apiClient } from '@/app/services/api/client';

export type RequestPasswordResetRequest = {
  userId: string;
};

export type RequestPasswordResetResponse = {
  ok: boolean;
};

export type VerifyPasswordResetCodeRequest = {
  userId: string;
  code: string;
};

export type VerifyPasswordResetCodeResponse = {
  resetToken: string;
};

export type ResetPasswordRequest = {
  resetToken: string;
  newPassword: string;
};

export const resetPasswordService = {
  request: async (payload: RequestPasswordResetRequest): Promise<RequestPasswordResetResponse> =>
    (await apiClient.post<RequestPasswordResetResponse>('/library/users/request-password-reset', payload, {
      skipErrorHandling: true,
    } as never)).data,

  verify: async (payload: VerifyPasswordResetCodeRequest): Promise<VerifyPasswordResetCodeResponse> =>
    (await apiClient.post<VerifyPasswordResetCodeResponse>('/library/users/verify-password-reset-code', payload, {
      skipErrorHandling: true,
    } as never)).data,

  reset: async (payload: ResetPasswordRequest): Promise<boolean> => {
    await apiClient.post('/library/users/reset-password', payload, {
      skipErrorHandling: true,
    } as never);
    return true;
  },
};
