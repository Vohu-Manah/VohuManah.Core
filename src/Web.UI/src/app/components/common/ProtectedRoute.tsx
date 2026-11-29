import { Navigate, Outlet, useLocation } from 'react-router-dom';
import { useAuth } from '@/app/context/AuthContext';
import { Loader, Center } from '@mantine/core';

type Props = {
  children?: React.ReactNode;
};

export default function ProtectedRoute({ children }: Props) {
  const { isAuthenticated, loading, authenticatorSetupRequired, user } = useAuth();
  const location = useLocation();

  if (loading) {
    return (
      <Center mih="100vh">
        <Loader />
      </Center>
    );
  }

  if (!isAuthenticated) {
    return <Navigate to="/login" replace />;
  }

  if (authenticatorSetupRequired && location.pathname !== '/authenticator') {
    return <Navigate to="/authenticator" replace />;
  }

  if (user?.mustChangePassword && location.pathname !== '/authenticator') {
    return <Navigate to="/authenticator" replace />;
  }

  return children ? <>{children}</> : <Outlet />;
}

