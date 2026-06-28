import { create } from 'zustand';

interface TerminalState {
  sessionCount: number;
  setSessionCount: (count: number) => void;
}

export const useTerminalStore = create<TerminalState>((set) => ({
  sessionCount: 0,
  setSessionCount: (sessionCount) => set({ sessionCount }),
}));
