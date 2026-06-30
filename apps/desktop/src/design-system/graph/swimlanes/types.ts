export interface SwimlaneSection {
  id: string;
  label: string;
  x: number;
  w: number;
}

export interface SwimlaneZoneData extends Record<string, unknown> {
  label: string;
}
