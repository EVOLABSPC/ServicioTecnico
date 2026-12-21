import { jsx as _jsx, jsxs as _jsxs } from "react/jsx-runtime";
import React from 'react';
import { createRoot } from 'react-dom/client';
import './styles.css';
function App() {
    return (_jsx("main", { className: "min-h-screen bg-canvas px-6 py-16 text-slate-100 sm:px-12", children: _jsxs("section", { className: "mx-auto max-w-3xl", children: [_jsxs("div", { className: "mb-12 flex items-center gap-3", children: [_jsx("div", { className: "grid h-11 w-11 place-items-center rounded-xl bg-accent font-black text-canvas", children: "T" }), _jsxs("div", { children: [_jsx("p", { className: "text-xs font-semibold uppercase tracking-[0.24em] text-accent", children: "Taller Pro" }), _jsx("p", { className: "text-sm text-muted", children: "Plataforma de gesti\u00F3n" })] })] }), _jsx("h1", { className: "max-w-2xl text-4xl font-semibold tracking-tight sm:text-5xl", children: "Fundaci\u00F3n del taller, con datos confiables." }), _jsx("p", { className: "mt-5 max-w-xl leading-7 text-muted", children: "La aplicaci\u00F3n est\u00E1 en construcci\u00F3n. Esta versi\u00F3n inicial prepara la base t\u00E9cnica; todav\u00EDa no presenta datos operativos ni m\u00F3dulos incompletos como si estuvieran disponibles." }), _jsxs("div", { className: "mt-10 rounded-card border border-line bg-panel p-5 shadow-panel", children: [_jsxs("div", { className: "flex items-center gap-3", children: [_jsx("span", { className: "h-2.5 w-2.5 rounded-full bg-warning" }), _jsx("h2", { className: "font-medium", children: "Fundaci\u00F3n en progreso" })] }), _jsx("p", { className: "mt-3 text-sm leading-6 text-muted", children: "Los flujos de autenticaci\u00F3n, dashboard y configuraci\u00F3n se habilitar\u00E1n cuando cuenten con persistencia y controles de acceso verificados." })] })] }) }));
}
createRoot(document.getElementById('root')).render(_jsx(React.StrictMode, { children: _jsx(App, {}) }));
if ('serviceWorker' in navigator && import.meta.env.PROD) {
    window.addEventListener('load', () => void navigator.serviceWorker.register('/service-worker.js'));
}
//# sourceMappingURL=main.js.map