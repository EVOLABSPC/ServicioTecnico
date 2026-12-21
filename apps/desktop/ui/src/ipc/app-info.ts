import { invoke } from '@tauri-apps/api/core';
import type { AppInfo } from '../types-generated/AppInfo';

/** Motivos por los que no se pudo obtener la identidad del binario. */
export type AppInfoFailureReason = 'not-in-tauri' | 'ipc-error' | 'unexpected-payload';

export type AppInfoResult =
  | { readonly status: 'ok'; readonly info: AppInfo }
  | { readonly status: 'failed'; readonly reason: AppInfoFailureReason };

/**
 * ¿Estamos dentro del contenedor Tauri?
 *
 * En desarrollo web (navegador) no hay backend y la interfaz debe decirlo en lugar
 * de inventar datos.
 */
export function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null;
}

/**
 * Comprueba la forma del DTO en tiempo de ejecución.
 *
 * Protege contra la deriva entre el backend y la interfaz: si el comando devuelve
 * algo distinto de lo declarado en `types-generated`, se informa como error de
 * canal en vez de renderizar valores indefinidos.
 */
export function isAppInfo(value: unknown): value is AppInfo {
  if (!isRecord(value)) {
    return false;
  }
  return (
    typeof value['name'] === 'string' &&
    typeof value['version'] === 'string' &&
    typeof value['target'] === 'string' &&
    typeof value['profile'] === 'string'
  );
}

/** Pide al backend la identidad real del binario en ejecución. */
export async function requestAppInfo(): Promise<AppInfoResult> {
  if (!isTauriRuntime()) {
    return { status: 'failed', reason: 'not-in-tauri' };
  }

  try {
    const payload: unknown = await invoke<unknown>('app_info');
    if (!isAppInfo(payload)) {
      return { status: 'failed', reason: 'unexpected-payload' };
    }
    return { status: 'ok', info: payload };
  } catch {
    return { status: 'failed', reason: 'ipc-error' };
  }
}
