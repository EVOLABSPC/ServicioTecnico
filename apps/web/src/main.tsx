import React, { useCallback, useEffect, useState } from 'react';
import { createRoot } from 'react-dom/client';
import './styles.css';

type AuthUser = { id: string; name: string; email: string; mustChangePassword: boolean };
type AuthState = { user: AuthUser; accessToken: string; permissions: string[] };
type Metric = { value: number | null; quality: 'REAL' | 'ESTIMATED' | 'INSUFFICIENT'; sampleSize: number; period: { from: string; to: string }; assumptions: string[]; source: string };
type Dashboard = { generatedAt: string; metrics: { openOrders: Metric; todayOrders: Metric; overdueOrders: Metric }; statusBreakdown: { code: string; name: string; count: number }[]; recentOrders: { id: string; code: string; status: string; customer: string; device: string; receivedAt: string }[] };
type Settings = { name: string; currency: string; timeZone: string; taxConfiguration: Record<string, unknown>; logoUrl: string | null };
type UserRow = { id: string; name: string; email: string; active: boolean; mustChangePassword: boolean; roles: { code: string; name: string }[] };
type Activity = { id: string; action: string; entity: string; entityId: string; actor: string; occurredAt: string };
type SearchResult = { type: string; id: string; title: string; detail: string; href: string };
type ApiError = Error & { code?: string };

let accessToken: string | null = null;
const readCookie = (name: string) => document.cookie.split('; ').find((part) => part.startsWith(`${name}=`))?.slice(name.length + 1) ?? '';
async function api<T>(path: string, init: RequestInit = {}, retry = true): Promise<T> {
  const headers = new Headers(init.headers);
  if (init.body && !headers.has('Content-Type')) headers.set('Content-Type', 'application/json');
  if (accessToken) headers.set('Authorization', `Bearer ${accessToken}`);
  if (['POST', 'PATCH', 'PUT', 'DELETE'].includes((init.method ?? 'GET').toUpperCase())) {
    const csrf = readCookie('csrfToken');
    if (csrf) headers.set('X-CSRF-Token', decodeURIComponent(csrf));
  }
  const response = await fetch(path, { ...init, headers, credentials: 'include' });
  if (response.status === 401 && retry && accessToken && path !== '/api/v1/auth/refresh') {
    const refreshed = await api<{ accessToken: string }>('/api/v1/auth/refresh', { method: 'POST' }, false).catch(() => null);
    if (refreshed) { accessToken = refreshed.accessToken; return api<T>(path, init, false); }
    accessToken = null;
  }
  if (response.status === 204) return undefined as T;
  const data = await response.json().catch(() => ({})) as T & { message?: string; code?: string };
  if (!response.ok) { const error = new Error(data.message ?? 'No se pudo completar la solicitud.') as ApiError; if (data.code) error.code = data.code; throw error; }
  return data;
}
const formatDate = (value: string) => new Intl.DateTimeFormat('es-AR', { dateStyle: 'medium', timeStyle: 'short' }).format(new Date(value));
const labels: Record<string, string> = { OWNER: 'Propietario', ADMIN: 'Administrador', TECHNICIAN: 'Técnico', RECEPTION: 'Recepción', VIEWER: 'Consulta' };

