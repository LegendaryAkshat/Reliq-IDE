import {
  createRootRoute,
  createRoute,
  createRouter,
  Outlet,
  useLocation,
} from '@tanstack/react-router';

import { AboutPage } from '@/pages/about-page';
import { IdePage } from '@/pages/ide-page';
import { LoginPage } from '@/pages/login-page';
import { SettingsPage } from '@/pages/settings-page';
import { SplashPage } from '@/pages/splash-page';
import { WorkspacePage } from '@/pages/workspace-page';
import { TitleBar } from '@/components/TitleBar';

const rootRoute = createRootRoute({
  component: RootComponent,
});

function RootComponent() {
  const location = useLocation();
  const isSplashOrLogin = location.pathname === "/" || location.pathname === "/login";

  return (
    <div className="flex h-screen flex-col overflow-hidden bg-[rgb(var(--color-background-primary))] text-white">
      {!isSplashOrLogin && <TitleBar />}
      <div className="flex-1 min-h-0 relative">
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

const workspaceRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/workspace',
  component: WorkspacePage,
});

const ideRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/ide',
  component: IdePage,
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
