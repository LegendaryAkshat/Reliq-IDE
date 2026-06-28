import { create } from 'zustand';

interface AiState {
  isPanelOpen: boolean;
  setPanelOpen: (open: boolean) => void;
}

export const useAiStore = create<AiState>((set) => ({
  isPanelOpen: false,
  setPanelOpen: (isPanelOpen) => set({ isPanelOpen }),
}));
