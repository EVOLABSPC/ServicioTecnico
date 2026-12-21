import React from 'react';
import { createRoot } from 'react-dom/client';
import './styles.css';

function App() {
  return (
    <main className="min-h-screen bg-canvas px-6 py-16 text-slate-100 sm:px-12">
      <section className="mx-auto max-w-3xl">
        <div className="mb-12 flex items-center gap-3">
          <div className="grid h-11 w-11 place-items-center rounded-xl bg-accent font-black text-canvas">T</div>
          <div><p className="text-xs font-semibold uppercase tracking-[0.24em] text-accent">Taller Pro</p><p className="text-sm text-muted">Plataforma de gestión</p></div>
        </div>
        <h1 className="max-w-2xl text-4xl font-semibold tracking-tight sm:text-5xl">Fundación del taller, con datos confiables.</h1>
        <p className="mt-5 max-w-xl leading-7 text-muted">La aplicación está en construcción. Esta versión inicial prepara la base técnica; todavía no presenta datos operativos ni módulos incompletos como si estuvieran disponibles.</p>
        <div className="mt-10 rounded-card border border-line bg-panel p-5 shadow-panel">
          <div className="flex items-center gap-3"><span className="h-2.5 w-2.5 rounded-full bg-warning"/><h2 className="font-medium">Fundación en progreso</h2></div>
          <p className="mt-3 text-sm leading-6 text-muted">Los flujos de autenticación, dashboard y configuración se habilitarán cuando cuenten con persistencia y controles de acceso verificados.</p>
        </div>
      </section>
    </main>
  );
}

createRoot(document.getElementById('root')!).render(<React.StrictMode><App /></React.StrictMode>);
if ('serviceWorker' in navigator && import.meta.env.PROD) {
  window.addEventListener('load', () => void navigator.serviceWorker.register('/service-worker.js'));
}

