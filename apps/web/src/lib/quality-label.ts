import type { DataQuality } from '@taller-pro/shared';

export const qualityLabel: Record<DataQuality, string> = {
  REAL: 'Real',
  ESTIMATED: 'Estimado',
  INSUFFICIENT: 'Sin datos suficientes',
};
