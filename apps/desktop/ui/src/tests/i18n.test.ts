import { describe, expect, it } from 'vitest';

import { DEFAULT_LOCALE, LOCALES, messages } from '../i18n';

/**
 * Recorre el diccionario y devuelve las rutas con cadenas vacías.
 * Un texto vacío en la interfaz es un fallo de producto, no un detalle estético.
 */
function emptyPaths(value: unknown, path = ''): string[] {
  if (typeof value === 'string') {
    return value.trim().length === 0 ? [path || '<raíz>'] : [];
  }
  if (Array.isArray(value)) {
    return value.flatMap((item, index) => emptyPaths(item, `${path}[${String(index)}]`));
  }
  if (typeof value === 'object' && value !== null) {
    return Object.entries(value).flatMap(([key, nested]) =>
      emptyPaths(nested, path ? `${path}.${key}` : key),
    );
  }
  return [];
}

describe('diccionario i18n', () => {
  it('declara español como idioma por defecto', () => {
    expect(DEFAULT_LOCALE).toBe('es');
    expect(LOCALES).toContain('es');
  });

  it('no contiene textos vacíos', () => {
    for (const locale of LOCALES) {
      expect(emptyPaths(messages(locale))).toEqual([]);
    }
  });

  it('cubre las claves que usa la ventana de la Fase 0', () => {
    const dictionary = messages();

    expect(dictionary.topbar.deviceSlotEmpty.length).toBeGreaterThan(0);
    expect(dictionary.emptyState.steps.length).toBeGreaterThanOrEqual(3);
    expect(dictionary.telemetry.ipcOk.length).toBeGreaterThan(0);
    expect(dictionary.statusline.enginePending).toContain('Fase 1');
  });
});
