import { create } from 'zustand';

interface JobsState {
  activeJobCount: number;
  setActiveJobCount: (count: number) => void;
}

export const useJobsStore = create<JobsState>((set) => ({
  activeJobCount: 0,
  setActiveJobCount: (activeJobCount) => set({ activeJobCount }),
}));
