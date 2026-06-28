import { create } from 'zustand';

interface DatasetsState {
  selectedDatasetId: string | null;
  setSelectedDatasetId: (datasetId: string | null) => void;
}

export const useDatasetsStore = create<DatasetsState>((set) => ({
  selectedDatasetId: null,
  setSelectedDatasetId: (selectedDatasetId) => set({ selectedDatasetId }),
}));
