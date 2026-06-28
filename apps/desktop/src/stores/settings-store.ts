import type { LogLevel } from '@reliq/types';
import { create } from 'zustand';

interface SettingsState {
  logLevel: LogLevel;
  telemetryEnabled: boolean;
  setLogLevel: (logLevel: LogLevel) => void;
  setTelemetryEnabled: (enabled: boolean) => void;
}

export const useSettingsStore = create<SettingsState>((set) => ({
  logLevel: 'info',
  telemetryEnabled: false,
  setLogLevel: (logLevel) => set({ logLevel }),
  setTelemetryEnabled: (telemetryEnabled) => set({ telemetryEnabled }),
}));
