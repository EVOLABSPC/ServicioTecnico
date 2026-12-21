import { useEffect, useState, type ReactElement } from 'react';

import { messages } from '../i18n';
import { requestAppInfo, type AppInfoResult } from '../ipc/app-info';

const t = messages();

type LoadState = { readonly status: 'loading' } | AppInfoResult;

type Tone = 'ok' | 'review' | 'muted';

interface IpcLabel {
  readonly text: string;
  readonly tone: Tone;
}

function describeIpc(state: LoadState): IpcLabel {
  if (state.status === 'loading') {
    return { text: t.telemetry.pending, tone: 'muted' };
  }
  if (state.status === 'ok') {
    return { text: t.telemetry.ipcOk, tone: 'ok' };
  }
  switch (state.reason) {
    case 'not-in-tauri':
      return { text: t.telemetry.ipcUnavailableOutside, tone: 'muted' };
    case 'unexpected-payload':
    case 'ipc-error':
      return { text: t.telemetry.ipcError, tone: 'review' };
  }
}

/**
 * Ventana mínima de la Fase 0.
 *
 * No muestra ningún dato de dispositivo: el motor de lectura no existe todavía y
 * la política del proyecto prohíbe los datos de ejemplo (R3). Lo único que se pinta
 * son valores reales del binario en ejecución, obtenidos por IPC.
 */
export function App(): ReactElement {
  const [state, setState] = useState<LoadState>({ status: 'loading' });

  useEffect(() => {
    let active = true;

    void requestAppInfo().then((result) => {
      if (active) {
        setState(result);
      }
    });

    return () => {
      active = false;
    };
  }, []);

  const info = state.status === 'ok' ? state.info : undefined;
  const ipc = describeIpc(state);

  return (
    <div className="evo-shell">
      <header className="evo-topbar">
        <div className="evo-brand">
          <strong>{t.app.brandLead}</strong>
          <span>{t.app.brandRest}</span>
        </div>

        <span className="evo-badge" data-testid="device-badge">
          <span className="evo-badge__mark" aria-hidden="true" />
          {t.topbar.deviceSlotEmpty}
        </span>

        <span className="evo-topbar__spacer" />

        <span className="evo-topbar__build" data-testid="build-line">
          {t.topbar.buildLabel} {info?.version ?? t.telemetry.pending}
        </span>
      </header>

      <main className="evo-stage">
        <section className="evo-empty" aria-labelledby="evo-empty-title">
          <h1 id="evo-empty-title">{t.emptyState.title}</h1>
          <p>{t.emptyState.intro}</p>
          <ol>
            {t.emptyState.steps.map((step) => (
              <li key={step}>{step}</li>
            ))}
          </ol>
          <p className="evo-note">{t.emptyState.note}</p>
        </section>
      </main>

      <aside className="evo-telemetry" aria-labelledby="evo-telemetry-title">
        <h2 id="evo-telemetry-title">{t.telemetry.title}</h2>
        <dl className="evo-metrics">
          <div className="evo-metric">
            <dt>{t.telemetry.appLabel}</dt>
            <dd data-testid="metric-app">{info?.name ?? t.telemetry.pending}</dd>
          </div>
          <div className="evo-metric">
            <dt>{t.telemetry.versionLabel}</dt>
            <dd data-testid="metric-version">{info?.version ?? t.telemetry.pending}</dd>
          </div>
          <div className="evo-metric">
            <dt>{t.telemetry.targetLabel}</dt>
            <dd data-testid="metric-target">{info?.target ?? t.telemetry.pending}</dd>
          </div>
          <div className="evo-metric">
            <dt>{t.telemetry.profileLabel}</dt>
            <dd data-testid="metric-profile">{info?.profile ?? t.telemetry.pending}</dd>
          </div>
          <div className="evo-metric">
            <dt>{t.telemetry.ipcLabel}</dt>
            <dd data-state={ipc.tone} data-testid="metric-ipc">
              {ipc.text}
            </dd>
          </div>
        </dl>
      </aside>

      <footer className="evo-statusline">
        <span className="evo-statusline__code">{t.app.phase}</span>
        <span>{t.statusline.enginePending}</span>
        <span>{t.statusline.compatPolicy}</span>
      </footer>
    </div>
  );
}
