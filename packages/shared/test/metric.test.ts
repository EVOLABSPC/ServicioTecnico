import { describe, expect, it } from 'vitest';
import { z } from 'zod';
import { createMetric, hasPermission, isPermission, MetricSchema, WorkshopSettingsSchema } from '../src/index.js';

const period = { from: '2026-01-01T00:00:00.000Z', to: '2026-01-31T23:59:59.000Z' };
describe('metric contract', () => {
  it('accepts insufficient metrics without fabricating a value', () => {
    const metric = createMetric({ value: null, quality: 'INSUFFICIENT', sampleSize: 0, period, assumptions: ['No source yet'], source: 'finance module' });
    expect(MetricSchema(z.number()).safeParse(metric).success).toBe(true);
  });
  it('rejects a value marked insufficient', () => {
    expect(() => createMetric({ value: 0, quality: 'INSUFFICIENT', sampleSize: 0, period, assumptions: [], source: 'none' })).toThrow();
  });
});
describe('workshop input schema', () => {
  it('rejects a non-ISO currency code', () => {
    expect(WorkshopSettingsSchema.safeParse({ name: 'Taller', currency: 'peso', timeZone: 'America/Argentina/Buenos_Aires', taxConfiguration: {}, logoUrl: null }).success).toBe(false);
  });
});
describe('permission contract', () => {
  it('validates catalog permissions and requires exact grants', () => {
    expect(isPermission('orders:read')).toBe(true);
    expect(isPermission('orders:root')).toBe(false);
    expect(hasPermission(new Set(['orders:read']), 'orders:read')).toBe(true);
    expect(hasPermission(new Set(['orders:read']), 'orders:create')).toBe(false);
  });
});
