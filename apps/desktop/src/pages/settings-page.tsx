import { SettingsIcon } from '@reliq/icons';
import { Button, Card, CardContent, CardDescription, CardHeader, CardTitle } from '@reliq/ui';
import type { LogLevel, ThemeMode } from '@reliq/types';
import { Link } from '@tanstack/react-router';

import { useSettingsStore, useThemeStore } from '@/stores';

const logLevels: LogLevel[] = ['trace', 'debug', 'info', 'warn', 'error'];
const themeModes: ThemeMode[] = ['light', 'dark', 'system'];

export function SettingsPage() {
  const logLevel = useSettingsStore((state) => state.logLevel);
  const setLogLevel = useSettingsStore((state) => state.setLogLevel);
  const telemetryEnabled = useSettingsStore((state) => state.telemetryEnabled);
  const setTelemetryEnabled = useSettingsStore((state) => state.setTelemetryEnabled);
  const themeMode = useThemeStore((state) => state.mode);
  const setThemeMode = useThemeStore((state) => state.setMode);

  return (
    <div className="min-h-screen bg-[rgb(var(--color-background-primary))] p-6">
      <div className="mx-auto max-w-2xl space-y-6">
        <div className="flex items-center gap-3">
          <div className="flex h-10 w-10 items-center justify-center rounded-[var(--radius-md)] bg-[rgb(var(--color-background-tertiary))] text-[rgb(var(--color-accent-primary))]">
            <SettingsIcon size={20} />
          </div>
          <div>
            <h1 className="text-[length:var(--font-size-2xl)] font-semibold">Settings</h1>
            <p className="text-[length:var(--font-size-sm)] text-[rgb(var(--color-foreground-muted))]">
              Application preferences and environment configuration
            </p>
          </div>
        </div>

        <Card>
          <CardHeader>
            <CardTitle>Appearance</CardTitle>
            <CardDescription>Select the application theme</CardDescription>
          </CardHeader>
          <CardContent className="flex flex-wrap gap-2">
            {themeModes.map((mode) => (
              <Button
                key={mode}
                variant={themeMode === mode ? 'primary' : 'secondary'}
                size="sm"
                onClick={() => setThemeMode(mode)}
              >
                {mode.charAt(0).toUpperCase() + mode.slice(1)}
              </Button>
            ))}
          </CardContent>
        </Card>

        <Card>
          <CardHeader>
            <CardTitle>Logging</CardTitle>
            <CardDescription>Configure frontend log verbosity</CardDescription>
          </CardHeader>
          <CardContent className="flex flex-wrap gap-2">
            {logLevels.map((level) => (
              <Button
                key={level}
                variant={logLevel === level ? 'primary' : 'secondary'}
                size="sm"
                onClick={() => setLogLevel(level)}
              >
                {level.toUpperCase()}
              </Button>
            ))}
          </CardContent>
        </Card>

        <Card>
          <CardHeader>
            <CardTitle>Telemetry</CardTitle>
            <CardDescription>Diagnostic data collection preferences</CardDescription>
          </CardHeader>
          <CardContent>
            <Button
              variant={telemetryEnabled ? 'primary' : 'secondary'}
              onClick={() => setTelemetryEnabled(!telemetryEnabled)}
            >
              {telemetryEnabled ? 'Enabled' : 'Disabled'}
            </Button>
          </CardContent>
        </Card>

        <Link to="/workspace">
          <Button variant="ghost">Back to Workspaces</Button>
        </Link>
      </div>
    </div>
  );
}
