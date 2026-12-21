import { z } from 'zod';

export const WorkshopSettingsSchema = z.object({
  name: z.string().trim().min(1).max(160),
  currency: z.string().regex(/^[A-Z]{3}$/),
  timeZone: z.string().min(1).refine((value) => {
    try { new Intl.DateTimeFormat('es-AR', { timeZone: value }); return true; }
    catch { return false; }
  }, 'La zona horaria no es válida.'),
  taxConfiguration: z.record(z.string(), z.unknown()),
  logoUrl: z.string().url().nullable(),
});
export type WorkshopSettings = z.infer<typeof WorkshopSettingsSchema>;
