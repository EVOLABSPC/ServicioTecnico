import { describe, expect, it } from 'vitest';
import { startOfLocalDay } from '../src/application/timezone.js';

describe('workshop-local day boundaries', () => {
  it('uses the configured Argentina calendar day instead of the server UTC day', () => {
    expect(startOfLocalDay(new Date('2026-12-21T04:00:00.000Z'), 'America/Argentina/Buenos_Aires').toISOString()).toBe('2026-12-21T03:00:00.000Z');
  });

  it('handles daylight-saving offsets at the start of a US spring-transition day', () => {
    expect(startOfLocalDay(new Date('2026-03-08T16:00:00.000Z'), 'America/New_York').toISOString()).toBe('2026-03-08T05:00:00.000Z');
  });

  it('handles daylight-saving offsets at the start of a US fall-transition day', () => {
    expect(startOfLocalDay(new Date('2026-11-01T16:00:00.000Z'), 'America/New_York').toISOString()).toBe('2026-11-01T04:00:00.000Z');
  });
});
