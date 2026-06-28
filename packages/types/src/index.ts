export type LogLevel = 'debug' | 'info' | 'warn' | 'error' | 'trace';

export type ApplicationEnvironment = 'development' | 'testing' | 'production';

export type ThemeMode = 'light' | 'dark' | 'system';

export interface PlatformVersion {
  major: number;
  minor: number;
  patch: number;
  label: string;
}

export interface DiagnosticsInfo {
  platformVersion: string;
  rustEdition: string;
  services: {
    terminal: string;
    jobs: string;
    datasets: string;
    workspace: string;
  };
}

export interface SettingsInfo {
  environment: ApplicationEnvironment;
  applicationName: string;
  logLevel: LogLevel;
}

export interface ServiceStatus {
  status: string;
}

export interface TerminalStatus extends ServiceStatus {
  sessionCount: number;
}

export interface JobsStatus extends ServiceStatus {
  activeJobs: number;
}

export interface DatasetsStatus extends ServiceStatus {
  datasetCount: number;
}

export interface WorkspaceStatus extends ServiceStatus {
  workspaceName: string;
}
