import { useEffect } from 'react';
import { useNavigate } from '@tanstack/react-router';
import { SplashScreen } from '@/features/splash/components/splash-screen';

export function SplashPage() {
  const navigate = useNavigate();

  useEffect(() => {
    if ((window as any).__TAURI_INTERNALS__) {
      import('@tauri-apps/api/webviewWindow')
        .then(({ getCurrentWebviewWindow }) => {
          const label = getCurrentWebviewWindow().label;
          if (label === 'main') {
            void navigate({ to: '/login', replace: true });
          }
        })
        .catch(console.error);
    }
  }, [navigate]);

  return <SplashScreen initialPhase="initializing" />;
}