function App() {
  const [auth, setAuth] = useState<AuthState | null>(null);
  const [booting, setBooting] = useState(true);
  const [setupRequired, setSetupRequired] = useState(false);
  const [page, setPage] = useState<'dashboard' | 'users' | 'activity' | 'settings'>('dashboard');
  const [notice, setNotice] = useState('');
  const [fatal, setFatal] = useState('');
  const [search, setSearch] = useState('');
  const [searchResults, setSearchResults] = useState<SearchResult[]>([]);
  const [searchError, setSearchError] = useState('');
  const [dashboard, setDashboard] = useState<Dashboard | null>(null);
  const [users, setUsers] = useState<UserRow[]>([]);
  const [events, setEvents] = useState<Activity[]>([]);
  const [settings, setSettings] = useState<Settings | null>(null);
  const [busy, setBusy] = useState(false);

  const loadApp = useCallback(async (current: AuthState, currentPage = page) => {
    const tasks: Promise<void>[] = [];
    if (current.permissions.includes('dashboard:read')) tasks.push(api<Dashboard>('/api/v1/dashboard').then(setDashboard));
    if (currentPage === 'users' && current.permissions.includes('users:read')) tasks.push(api<{ users: UserRow[] }>('/api/v1/users').then((data) => setUsers(data.users)));
    if (currentPage === 'activity' && current.permissions.includes('audit:read')) tasks.push(api<{ events: Activity[] }>('/api/v1/activity').then((data) => setEvents(data.events)));
    if (currentPage === 'settings' && current.permissions.includes('settings:read')) tasks.push(api<{ settings: Settings }>('/api/v1/settings').then((data) => setSettings(data.settings)));
    try { await Promise.all(tasks); setFatal(''); }
    catch (error) { setFatal(error instanceof Error ? error.message : 'No se pudo cargar la información.'); }
  }, [page]);

  const refreshIdentity = useCallback(async () => {
    try {
      const refreshed = await api<{ user: AuthUser; accessToken: string }>('/api/v1/auth/refresh', { method: 'POST' }, false);
      accessToken = refreshed.accessToken;
      const identity = await api<{ user: AuthUser; permissions: string[] }>('/api/v1/auth/me');
      const state = { ...identity, accessToken: refreshed.accessToken };
      setAuth(state);
      setSetupRequired(false);
      await loadApp(state);
    } catch { accessToken = null; }
  }, [loadApp]);

  useEffect(() => {
    let active = true;
    void (async () => {
      try {
        const status = await api<{ setupRequired: boolean }>('/api/v1/auth/setup-status');
        if (!active) return;
        setSetupRequired(status.setupRequired);
        if (!status.setupRequired) await refreshIdentity();
      } catch (error) { if (active) setFatal(error instanceof Error ? error.message : 'No se pudo conectar con el servidor.'); }
      finally { if (active) setBooting(false); }
    })();
    return () => { active = false; };
  }, [refreshIdentity]);

  useEffect(() => {
    if (!auth || search.trim().length < 2) { setSearchResults([]); setSearchError(''); return; }
    const controller = new AbortController();
    const timer = window.setTimeout(() => {
      void api<{ results: SearchResult[] }>(`/api/v1/search?q=${encodeURIComponent(search.trim())}`, { signal: controller.signal })
        .then((data) => { setSearchResults(data.results); setSearchError(''); })
        .catch((error: unknown) => { if (!controller.signal.aborted) { setSearchResults([]); setSearchError(error instanceof Error ? error.message : 'No se pudo completar la búsqueda.'); } });
    }, 250);
    return () => { window.clearTimeout(timer); controller.abort(); };
  }, [auth, search]);

  const login = async (email: string, password: string, name?: string) => {
    setBusy(true); setNotice(''); setFatal('');
    try {
      const result = name
        ? await api<{ user: AuthUser; accessToken: string }>('/api/v1/auth/setup', { method: 'POST', body: JSON.stringify({ name, email, password }) })
        : await api<{ user: AuthUser; accessToken: string }>('/api/v1/auth/login', { method: 'POST', body: JSON.stringify({ email, password }) });
      accessToken = result.accessToken;
      const identity = await api<{ user: AuthUser; permissions: string[] }>('/api/v1/auth/me');
      const state = { ...identity, accessToken: result.accessToken };
      setAuth(state); setSetupRequired(false); setPage('dashboard');
      await loadApp(state, 'dashboard');
    } catch (error) { setFatal(error instanceof Error ? error.message : 'No se pudo iniciar sesión.'); }
    finally { setBusy(false); }
  };
  const logout = async () => {
    try { await api('/api/v1/auth/logout', { method: 'POST' }); } catch { /* cleanup local access token even if server is unreachable */ }
    accessToken = null; setAuth(null); setDashboard(null); setUsers([]); setEvents([]); setSettings(null); setPage('dashboard'); setNotice('Sesión cerrada.');
  };
  const navigate = (next: typeof page) => { setPage(next); setNotice(''); if (auth) void loadApp(auth, next); };
  const can = (permission: string) => Boolean(auth?.permissions.includes(permission));

  if (booting) return <main className="boot"><div className="brand-mark">T</div><p>Conectando con tu taller…</p></main>;
  if (!auth) return <AuthScreen setupRequired={setupRequired} fatal={fatal} notice={notice} busy={busy} onSubmit={login} />;
  if (auth.user.mustChangePassword) return <PasswordChangeScreen onComplete={() => { accessToken = null; setAuth(null); setNotice('Contraseña actualizada. Ingresá nuevamente con tu nueva contraseña.'); }} />;

  return <div className="app-shell">
    <aside className="sidebar">
      <a className="brand" href="#inicio" onClick={(event) => { event.preventDefault(); navigate('dashboard'); }}><span className="brand-mark">T</span><span><strong>Taller Pro</strong><small>Gestión del taller</small></span></a>
      <div className="nav-label">Espacio de trabajo</div>
      <nav aria-label="Navegación principal">
        {can('dashboard:read') && <NavButton active={page === 'dashboard'} onClick={() => navigate('dashboard')} icon="⌂">Resumen</NavButton>}
        {can('users:read') && <NavButton active={page === 'users'} onClick={() => navigate('users')} icon="♙">Usuarios</NavButton>}
        {can('audit:read') && <NavButton active={page === 'activity'} onClick={() => navigate('activity')} icon="◷">Actividad</NavButton>}
        {can('settings:read') && <NavButton active={page === 'settings'} onClick={() => navigate('settings')} icon="⚙">Configuración</NavButton>}
      </nav>
      <div className="sidebar-bottom"><div className="profile-chip"><span className="avatar">{auth.user.name.slice(0, 1).toLocaleUpperCase('es-AR')}</span><span className="profile-copy"><strong>{auth.user.name}</strong><small>{auth.user.email}</small></span></div><button className="logout-button" onClick={() => void logout()} aria-label="Cerrar sesión" title="Cerrar sesión"><span aria-hidden="true">↗</span><b>Cerrar sesión</b></button></div>
    </aside>
    <main className="main-content">
      <header className="topbar"><div className="mobile-brand"><span className="brand-mark">T</span><strong>Taller Pro</strong></div><div className="topbar-spacer"/><div className="search-wrap"><label className="sr-only" htmlFor="global-search">Buscar clientes, equipos u órdenes</label><span aria-hidden="true">⌕</span><input id="global-search" value={search} onChange={(event) => setSearch(event.target.value)} placeholder="Buscar clientes, equipos u órdenes…" autoComplete="off" />{search.length > 0 && <button className="clear-search" onClick={() => setSearch('')} aria-label="Limpiar búsqueda">×</button>}{search.trim().length >= 2 && <div className="search-results" role="status" aria-live="polite">{searchError ? <p className="search-empty" role="alert">{searchError}</p> : searchResults.length ? searchResults.map((result) => <div className="search-result" key={`${result.type}:${result.id}`}><span className="result-type">{result.type}</span><strong>{result.title}</strong><small>{result.detail}</small></div>) : <p className="search-empty">Sin coincidencias visibles para tu perfil.</p>}</div>}</div><span className="today-label">{new Intl.DateTimeFormat('es-AR', { weekday: 'short', day: 'numeric', month: 'short' }).format(new Date())}</span></header>
      <section className="page-content">
        {notice && <div className="notice" role="status">{notice}</div>}{fatal && <div className="alert error" role="alert">{fatal}</div>}
        {page === 'dashboard' && <DashboardPage dashboard={dashboard} onReload={() => void loadApp(auth, 'dashboard')} />}
        {page === 'users' && <UsersPage users={users} canManage={can('users:manage')} onCreate={async (input) => { await api('/api/v1/users', { method: 'POST', headers: { 'Idempotency-Key': crypto.randomUUID() }, body: JSON.stringify(input) }); setNotice('Usuario creado.'); await loadApp(auth, 'users'); }} onToggle={async (user) => { await api(`/api/v1/users/${user.id}`, { method: 'PATCH', body: JSON.stringify({ active: !user.active }) }); setNotice(user.active ? 'Usuario desactivado; sus sesiones fueron revocadas.' : 'Usuario activado.'); await loadApp(auth, 'users'); }} />}
        {page === 'activity' && <ActivityPage events={events} />}
        {page === 'settings' && <SettingsPage settings={settings} canEdit={can('settings:update')} onSave={async (value) => { await api('/api/v1/settings', { method: 'PATCH', body: JSON.stringify(value) }); setSettings(value); setNotice('Configuración guardada.'); }} />}
      </section>
    </main>
  </div>;
}

