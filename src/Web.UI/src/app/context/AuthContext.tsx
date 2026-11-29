import { createContext, useContext, useEffect, useMemo, useState } from 'react';
import type { LoginRequest } from '@/app/services/auth/authService';
import { login, refresh, revoke } from '@/app/services/auth/authService';
import { clearAuthMetadata, getAuthMetadata } from '@/app/services/api/tokenStore';
import { appMessage } from '@/app/messages/appMessages';
import type { UserProfile } from '@/app/models/user';
import { userService } from '@/app/services/library/userService';

type AuthState = {
  user: UserProfile | null;
  isAuthenticated: boolean;
  authenticatorSetupRequired: boolean;
};

type LoginOutcome = 'authenticated' | 'two-factor' | 'setup-required';

type AuthContextValue = {
  user: UserProfile | null;
  isAuthenticated: boolean;
  loading: boolean;
  authenticatorSetupRequired: boolean;
  can: (permission: string) => boolean;
  login: (payload: LoginRequest) => Promise<LoginOutcome>;
  completeTwoFactor: (userName: string, fullName: string) => Promise<void>;
  markAuthenticatorSetupComplete: () => Promise<void>;
  logout: () => Promise<void>;
  refreshProfile: () => Promise<void>;
};

const AuthContext = createContext<AuthContextValue | undefined>(undefined);

async function loadProfilePermissions(userName: string | undefined, fullName: string | undefined): Promise<UserProfile | null> {
  try {
    const profile = await userService.getCurrentProfile();
    return {
      userName: profile.userName ?? userName,
      fullName: profile.fullName ?? fullName,
      name: profile.name,
      lastName: profile.lastName,
      email: profile.email,
      phoneNumber: profile.phoneNumber,
      permissions: profile.permissions ?? [],
      isAuthenticatorEnabled: profile.isAuthenticatorEnabled,
      mustChangePassword: profile.mustChangePassword,
    };
  } catch {
    return { userName: userName ?? '', fullName: fullName ?? '', permissions: [] };
  }
}

export function AuthProvider({ children }: { children: React.ReactNode }) {
  const [state, setState] = useState<AuthState>({
    user: null,
    isAuthenticated: false,
    authenticatorSetupRequired: false,
  });
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    const metadata = getAuthMetadata();
    if (!metadata) {
      setLoading(false);
      return;
    }

    refresh()
      .then(async (res) => {
        const profile = await loadProfilePermissions(res.userName, res.fullName);
        setState({ user: profile, isAuthenticated: true, authenticatorSetupRequired: !!res.authenticatorSetupRequired });
      })
      .catch(() => {
        clearAuthMetadata();
        if (typeof window !== 'undefined') {
          window.location.hash = '#/login';
        }
      })
      .finally(() => setLoading(false));
  }, []);

  const handleLogin = async (payload: LoginRequest): Promise<LoginOutcome> => {
    const result = await login(payload);

    if (result.requiresTwoFactor) {
      if (result.accessToken) {
        sessionStorage.setItem('login_challenge_token', result.accessToken);
        sessionStorage.setItem('login_user_name', result.userName);
      }
      return 'two-factor';
    }

    const profile = await loadProfilePermissions(result.userName, result.fullName);
    const setupRequired = !!result.authenticatorSetupRequired;
    const profileWithFlag = profile ? { ...profile, mustChangePassword: result.mustChangePassword ?? profile.mustChangePassword } : profile;
    setState({ user: profileWithFlag, isAuthenticated: true, authenticatorSetupRequired: setupRequired });
    appMessage.success('ok');
    return setupRequired ? 'setup-required' : 'authenticated';
  };

  const handleLogout = async () => {
    try {
      await revoke();
    } finally {
      setState({ user: null, isAuthenticated: false, authenticatorSetupRequired: false });
    }
  };

  const handleCompleteTwoFactor = async (userName: string, fullName: string) => {
    const profile = await loadProfilePermissions(userName, fullName);
    setState({ user: profile, isAuthenticated: true, authenticatorSetupRequired: false });
    appMessage.success('ok');
  };

  const handleAuthenticatorSetupComplete = async () => {
    try {
      await refresh();
      const profile = await loadProfilePermissions(state.user?.userName, state.user?.fullName);
      setState({ user: profile, isAuthenticated: true, authenticatorSetupRequired: false });
    } catch {
      setState((prev) => ({ ...prev, authenticatorSetupRequired: false }));
    }
  };

  const handleRefreshProfile = async () => {
    const profile = await loadProfilePermissions(state.user?.userName, state.user?.fullName);
    if (profile) {
      setState((prev) => ({ ...prev, user: profile }));
    }
  };

  const value = useMemo<AuthContextValue>(
    () => ({
      user: state.user,
      isAuthenticated: state.isAuthenticated,
      loading,
      authenticatorSetupRequired: state.authenticatorSetupRequired,
      can: (permission: string) => {
        if (!state.isAuthenticated) return false;
        const perms = state.user?.permissions;
        return !!perms && perms.includes(permission);
      },
      login: handleLogin,
      completeTwoFactor: handleCompleteTwoFactor,
      markAuthenticatorSetupComplete: handleAuthenticatorSetupComplete,
      logout: handleLogout,
      refreshProfile: handleRefreshProfile,
    }),
    [state.user, state.isAuthenticated, state.authenticatorSetupRequired, loading],
  );

  return <AuthContext.Provider value={value}>{children}</AuthContext.Provider>;
}

export function useAuth() {
  const ctx = useContext(AuthContext);
  if (!ctx) {
    throw new Error('useAuth must be used within AuthProvider');
  }
  return ctx;
}
