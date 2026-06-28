import { invoke } from '@tauri-apps/api/core';
import type { DiagnosticsInfo, SettingsInfo } from '@reliq/types';

export async function fetchDiagnostics(): Promise<DiagnosticsInfo> {
  const response = await invoke<{
    platform_version: string;
    rust_edition: string;
    services: {
      terminal: string;
      jobs: string;
      datasets: string;
      workspace: string;
    };
  }>('get_diagnostics');

  return {
    platformVersion: response.platform_version,
    rustEdition: response.rust_edition,
    services: response.services,
  };
}

export async function fetchSettings(): Promise<SettingsInfo> {
  const response = await invoke<{
    environment: SettingsInfo['environment'];
    application_name: string;
    log_level: SettingsInfo['logLevel'];
  }>('get_settings');

  return {
    environment: response.environment,
    applicationName: response.application_name,
    logLevel: response.log_level,
  };
}

export async function fetchHealthCheck(): Promise<string> {
  return invoke<string>('health_check');
}
