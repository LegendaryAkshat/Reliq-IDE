import { create } from 'zustand';

interface EditorState {
  activeFilePath: string | null;
  setActiveFilePath: (filePath: string | null) => void;
}

export const useEditorStore = create<EditorState>((set) => ({
  activeFilePath: null,
  setActiveFilePath: (filePath) => set({ activeFilePath: filePath }),
}));
