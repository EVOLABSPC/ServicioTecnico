import type { Permission } from '@taller-pro/shared';

export type AuthContext = {
  userId: string;
  workshopId: string;
  name: string;
  email: string;
  mustChangePassword: boolean;
  permissions: readonly Permission[];
};

declare global {
  // Express request augmentation is required for the auth middleware contract.
  // eslint-disable-next-line @typescript-eslint/no-namespace
  namespace Express {
    interface Request {
      auth?: AuthContext;
    }
  }
}
