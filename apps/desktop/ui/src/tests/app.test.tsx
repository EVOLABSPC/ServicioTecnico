import { render, screen } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';

import type { AppInfo } from '../types-generated/AppInfo';

const requestAppInfoMock = vi.fn();

vi.mock('../ipc/app-info', () => ({
  requestAppInfo: () => requestAppInfoMock() as unknown,
}));

const REAL_INFO: AppInfo = {
  name: 'EVO CONTROLLER LAB',
  version: '0.1.0',
  target: 'x86_64-pc-windows-msvc',
  profile: 'release',
};

describe('ventana de la Fase 0', () => {
  it('muestra los valores reales del backend cuando el IPC responde', async () => {
    requestAppInfoMock.mockResolvedValue({ status: 'ok', info: REAL_INFO });

    const { App } = await import('../app/App');
    render(<App />);

    expect(await screen.findByText('0.1.0')).toBeInTheDocument();
    expect(screen.getByTestId('metric-app')).toHaveTextContent('EVO CONTROLLER LAB');
    expect(screen.getByTestId('metric-target')).toHaveTextContent('x86_64-pc-windows-msvc');
    expect(screen.getByTestId('metric-ipc')).toHaveTextContent('activo');
  });

  it('no inventa datos cuando no hay backend: avisa y deja el estado vacío', async () => {
    requestAppInfoMock.mockResolvedValue({ status: 'failed', reason: 'not-in-tauri' });

    const { App } = await import('../app/App');
    render(<App />);

    expect(await screen.findByText('no disponible (fuera de Tauri)')).toBeInTheDocument();
    expect(screen.getByTestId('metric-version')).toHaveTextContent('—');
    expect(screen.getByTestId('device-badge')).toHaveTextContent('Sin dispositivo');
    expect(screen.getByText('Sin mando conectado')).toBeInTheDocument();
  });

  it('mantiene el estado de compatibilidad visible en la barra superior', async () => {
    requestAppInfoMock.mockResolvedValue({ status: 'ok', info: REAL_INFO });

    const { App } = await import('../app/App');
    render(<App />);

    const badge = await screen.findByTestId('device-badge');
    expect(badge).toBeVisible();
    expect(badge.textContent).not.toMatch(/compatible universal/i);
  });
});