function NavButton({ active, onClick, icon, children }: { active: boolean; onClick: () => void; icon: string; children: React.ReactNode }) { return <button className={`nav-item${active ? ' active' : ''}`} onClick={onClick} aria-current={active ? 'page' : undefined}><span aria-hidden="true">{icon}</span>{children}</button>; }
function AuthScreen({ setupRequired, fatal, notice, busy, onSubmit }: { setupRequired: boolean; fatal: string; notice: string; busy: boolean; onSubmit: (email: string, password: string, name?: string) => Promise<void> }) {
  const [name, setName] = useState(''); const [email, setEmail] = useState(''); const [password, setPassword] = useState(''); const [show, setShow] = useState(false);
  return <main className="auth-layout"><div className="auth-intro"><a className="brand auth-brand" href="#"><span className="brand-mark">T</span><span><strong>Taller Pro</strong><small>Gestión del taller</small></span></a><div className="intro-copy"><span className="eyebrow">ORDEN PARA TU DÍA A DÍA</span><h1>Tu taller, con todo en su lugar.</h1><p>Una vista clara de la operación, las personas y la configuración de tu espacio de trabajo.</p><div className="intro-decoration"><span>01</span><i/><span>Atención con contexto</span></div></div><p className="auth-footer">Una herramienta para trabajar mejor, con datos reales.</p></div><div className="auth-panel"><div className="auth-form-wrap"><span className="eyebrow">{setupRequired ? 'CONFIGURACIÓN INICIAL' : 'BIENVENIDO/A'}</span><h2>{setupRequired ? 'Creá el acceso propietario' : 'Ingresá a tu taller'}</h2><p className="form-subtitle">{setupRequired ? 'Este paso crea el primer usuario con control total del espacio.' : 'Usá tus credenciales para continuar.'}</p>{notice && <div className="notice" role="status">{notice}</div>}{fatal && <div className="alert error" role="alert">{fatal}</div>}<form onSubmit={(event) => { event.preventDefault(); void onSubmit(email, password, setupRequired ? name : undefined); }}>
      {setupRequired && <label>Nombre y apellido<input required minLength={2} maxLength={120} autoComplete="name" value={name} onChange={(event) => setName(event.target.value)} placeholder="Ej. Martina López" /></label>}
      <label>Correo electrónico<input required type="email" autoComplete="email" value={email} onChange={(event) => setEmail(event.target.value)} placeholder="nombre@taller.com" /></label>
      <label>Contraseña<span className="password-field"><input required minLength={12} type={show ? 'text' : 'password'} autoComplete={setupRequired ? 'new-password' : 'current-password'} value={password} onChange={(event) => setPassword(event.target.value)} placeholder={setupRequired ? 'Al menos 12 caracteres' : 'Tu contraseña'} /><button type="button" onClick={() => setShow(!show)} aria-label={show ? 'Ocultar contraseña' : 'Mostrar contraseña'}>{show ? 'Ocultar' : 'Ver'}</button></span>{setupRequired && <small className="field-hint">Usá una contraseña larga y única.</small>}</label>
      <button className="primary-button full" type="submit" disabled={busy}>{busy ? 'Un momento…' : setupRequired ? 'Crear espacio y continuar' : 'Ingresar'}<span aria-hidden="true">→</span></button></form><p className="secure-note"><span aria-hidden="true">◈</span> Conexión protegida · Tus credenciales no se comparten</p></div></div></main>;
}
function PasswordChangeScreen({ onComplete }: { onComplete: () => void }) { const [current, setCurrent] = useState(''); const [next, setNext] = useState(''); const [confirm, setConfirm] = useState(''); const [error, setError] = useState(''); const [busy, setBusy] = useState(false); const submit = async (event: React.FormEvent) => { event.preventDefault(); setError(''); if (next !== confirm) { setError('Las contraseñas nuevas no coinciden.'); return; } setBusy(true); try { await api('/api/v1/auth/change-password', { method: 'POST', body: JSON.stringify({ currentPassword: current, newPassword: next }) }); onComplete(); } catch (caught) { setError(caught instanceof Error ? caught.message : 'No se pudo cambiar la contraseña.'); } finally { setBusy(false); } }; return <main className="auth-layout"><div className="auth-intro"><a className="brand auth-brand" href="#"><span className="brand-mark">T</span><span><strong>Taller Pro</strong><small>Gestión del taller</small></span></a><div className="intro-copy"><span className="eyebrow">SEGURIDAD DE CUENTA</span><h1>Un paso más para cuidar tu acceso.</h1><p>Antes de continuar, elegí una contraseña nueva y única para tu usuario.</p></div><p className="auth-footer">La seguridad de tu taller empieza por cada acceso.</p></div><div className="auth-panel"><div className="auth-form-wrap"><span className="eyebrow">CAMBIO REQUERIDO</span><h2>Actualizá tu contraseña</h2><p className="form-subtitle">El administrador configuró una contraseña temporal para esta cuenta.</p>{error && <div className="alert error" role="alert">{error}</div>}<form onSubmit={(event) => void submit(event)}><label>Contraseña actual<input required type="password" autoComplete="current-password" value={current} onChange={(event) => setCurrent(event.target.value)}/></label><label>Nueva contraseña<input required minLength={12} type="password" autoComplete="new-password" value={next} onChange={(event) => setNext(event.target.value)}/><small className="field-hint">Usá al menos 12 caracteres.</small></label><label>Repetí la nueva contraseña<input required minLength={12} type="password" autoComplete="new-password" value={confirm} onChange={(event) => setConfirm(event.target.value)}/></label><button className="primary-button full" disabled={busy}>{busy ? 'Actualizando…' : 'Guardar nueva contraseña'}<span aria-hidden="true">→</span></button></form></div></div></main>; }
function DashboardPage({ dashboard, onReload }: { dashboard: Dashboard | null; onReload: () => void }) {
  if (!dashboard) return <div className="loading-panel"><span className="spinner"/><p>Cargando resumen del taller…</p><button className="text-button" onClick={onReload}>Reintentar</button></div>;
  const cards = [{ key: 'openOrders', label: 'Órdenes abiertas', icon: '↗', caption: 'En curso actualmente' }, { key: 'todayOrders', label: 'Ingresos de hoy', icon: '＋', caption: 'Recibidas desde el inicio del día' }, { key: 'overdueOrders', label: 'Fuera de fecha estimada', icon: '◷', caption: 'Órdenes abiertas vencidas' }] as const;
  return <><PageHeading eyebrow="RESUMEN DEL TALLER" title="Buen día" subtitle="Un vistazo a lo que está pasando en tu taller." /><div className="metric-grid">{cards.map((card) => { const metric = dashboard.metrics[card.key]; return <article className="metric-card" key={card.key}><div className="metric-top"><span>{card.label}</span><span className="metric-icon" aria-hidden="true">{card.icon}</span></div><div className="metric-value">{metric.value === null ? '—' : new Intl.NumberFormat('es-AR').format(metric.value)}</div><p>{card.caption}</p><div className="metric-foot"><span className="quality-dot"/>Dato real · {metric.sampleSize} registros</div></article>; })}</div><div className="dashboard-grid"><section className="panel status-panel"><PanelHeading title="Órdenes por estado" subtitle="Órdenes abiertas agrupadas por estado" />{dashboard.statusBreakdown.length === 0 ? <EmptyState title="Sin estados configurados" text="Los estados aparecerán cuando el catálogo esté disponible."/> : <ul className="status-list">{dashboard.statusBreakdown.map((status) => <li key={status.code}><span className="status-indicator"/><span>{status.name}</span><strong>{new Intl.NumberFormat('es-AR').format(status.count)}</strong></li>)}</ul>}<p className="panel-note">Fuente: órdenes no eliminadas y aún abiertas.</p></section><section className="panel recent-panel"><PanelHeading title="Últimos ingresos" subtitle="Recepciones más recientes" />{dashboard.recentOrders.length === 0 ? <EmptyState title="Todavía no hay órdenes" text="Cuando registres una recepción, la vas a encontrar acá."/> : <div className="table-scroll"><table><thead><tr><th>Orden</th><th>Cliente / equipo</th><th>Estado</th><th>Ingreso</th></tr></thead><tbody>{dashboard.recentOrders.map((order) => <tr key={order.id}><td className="order-code">{order.code}</td><td><strong>{order.customer}</strong><small>{order.device}</small></td><td><span className="tag">{order.status}</span></td><td>{formatDate(order.receivedAt)}</td></tr>)}</tbody></table></div>}<p className="panel-note">Actualizado {formatDate(dashboard.generatedAt)}</p></section></div></>;
}
function UsersPage({ users, canManage, onCreate, onToggle }: { users: UserRow[]; canManage: boolean; onCreate: (input: { name: string; email: string; password: string; roleCodes: string[] }) => Promise<void>; onToggle: (user: UserRow) => Promise<void> }) {
  const [adding, setAdding] = useState(false); const [saving, setSaving] = useState(false); const [error, setError] = useState(''); const [name, setName] = useState(''); const [email, setEmail] = useState(''); const [password, setPassword] = useState(''); const [role, setRole] = useState('TECHNICIAN');
  const submit = async (event: React.FormEvent) => { event.preventDefault(); setSaving(true); setError(''); try { await onCreate({ name, email, password, roleCodes: [role] }); setAdding(false); setName(''); setEmail(''); setPassword(''); } catch (caught) { setError(caught instanceof Error ? caught.message : 'No se pudo crear el usuario.'); } finally { setSaving(false); } };
  return <><PageHeading eyebrow="EQUIPO" title="Usuarios" subtitle="Administrá los accesos y roles de tu taller." action={canManage ? <button className="primary-button" onClick={() => setAdding(!adding)}>{adding ? 'Cancelar' : '+ Agregar usuario'}</button> : undefined}/>{error && <div className="alert error" role="alert">{error}</div>}{adding && <form className="panel user-form" onSubmit={(event) => void submit(event)}><PanelHeading title="Nuevo usuario" subtitle="La contraseña inicial se entrega de forma segura a la persona."/><div className="form-grid"><label>Nombre<input required minLength={2} value={name} onChange={(event) => setName(event.target.value)}/></label><label>Correo<input required type="email" value={email} onChange={(event) => setEmail(event.target.value)}/></label><label>Contraseña inicial<input required minLength={12} type="password" value={password} onChange={(event) => setPassword(event.target.value)}/></label><label>Rol<select value={role} onChange={(event) => setRole(event.target.value)}><option value="TECHNICIAN">Técnico</option><option value="RECEPTION">Recepción</option><option value="VIEWER">Consulta</option><option value="ADMIN">Administrador</option></select></label></div><div className="form-actions"><button className="primary-button" disabled={saving}>{saving ? 'Guardando…' : 'Crear usuario'}</button></div></form>}<section className="panel users-panel"><PanelHeading title="Personas con acceso" subtitle={`${users.length} ${users.length === 1 ? 'usuario' : 'usuarios'} registrados`} />{users.length === 0 ? <EmptyState title="No hay usuarios para mostrar" text="El acceso propietario actual siempre queda protegido."/> : <div className="table-scroll"><table><thead><tr><th>Persona</th><th>Rol</th><th>Estado</th>{canManage && <th><span className="sr-only">Acción</span></th>}</tr></thead><tbody>{users.map((user) => <tr key={user.id}><td><div className="user-cell"><span className="avatar">{user.name.slice(0, 1).toLocaleUpperCase('es-AR')}</span><span><strong>{user.name}</strong><small>{user.email}</small></span></div></td><td>{user.roles.map((role) => labels[role.code] ?? role.name).join(', ')}</td><td><span className={`state-pill ${user.active ? 'state-active' : 'state-inactive'}`}>{user.active ? 'Activo' : 'Inactivo'}</span>{user.mustChangePassword && <small className="change-password-note"> · Debe cambiar contraseña</small>}</td>{canManage && <td className="action-cell"><button className="text-button" onClick={() => void onToggle(user).catch((caught: unknown) => setError(caught instanceof Error ? caught.message : 'No se pudo actualizar el usuario.'))} disabled={user.roles.some((role) => role.code === 'OWNER') && user.active}>{user.active ? 'Desactivar' : 'Activar'}</button></td>}</tr>)}</tbody></table></div>}</section><p className="subtle-note">Los permisos se verifican en el servidor. La desactivación revoca las sesiones activas.</p></>;
}
function ActivityPage({ events }: { events: Activity[] }) { return <><PageHeading eyebrow="TRAZABILIDAD" title="Actividad reciente" subtitle="Cambios registrados en este espacio de trabajo."/><section className="panel activity-panel"><PanelHeading title="Registro de auditoría" subtitle={`${events.length} eventos recientes`}/>{events.length === 0 ? <EmptyState title="Sin actividad registrada" text="Los cambios importantes van a aparecer acá."/> : <ol className="timeline">{events.map((event) => <li key={event.id}><span className="timeline-dot"/><div className="timeline-copy"><strong>{event.action.replaceAll('_', ' ').toLocaleLowerCase('es-AR')}</strong><span>{event.entity} · {event.actor}</span><small>{formatDate(event.occurredAt)}</small></div></li>)}</ol>}</section></>; }
function SettingsPage({ settings, canEdit, onSave }: { settings: Settings | null; canEdit: boolean; onSave: (settings: Settings) => Promise<void> }) { const [draft, setDraft] = useState<Settings | null>(settings); const [saving, setSaving] = useState(false); const [error, setError] = useState(''); useEffect(() => setDraft(settings), [settings]); if (!draft) return <div className="loading-panel"><span className="spinner"/><p>Cargando configuración…</p></div>; const update = <K extends keyof Settings>(key: K, value: Settings[K]) => setDraft((current) => current ? { ...current, [key]: value } : current); const submit = async (event: React.FormEvent) => { event.preventDefault(); setSaving(true); setError(''); try { await onSave(draft); } catch (caught) { setError(caught instanceof Error ? caught.message : 'No se pudo guardar la configuración.'); } finally { setSaving(false); } }; return <><PageHeading eyebrow="ESPACIO DE TRABAJO" title="Configuración" subtitle="Datos generales y preferencias del taller."/><form className="panel settings-form" onSubmit={(event) => void submit(event)}><PanelHeading title="Datos generales" subtitle="Usados para identificar tu espacio de trabajo."/>{error && <div className="alert error" role="alert">{error}</div>}<div className="settings-fields"><label>Nombre del taller<input required maxLength={160} disabled={!canEdit} value={draft.name} onChange={(event) => update('name', event.target.value)}/></label><label>Moneda<select disabled={!canEdit} value={draft.currency} onChange={(event) => update('currency', event.target.value)}><option value="ARS">ARS · Peso argentino</option><option value="USD">USD · Dólar estadounidense</option><option value="UYU">UYU · Peso uruguayo</option><option value="CLP">CLP · Peso chileno</option></select></label><label>Zona horaria<select disabled={!canEdit} value={draft.timeZone} onChange={(event) => update('timeZone', event.target.value)}><option value="America/Argentina/Buenos_Aires">Argentina · Buenos Aires</option><option value="America/Argentina/Cordoba">Argentina · Córdoba</option><option value="America/Argentina/Mendoza">Argentina · Mendoza</option><option value="America/Montevideo">Uruguay · Montevideo</option><option value="America/Santiago">Chile · Santiago</option><option value="UTC">UTC</option></select></label></div>{canEdit && <div className="form-actions"><button className="primary-button" disabled={saving}>{saving ? 'Guardando…' : 'Guardar cambios'}</button></div>}</form><div className="panel info-panel"><span className="info-symbol">i</span><div><strong>Configuración fiscal</strong><p>Los parámetros fiscales todavía no se pueden editar desde esta pantalla. No se modifica ningún valor por defecto.</p></div></div></>; }
function PageHeading({ eyebrow, title, subtitle, action }: { eyebrow: string; title: string; subtitle: string; action?: React.ReactNode }) { return <div className="page-heading"><div><span className="eyebrow">{eyebrow}</span><h1>{title}</h1><p>{subtitle}</p></div>{action}</div>; }
function PanelHeading({ title, subtitle }: { title: string; subtitle: string }) { return <div className="panel-heading"><div><h2>{title}</h2><p>{subtitle}</p></div></div>; }
function EmptyState({ title, text }: { title: string; text: string }) { return <div className="empty-state"><span className="empty-icon" aria-hidden="true">◌</span><strong>{title}</strong><p>{text}</p></div>; }

createRoot(document.getElementById('root')!).render(<React.StrictMode><App /></React.StrictMode>);
if ('serviceWorker' in navigator && import.meta.env.PROD) window.addEventListener('load', () => void navigator.serviceWorker.register('/service-worker.js'));
