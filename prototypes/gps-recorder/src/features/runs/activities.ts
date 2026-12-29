export const ACTIVITIES = [
  'running',
  'walking',
  'cycling',
  'kickScooter',
  'crossCountrySkiing',
  'inlineSkating',
  'skateboarding',
  'eBike',
  'eScooter',
  'vehicle',
] as const;

export type Activity = (typeof ACTIVITIES)[number];
