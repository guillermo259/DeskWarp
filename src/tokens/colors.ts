export const colors = {
  canvas: '#0E0F12',
  surface: '#15161A',
  'surface-hover': '#181A1F',
  elevated: '#1B1D22',
  raised: '#202228',
  line: '#262930',
  'line-strong': '#3A3D45',
  ink: '#F5F5F3',
  muted: '#A1A69B',
  'muted-soft': '#858A80',
  lime: '#D8FF00',
  'lime-hover': '#E4FF3D',
  'lime-active': '#C6EB00',
  danger: '#BE3439',
  'danger-hover': '#CD3F44',
  'danger-surface': '#2A1719',
  'danger-border': '#5A2A2E',
  'danger-text': '#FF8A8A',
  overlay: 'rgba(6, 7, 9, 0.68)',
} as const;

export type ColorToken = keyof typeof colors;
