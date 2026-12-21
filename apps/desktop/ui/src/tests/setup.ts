import '@testing-library/jest-dom/vitest';
import { cleanup } from '@testing-library/react';
import { afterEach } from 'vitest';

// Cada prueba parte de un DOM limpio: evita que un render condicione al siguiente.
afterEach(() => {
  cleanup();
});
