import { describe, expect, it, vi, beforeEach, afterEach } from 'vitest';

import type { AppInfo } from '../types-generated/AppInfo';

const invokeMock = vi.fn();

vi.mock('@tauri-apps/api/core', () => ({
  invoke: (...args: unknown[]) => invokeMock(...args) as unknown,
}));

const REAL_INFO: AppInfo = {
  name: 'EVO CONTROLLER LAB',
  version: '0.1.0',
  target: 'x86_64-pc-windows-msvc',
  profile: 'debug',
};

describe('ipc/app-info', () => {
  beforeEach(() => {
    invokeMock.mockReset();
    delete (window as unknown as Record<string, unknown>)['__TAURI_INTERNALS__'];
  });

  afterEach(() => {
    delete (window as unknown as Record<string, unknown>)['__TAURI_INTERNALS__'];
  });

  it('informa que no hay backend cuando se ejecuta fuera de Tauri', async () => {
    const { requestAppInfo, isTauriRuntime } = await import('../ipc/app-info');

    expect(isTauriRuntime()).toBe(false);
    const result = await requestAppInfo();
    expect(result).toEqual({ status: 'failed', reason: 'not-in-tauri' });
    expect(invokeMock).not.toHaveBeenCalled();
  });

  it('devuelve la identidad cuando el comando responde bien', async () => {
    (window as unknown as Record<string, unknown>)['__TAURI_INTERNALS__'] = {};
    invokeMock.mockResolvedValue(REAL_INFO);

    const { requestAppInfo } = await import('../ipc/app-info');
    const result = await requestAppInfo();

    expect(invokeMock).toHaveBeenCalledWith('app_info');
    expect(result).toEqual({ status: 'ok', info: REAL_INFO });
  });

  it('detecta un payload inesperado en lugar de renderizar valores vacíos', async () => {
    (window as unknown as Record<string, unknown>)['__TAURI_INTERNALS__'] = {};
    invokeMock.mockResolvedValue({ name: 'EVO' });

    const { requestAppInfo } = await import('../ipc/app-info');
    const result = await requestAppInfo();

    expect(result).toEqual({ status: 'failed', reason: 'unexpected-payload' });
  });

  it('trata un fallo del canal como error de IPC', async () => {
    (window as unknown as Record<string, unknown>)['__TAURI_INTERNALS__'] = {};
    invokeMock.mockRejectedValue(new Error('canal cerrado'));

    const { requestAppInfo } = await import('../ipc/app-info');
    const result = await requestAppInfo();

    expect(result).toEqual({ status: 'failed', reason: 'ipc-error' });
  });
});
