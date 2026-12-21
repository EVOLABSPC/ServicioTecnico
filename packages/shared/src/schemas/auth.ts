import { z } from 'zod';

const PasswordSchema = z.string().min(12).max(128).refine((value) => new TextEncoder().encode(value).byteLength <= 72, 'La contraseña no puede superar 72 bytes.');
export const SetupOwnerSchema = z.object({ name: z.string().trim().min(2).max(120), email: z.string().trim().email().max(254).transform((value) => value.toLowerCase()), password: PasswordSchema });
export const LoginSchema = z.object({ email: z.string().trim().email().max(254).transform((value) => value.toLowerCase()), password: z.string().min(1).max(128) });
export const ChangePasswordSchema = z.object({ currentPassword: z.string().min(1).max(128), newPassword: PasswordSchema });
export const CreateUserSchema = z.object({
  name: z.string().trim().min(2).max(120),
  email: z.string().trim().email().max(254).transform((value) => value.toLowerCase()),
  password: PasswordSchema,
  roleCodes: z.array(z.enum(['OWNER', 'ADMIN', 'TECHNICIAN', 'RECEPTION', 'VIEWER'])).min(1).max(5),
});
export const UpdateUserSchema = z.object({
  active: z.boolean().optional(),
  password: PasswordSchema.optional(),
  roleCodes: z.array(z.enum(['OWNER', 'ADMIN', 'TECHNICIAN', 'RECEPTION', 'VIEWER'])).min(1).max(5).optional(),
}).refine((value) => Object.keys(value).length > 0, 'Se requiere al menos un cambio.');
export type SetupOwnerInput = z.infer<typeof SetupOwnerSchema>;
export type LoginInput = z.infer<typeof LoginSchema>;
export type CreateUserInput = z.infer<typeof CreateUserSchema>;
export type UpdateUserInput = z.infer<typeof UpdateUserSchema>;
