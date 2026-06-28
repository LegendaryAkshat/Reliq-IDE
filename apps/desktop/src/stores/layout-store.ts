import { create } from 'zustand';

interface LayoutState {
  sidebarOpen: boolean;
  panelOpen: boolean;
  setSidebarOpen: (open: boolean) => void;
  setPanelOpen: (open: boolean) => void;
}

export const useLayoutStore = create<LayoutState>((set) => ({
  sidebarOpen: true,
  panelOpen: true,
  setSidebarOpen: (sidebarOpen) => set({ sidebarOpen }),
  setPanelOpen: (panelOpen) => set({ panelOpen }),
}));
