import { es, type Dictionary } from './es';

/** Idiomas disponibles. Solo español en la Fase 0; la estructura está preparada. */
export const LOCALES = ['es'] as const;

export type Locale = (typeof LOCALES)[number];

export const DEFAULT_LOCALE: Locale = 'es';

const dictionaries: Readonly<Record<Locale, Dictionary>> = { es };

/**
 * Devuelve el diccionario del idioma indicado.
 *
 * No hay detección automática de idioma del sistema en la Fase 0: el producto es
 * para un taller concreto y el español es el idioma de trabajo.
 */
export function messages(locale: Locale = DEFAULT_LOCALE): Dictionary {
  return dictionaries[locale];
}
