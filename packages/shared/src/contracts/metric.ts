import { z } from 'zod';

export const DataQualitySchema = z.enum(['REAL', 'ESTIMATED', 'INSUFFICIENT']);
export type DataQuality = z.infer<typeof DataQualitySchema>;

export const MetricSchema = <T extends z.ZodType>(value: T) =>
  z.object({
    value: value.nullable(),
    quality: DataQualitySchema,
    sampleSize: z.number().int().nonnegative(),
    period: z.object({ from: z.string().datetime(), to: z.string().datetime() }),
    assumptions: z.array(z.string()),
    source: z.string().min(1),
  });

export type Metric<T> = {
  value: T | null;
  quality: DataQuality;
  sampleSize: number;
  period: { from: string; to: string };
  assumptions: string[];
  source: string;
};

export const createMetric = <T>(input: Metric<T>): Metric<T> => {
  if (input.quality === 'INSUFFICIENT' && input.value !== null) {
    throw new Error('INSUFFICIENT metrics must not expose a numeric value.');
  }
  if (input.quality !== 'INSUFFICIENT' && input.value === null) {
    throw new Error(`${input.quality} metrics must include a value.`);
  }
  return input;
};
