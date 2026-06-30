import {
  createRootRoute,
  createRoute,
  createRouter,
  Outlet,
  useLocation,
} from '@tanstack/react-router';

import { AboutPage } from '@/pages/about-page';
import { IdeRedirectPage } from '@/pages/ide-redirect-page';
import { LoginPage } from '@/pages/login-page';
import { SettingsPage } from '@/pages/settings-page';
import { SplashPage } from '@/pages/splash-page';
import { WelcomePage } from '@/pages/welcome-page';
import { WorkspaceGatePage } from '@/pages/workspace-gate-page';
import { TitleBar } from '@/components/TitleBar';
import { isTauri } from '@/lib/tauri';

const rootRoute = createRootRoute({
  component: RootComponent,
});

/** Splash uses its own window; main window gets a draggable title bar elsewhere. */
const HIDE_TITLE_BAR = new Set(['/']);

function RootComponent() {
  const location = useLocation();
  const showTitleBar = isTauri() && !HIDE_TITLE_BAR.has(location.pathname);

  return (
    <div className="flex h-screen flex-col overflow-hidden bg-surface-canvas text-cx-text">
      {showTitleBar && <TitleBar />}
      <div className="relative min-h-0 min-w-0 flex-1">
        <Outlet />
      </div>
    </div>
  );
}

const splashRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/',
  component: SplashPage,
});

const loginRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/login',
  component: LoginPage,
});

const welcomeRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/welcome',
  component: WelcomePage,
});

const workspaceRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/workspace',
  component: WorkspaceGatePage,
});

const ideRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/ide',
  component: IdeRedirectPage,
});

const settingsRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/settings',
  component: SettingsPage,
});

const aboutRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/about',
  component: AboutPage,
});

const routeTree = rootRoute.addChildren([
  splashRoute,
  loginRoute,
  welcomeRoute,
  workspaceRoute,
  ideRoute,
  settingsRoute,
  aboutRoute,
]);

export const router = createRouter({ routeTree });

declare module '@tanstack/react-router' {
  interface Register {
    router: typeof router;
  }
}
