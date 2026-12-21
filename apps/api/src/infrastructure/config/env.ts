import 'dotenv/config';
import { z } from 'zod';

const EnvironmentSchema = z.object({
  DATABASE_URL: z.string().url().startsWith('postgresql://'),
  NODE_ENV: z.enum(['development', 'test', 'production']).default('development'),
  API_PORT: z.coerce.number().int().min(1).max(65535).default(4000),
  WEB_ORIGIN: z.string().url(),
  ACCESS_TOKEN_SECRET: z.string().min(32),
});

export type Environment = z.infer<typeof EnvironmentSchema>;
export const loadEnvironment = (source: NodeJS.ProcessEnv = process.env): Environment => {
  const result = EnvironmentSchema.safeParse(source);
  if (!result.success) {
    const issues = result.error.issues.map((issue) => `${issue.path.join('.')}: ${issue.message}`);
    throw new Error(`Invalid environment configuration:\n${issues.join('\n')}`);
  }
  return result.data;
};
