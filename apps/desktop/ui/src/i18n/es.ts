/**
 * Diccionario en español (idioma por defecto del producto).
 *
 * El tipo `Dictionary` se deriva de este objeto, de modo que cualquier idioma
 * futuro debe cubrir exactamente la misma estructura: si falta una clave o sobra
 * otra, TypeScript falla en compilación. No hay cadenas sueltas en los componentes.
 */
export const es = {
  app: {
    brandLead: 'EVO',
    brandRest: 'CONTROLLER LAB',
    phase: 'Fase 0',
  },
  topbar: {
    deviceSlotEmpty: 'Sin dispositivo',
    buildLabel: 'build',
  },
  emptyState: {
    title: 'Sin mando conectado',
    intro:
      'Conecta un mando por USB. La aplicación lo detectará automáticamente cuando el motor de lectura esté disponible.',
    steps: [
      'Conecta el mando con un cable USB de datos (no solo de carga).',
      'Cierra Steam, DS4Windows o HidHide si el mando no aparece: pueden acapararlo.',
      'Espera la detección automática: la identificación y la lectura aparecerán aquí.',
    ],
    note: 'Esta ventana no muestra datos de ejemplo. Si no hay un mando real conectado, no hay nada que mostrar.',
  },
  telemetry: {
    title: 'Telemetría del binario',
    appLabel: 'Aplicación',
    versionLabel: 'Versión',
    targetLabel: 'Objetivo',
    profileLabel: 'Perfil',
    ipcLabel: 'Canal IPC',
    ipcOk: 'activo',
    ipcUnavailableOutside: 'no disponible (fuera de Tauri)',
    ipcError: 'error de canal',
    pending: '—',
  },
  statusline: {
    phase: 'Fase 0 · esqueleto, arquitectura y decisiones',
    enginePending: 'Motor de lectura: no implementado (Fase 1)',
    compatPolicy: 'Compatibilidad: sin dispositivo',
  },
} as const;

/** Estructura que debe cumplir todo diccionario de idioma. */
export type Dictionary = typeof es;
