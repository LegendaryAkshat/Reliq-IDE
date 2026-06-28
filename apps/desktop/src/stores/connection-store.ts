import { create } from 'zustand';

interface ConnectionState {
  isConnected: boolean;
  hostName: string | null;
  setConnection: (isConnected: boolean, hostName?: string | null) => void;
}

export const useConnectionStore = create<ConnectionState>((set) => ({
  isConnected: false,
  hostName: null,
  setConnection: (isConnected, hostName = null) => set({ isConnected, hostName }),
}));
