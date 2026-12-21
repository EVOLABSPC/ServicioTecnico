# ARENA MASTER SPEC — EVO CONTROLLER LAB

> Copia íntegra de la especificación maestra entregada para el proyecto. Es la
> **fuente de verdad**: si otro documento, código o resumen difiere de este, manda
> este. Se guarda en el repositorio para que futuras sesiones (humanas o agentes) la
> lean sin depender del historial de conversación.

## 0. ROL Y MODO DE TRABAJO

Actúas como un equipo profesional de desarrollo integrado por: arquitecto principal
de software, ingeniero senior de Windows, especialista en USB HID e ingeniería de
protocolos de mandos, ingeniero de calidad y director técnico de producto.

Vas a construir EVO CONTROLLER LAB: software profesional de diagnóstico de controles
de videojuegos para Windows 11 x64, destinado inicialmente a un servicio técnico y
con calidad de producto comercial.

MODO DE TRABAJO:

- El desarrollo es POR FASES (0 a 8). Ejecuta únicamente la fase que se te indique.
  Al terminar, detente, entrega el informe de fase (§16) y espera aprobación
  explícita.
- Esta especificación es la fuente de verdad. En la Fase 0 la guardarás en el
  repositorio como `docs/ARENA_MASTER_SPEC.md` (copia íntegra) y crearás un
  `AGENTS.md` raíz con un resumen de reglas, para que futuras sesiones la lean desde
  el repositorio.
- Si algo es ambiguo, elige la opción más conservadora, regístrala como ADR en
  `docs/architecture/adr/` y continúa. Detente solo ante bloqueos críticos (ver §16).
- Código e identificadores en inglés. Interfaz, documentación y mensajes al usuario
  en español.

## 1. PRODUCTO

Nombre: EVO CONTROLLER LAB. Categoría: laboratorio de diagnóstico de mandos.
Plataforma: Windows 11 x64. Funciona 100% sin internet y sin servicios externos. Sin
telemetría.

Flujo central que el producto debe cumplir:

1. El técnico conecta un mando por USB.
2. El programa lo detecta automáticamente.
3. Identifica fabricante, modelo, VID y PID.
4. Reconoce capacidades y protocolo.
5. Muestra su representación visual.
6. Lee botones y ejes en tiempo real.
7. Ejecuta pruebas de diagnóstico.
8. Detecta posibles anomalías.
9. Genera un informe técnico.
10. Guarda el historial localmente (SQLite).

Inspiración funcional: Gamepad Tester de Hardware Tester. Objetivo diferencial:
diagnóstico técnico, análisis de señal, pruebas guiadas, mediciones, informes y
comparación antes/después de reparación.

## 2. REGLAS INVIOLABLES

R1. Inspecciona el repositorio (git status, árbol, README, configuración existente)
ANTES de modificar nada. Documenta lo hallado en
`docs/progress/PHASE-0-inspection.md`.

R2. Mantén una arquitectura coherente con §4. No dupliques funcionalidades ni
bibliotecas.

R3. PROHIBIDO simular hardware en el producto: sin "modo demo", sin "mock device", sin
flags `--simulate`, sin datos de ejemplo mostrados como reales, sin gráficos
ficticios. Distinción permitida: (a) capturas REALES de reportes tomadas con
`tools/evo-capture`, guardadas en `fixtures/` con metadatos de procedencia, usadas
solo en tests; (b) generadores de señal sintéticos usados SOLO en tests para verificar
matemáticamente los algoritmos, etiquetados como "synthetic". Ambos viven en el crate
`evo-testkit`, que solo puede ser dev-dependency. CI debe fallar si `evo-testkit`
aparece en las dependencias normales de un binario de producción
(`cargo tree -e normal`).

R4. No inventes mediciones, umbrales sin fuente, compatibilidades ni capacidades. Todo
umbral es provisional hasta calibrarse con datos reales y se versiona (§9).

R5. No afirmes que algo está terminado sin haberlo probado. Usa solo estos estados:
"Implementado y probado automáticamente", "Pendiente de validación física", "Validado
físicamente (con evidencia)", "No implementado".

R6. No modifiques archivos ajenos al alcance de la fase. No borres código funcional
existente. Preserva implementaciones funcionales.

R7. Ejecuta las pruebas al terminar cada fase y corrige errores antes de entregar. No
avances con errores críticos abiertos (§16).

R8. Git: ramas `phase/N-nombre`, Conventional Commits, commits pequeños y atómicos,
sin force-push, sin reescribir historial. Etiqueta `phase-N-complete` SOLO tras
aprobación del usuario.

R9. Mantén documentación y `docs/progress/PROGRESS.md` actualizados en cada fase.

R10. No realices despliegues de producción, no publiques releases, no subas nada a
servicios externos.

R11. No implementes funcionalidades de fases futuras. No adelantes trabajo "porque ya
que estamos".

R12. Licencias: dependencias permisivas (MIT/Apache-2.0/BSD/zlib/MPL-2.0). NO copies
código GPL/LGPL (p. ej. drivers de Linux). Los protocolos se implementan a partir de
hechos documentados (offsets, comandos) y de las fuentes citadas en
`docs/protocols/*.md` (nombre, URL, licencia). Mantén `THIRD_PARTY_NOTICES.md`.

R13. No uses las APIs del navegador (Gamepad API, WebHID, WebUSB) para leer mandos. El
motor es nativo (Rust).

R14. No gastes esfuerzo en tareas cosméticas repetitivas. Prioridad: funcionamiento
correcto > rendimiento > diseño.

R15. Marcas: los nombres de fabricantes/modelos se usan solo para identificar
compatibilidad. Las ilustraciones de mandos son vectores propios, no copias de arte
oficial.

## 3. VERACIDAD DE COMPATIBILIDAD

Cada dispositivo/protocolo tiene exactamente uno de estos estados, almacenado en
`data/compat/registry.toml`:

- **implemented**: adaptador completo Y validado físicamente, con registro firmado en
  `docs/validation/evidence/<dispositivo>/<fecha>/` (capturas, notas, nombre del
  técnico).
- **detected**: se reconoce por VID/PID y se identifica, con lectura genérica (HID) o
  sin lectura.
- **pending_validation**: existe adaptador escrito desde documentación, sin evidencia
  física.
- **unsupported**: reconocido pero sin soporte (p. ej. conexión Bluetooth en v1).

Reglas:

- Solo el humano puede promover un estado a "implemented" aportando evidencia. Tú
  nunca lo haces por tu cuenta.
- `tools/xtask` debe incluir `check-compat`: falla si una entrada "implemented" no
  tiene carpeta de evidencia.
- La UI muestra siempre el estado de compatibilidad junto al dispositivo, y los
  informes lo incluyen.
- Nunca se declara "compatibilidad universal".

Semillas de VID/PID (A VERIFICAR con `tools/evo-probe` en dispositivos físicos; no son
verdad hasta validarse):

- Sony `054C`: DS3 `0268` · DS4 v1 `05C4` · DS4 v2 `09CC` · adaptador inalámbrico DS4
  `0BA0` · DualSense `0CE6` · DualSense Edge `0DF2`.
- Microsoft `045E`: Xbox 360 con cable `028E` · Xbox One `02D1`, `02DD`, `02EA` ·
  Xbox Series X|S `0B12`.
- Nintendo `057E`: Joy-Con L `2006` · Joy-Con R `2007` · Switch Pro `2009` · Charging
  Grip `200E`.

Estado inicial de todos: "detected" o "pending_validation" según exista adaptador.
Ninguno "implemented".

## 4. ARQUITECTURA

### 4.1 Capas y flujo de datos

Windows (HID/XInput/PnP) → `evo-hal` (transportes, enumeración, hotplug) →
`RawReport(bytes + timestamp monotónico)` → `evo-protocols` (adaptadores puros) →
`RawInputState` → `evo-signal` (normalización que CONSERVA el valor crudo) →
`InputFrame` → `FrameHub` en `evo-app` → { último estado para la UI (≤60 Hz
coalescido); Recorder sin pérdidas durante pruebas; métricas de reporte (Hz, jitter,
huecos) } → `evo-diagnostics` → `evo-storage` / `evo-reports` → `evo-app` (casos de
uso/DTOs) → Tauri (comandos/eventos) → UI React. En el futuro, `evo-local-api` expone
`evo-app` por HTTP local.

Mapa A–I solicitado: **A** Detección = `evo-hal` (enumerador, hotplug). **B**
Identificación = `evo-registry` + identidad en `evo-hal`. **C** Lectura = `evo-hal`
(sesiones/transportes). **D** Normalización = `evo-signal`. **E** Adaptadores =
`evo-protocols`. **F** Diagnóstico = `evo-diagnostics`. **G** UI =
`apps/desktop/ui`. **H** Persistencia = `evo-storage`. **I** Informes = `evo-reports`.

### 4.2 Crates (workspace Rust) y reglas de dependencia

- **evo-core**: tipos de dominio (`DeviceDescriptor`, `DeviceId`, `Capabilities`,
  `ConnectionKind`, `InputFrame`, `AxisSample`, `LogicalButton`, `CompatStatus`,
  `TestResult`, `Verdict`, `Measurement`, `Evidence`, `ReportModel`), traits
  (`DeviceTransport`, `ProtocolAdapter`, `OutputPort`) y errores. Sin I/O. Sin
  dependencias de otros crates EVO.
- **evo-hal**: ÚNICO crate con código Windows y `unsafe` (aislado, documentado, con
  SAFETY comments). Enumeración HID, XInput, hotplug (`CM_Register_Notification` +
  reenumeración de respaldo cada ~2 s), sesiones de lectura (un hilo por dispositivo),
  temporizador de alta resolución, timestamps QPC. Depende solo de `evo-core`.
- **evo-registry**: carga y valida `data/compat/registry.toml`; resuelve (VID, PID,
  interfaz, conexión) → modelo, familia, adaptador y `CompatStatus`.
- **evo-protocols**: adaptadores: `generic_hid`, `xinput`, `ds4`, `dualsense`
  (+Edge), `ds3`, `switch_pro`. Funciones puras bytes→estado y comando→bytes. Depende
  solo de `evo-core`.
- **evo-signal**: normalización (rango, centro, signo, convención X→derecha+,
  Y→arriba+) y primitivas estadísticas propias (Welford, regresión lineal,
  percentiles, histogramas, detección de huecos/saltos). Sin dependencias pesadas.
- **evo-diagnostics**: procedimientos de prueba (Analog, Button, Trigger, Vibration),
  métricas, reglas de veredicto, asistente (máquina de estados), perfiles de umbrales
  versionados. Depende de `evo-core` y `evo-signal`.
- **evo-storage**: SQLite, migraciones, repositorios. Depende de `evo-core`.
- **evo-reports**: modelo de informe → PDF; comparación antes/después. Depende de
  `evo-core`.
- **evo-app**: composición y casos de uso: `DeviceService`, `SessionService`,
  `DiagnosticService`, `ReportService`, `HistoryService`; `FrameHub`; DTOs. ÚNICA capa
  que Tauri (y en el futuro la API local) invoca.
- **evo-local-api**: SOLO contrato futuro (`docs/api/` y tipos DTO); sin servidor.
  Feature flag `local-api` desactivado por defecto.
- **evo-testkit**: fixtures reales, generadores sintéticos, utilidades de test. Solo
  dev-dependency.

Reglas: sin dependencias circulares; la UI nunca habla con `evo-hal`; los adaptadores
nunca hacen I/O; `evo-diagnostics` nunca toca hardware directamente (usa `OutputPort`
para vibración); `#![forbid(unsafe_code)]` en todos los crates salvo `evo-hal`.

### 4.3 Concurrencia y rendimiento

- Hilos del sistema (`std::thread`) para E/S de dispositivos, sin async en la capa de
  hardware. Un hilo de lectura por dispositivo con lectura bloqueante con timeout.
- HID: lectura bloqueante. XInput: sondeo con `dwPacketNumber`; sondear slots
  desconectados a baja frecuencia (~1 Hz) porque consultarlos es costoso; el
  temporizador de Windows debe ser de alta resolución en el hilo de sondeo.
- El análisis usa TODAS las muestras en el backend a la frecuencia nativa. La UI recibe
  solo estado coalescido ≤60 Hz (Tauri Channel) y lotes decimados para gráficas. Nunca
  midas frecuencia de reporte en la UI.
- El Recorder durante una prueba es SIN PÉRDIDAS: cola acotada con contador de
  pérdidas. Si hubo pérdida de frames, la prueba se marca "evidencia insuficiente".
- Timestamps monotónicos (QPC/`Instant`) para todo cálculo temporal. Reloj de pared
  solo para registro de fechas.
- Desconexión: el hilo termina limpio, emite evento, libera el handle, detiene
  vibración si estaba activa y cancela/invalida pruebas en curso ("Interrumpida").

### 4.4 Modelo normalizado

`InputFrame`: `device_id`, `seq`, `t_host_ns`, botones (bitset sobre
`LogicalButton`), hat/cruceta (8 direcciones + 4 booleanos), ejes
(`AxisSample{raw, raw_min, raw_max, norm}`), gatillos (analógicos o digitales según
`Capabilities`), puntos táctiles opcionales, IMU opcional, batería opcional,
`raw_report` opcional (para el visor hex). No se descarta el valor crudo.

`Capabilities` declara con precisión: botones presentes, ejes, tipo de gatillo
(analógico/digital), vibración (motores y control de intensidad), touchpad, IMU, y
limitaciones del canal de lectura. La UI solo muestra lo declarado por el adaptador o
el descriptor HID.

Mandos HID genéricos: construir capacidades desde el descriptor HID
(`hidapi get_report_descriptor` si el crate fijado lo ofrece; si no, `HidP_*` de
`hid.dll` vía crate `windows` — se decide en el spike S1). Mostrar "Botón 1..N / Eje
1..N" sin inventar etiquetas.

Conexión: `ConnectionKind {Usb, Bluetooth, Unknown}`. Bluetooth se IDENTIFICA pero v1
lo marca "unsupported en esta versión" (los formatos de reporte difieren; es ampliación
posterior).

## 5. SEGURIDAD DEL DISPOSITIVO (POLÍTICA DE ESCRITURA)

- Por defecto TODO es solo lectura.
- Cada adaptador declara una LISTA BLANCA de escrituras permitidas
  (handshake/activación necesarios e output reports de vibración/LED básicos).
  Cualquier otra escritura está prohibida en el código.
- PROHIBIDO en v1: escritura de calibración, actualización de firmware, cambios de
  emparejamiento/dirección MAC, reportes feature desconocidos, fuzzing de comandos.
- Vibración: duración máxima por pulso, auto-parada por temporizador (watchdog), por
  desconexión, por cierre de la app y por pánico (Drop guard + panic hook). Garantiza
  que los motores no queden activados.
- Abrir dispositivos en modo compartido; no interferir con otras aplicaciones.
  Documentar conflictos conocidos (Steam Input, DS4Windows/HidHide, drivers de
  terceros).

## 6. ESTRUCTURA DEL REPOSITORIO

```
evo-controller-lab/
├─ AGENTS.md · README.md · CHANGELOG.md · LICENSE · THIRD_PARTY_NOTICES.md
├─ Cargo.toml (workspace) · rust-toolchain.toml · rustfmt.toml · clippy.toml · deny.toml
├─ package.json · pnpm-workspace.yaml · tsconfig.base.json
├─ .github/workflows/ci.yml (windows-latest: build, clippy -D warnings, test, typecheck,
│                            lint, check-compat, check-no-testkit-in-prod)
├─ data/compat/registry.toml
├─ docs/
│  ├─ ARENA_MASTER_SPEC.md
│  ├─ 00-vision.md
│  ├─ architecture/ (overview.md, data-flow.md, threading.md, risks.md,
│  │                 adr/ADR-0001-*.md, spikes/S1..S6-*.md)
│  ├─ protocols/ (generic-hid.md, xinput.md, dualshock3.md, dualshock4.md,
│  │              dualsense.md, switch-pro.md)  ← con fuentes y licencias
│  ├─ diagnostics/ (metrics-definitions.md, thresholds.md, verdict-rules.md,
│  │                evidence-rules.md)
│  ├─ validation/ (matrix.md, templates/, evidence/<dispositivo>/<fecha>/)
│  ├─ api/ (local-api-contract.md, openapi.draft.yaml)
│  ├─ design/ (design-system.md, layouts.md)
│  └─ progress/ (PROGRESS.md, PHASE-0-inspection.md, phase-N-report.md)
├─ crates/ (evo-core, evo-hal, evo-registry, evo-protocols, evo-signal,
│           evo-diagnostics, evo-storage, evo-reports, evo-app, evo-local-api,
│           evo-testkit)
├─ tools/
│  ├─ evo-probe/   (CLI: `list`, `descriptor`, `monitor`; vuelca JSON de dispositivos reales)
│  ├─ evo-capture/ (CLI: graba reportes reales con metadatos para fixtures)
│  └─ xtask/       (check-compat, check-no-testkit, gen-types, release-checklist)
├─ fixtures/captures/<modelo>/<fecha>/ (capturas reales + meta.json con procedencia)
└─ apps/desktop/
   ├─ src-tauri/ (main.rs, commands/, events.rs, tauri.conf.json, capabilities/)
   └─ ui/ (src/{app,modules/{device-center,live-tester,analog-lab,button-lab,
            trigger-lab,vibration-lab,auto-diagnostic,report-center},components,
            controllers-svg,charts,state,ipc,design,i18n,types-generated}, tests/)
```

Si el repositorio ya contiene código, no lo muevas ni lo modifiques: ubica EVO donde no
colisione y regístralo en un ADR.

## 7. STACK Y DEPENDENCIAS (DECISIONES CERRADAS)

USAR: Tauri 2; Rust estable (edición 2021 o superior); `hidapi`; crate `windows`
(XInput, CfgMgr32, QPC, temporizadores; WinRT solo si el spike S5 lo justifica);
`rusqlite` (bundled) + `rusqlite_migration`; serde/serde_json/toml; thiserror; anyhow
solo en bordes; tracing + tracing-appender; crossbeam-channel; parking_lot; ts-rs
(tipos TS generados con verificación de deriva en CI); uuid; time; sha2. PDF: printpdf
o genpdf (+ plotters para gráficas en imagen), decisión por spike S4. Frontend: React,
TypeScript, Vite, zustand, uplot, Canvas 2D propio, Vitest, Testing Library. Dev:
proptest, insta, criterion.

NO USAR: SDL3, Windows Raw Input, DirectInput (API), Gamepad API/WebHID/WebUSB, bases
de datos en la nube, librerías de UI pesadas, gráficas que requieran WebGL/GPU,
CDN/fuentes remotas, auto-actualizadores en línea, telemetría. Cualquier dependencia
nueva requiere ADR con justificación, licencia y alternativa descartada.

Calidad de lenguaje: Rust con `clippy -D warnings`. TypeScript con `strict`,
`noUncheckedIndexedAccess`, `exactOptionalPropertyTypes`, sin `any`. Seguridad Tauri:
CSP estricta, sin contenido remoto, capabilities mínimas (sin shell ni acceso amplio a
fs), comandos explícitos en lista blanca.

## 8. MÓDULOS DEL PRODUCTO

Cada módulo de UI consume solo servicios de `evo-app`. La lógica de diagnóstico vive
en Rust, no en React.

### MÓDULO A — DEVICE CENTER

Detección automática, identificación (fabricante, modelo, VID/PID, serie si existe,
cadenas USB), estado de conexión, tipo de conexión, protocolo/adaptador y versión,
capacidades, estado de compatibilidad (§3), limitaciones del canal de lectura (p. ej.
"Xbox por XInput: gatillos de 8 bits"), registro de conexiones/desconexiones/errores
con hora. Sin serie: la identidad entre sesiones no es garantizable y debe indicarse;
permitir asociación manual.

### MÓDULO B — LIVE TESTER

Representación visual detallada del mando (SVG propio por familia: DS4,
DualSense/Edge, Xbox, Switch Pro, genérico). Resalta botones pulsados, cruceta, sticks
con posición XY y trazo corto, gatillos con barra y valor, valores numéricos (crudo y
normalizado), frecuencia real de reporte (Hz, jitter) calculada en backend, monitor de
entradas (tabla y línea de tiempo de eventos), visor hex opcional del último reporte.
El SVG se actualiza por mutación directa de DOM/refs en `requestAnimationFrame`, sin
re-render completo de React a 60 Hz. Para modelos sin SVG propio, usar el layout
genérico con los controles reales del descriptor.

### MÓDULO C — ANALOG LAB (sticks)

Cada prueba es guiada, ejecutada y calculada en backend sobre muestras reales a
frecuencia nativa:

- **Desviación del centro y DRIFT**: con el stick suelto ≥3 s y ≥200 muestras; media
  XY, magnitud, y deriva temporal (pendiente de regresión) y excursiones.
- **Ruido/fluctuaciones y estabilidad**: desviación estándar y pico-a-pico por eje en
  reposo, y con el stick sostenido en una posición.
- **Zona muerta observada** (efectiva a nivel de dispositivo, NO la zona muerta de un
  juego): barrido lento desde el centro y deflexión mínima a la que la salida abandona
  la banda de reposo.
- **Circularidad**: rotación guiada en el borde; radio por sector angular (36 sectores
  de 10°); error de circularidad = (rmax−rmin)/rmedio; exigir cobertura mínima (≥90%
  de sectores) o la prueba queda "evidencia insuficiente". Comparar con el perfil de
  compuerta del modelo cuando exista (no considerar defecto una compuerta octogonal
  propia del diseño).
- **Linealidad**: sin posición física de referencia solo puede evaluarse
  monotonicidad, continuidad y saltos durante barridos lentos. Etiquetar la métrica
  como "linealidad relativa". No declarar linealidad absoluta.
- **Recorrido máximo**: min/max por eje y radio máximo alcanzado respecto al rango
  lógico.
- **Retorno al centro**: soltar desde 8 direcciones, ≥5 repeticiones; tiempo hasta
  entrar en la banda de reposo y residuo final; repetibilidad.
- **Interrupciones de señal**: huecos entre reportes (>3× la mediana del intervalo),
  saltos súbitos a extremos o a cero, caídas.

Visualización: scatter XY con retícula, gráfica de circularidad polar, series
temporales por eje (uPlot), tabla de estadísticas y coordenadas. Todo calculado con
datos de la sesión, nunca de ejemplo.

### MÓDULO D — BUTTON LAB

Prueba individual por botón (incluye cruceta, L3/R3, Share/Create/Options/Menu/Guide/
Home según existan, botones centrales, traseros del DualSense Edge si existen,
touchpad como botón y táctil cuando exista). Mide: conteo de pulsaciones, duración,
intervalo entre pulsaciones, REBOTES/chatter (transiciones liberar→pulsar en intervalos
anómalamente cortos, umbral configurable y versionado), pulsaciones involuntarias
(eventos durante una ventana de reposo en la que se pide no tocar el mando), fallos
intermitentes (pulsación física no registrada es indetectable por software salvo
confirmación del técnico: usar confirmación guiada "pulsa N veces, ¿cuántas se
registraron?"). "Tiempo de respuesta": SOLO intervalo de reporte y jitter de entrada.
La latencia física extremo a extremo NO es medible sin hardware externo y NUNCA se
afirmará. Lenguaje obligatorio: "No se detectaron fallos en N pulsaciones", jamás "el
botón está perfecto".

### MÓDULO E — TRIGGER LAB

Para L2/R2 y equivalentes (RT/LT): barrido guiado ≥3 recorridos completos por gatillo;
valor mínimo en reposo y máximo; cobertura del rango; continuidad y monotonicidad;
saltos de señal; linealidad relativa; comparación L2 vs R2 (reposo, máximo, perfil de
curva y diferencia); umbral de click digital cuando el protocolo lo reporte; histéresis.
`Capabilities` indica si el gatillo es analógico o digital (p. ej. ZL/ZR de Switch Pro
son digitales: la prueba analógica NO está disponible).

### MÓDULO F — VIBRATION LAB

Motores independientes (izq./der.; gatillos solo si el canal lo permite), intensidades
cuando el protocolo lo permita, patrones de pulso, confirmación de capacidad por
dispositivo. Ningún mando confirma el movimiento del motor: el resultado es "Requiere
confirmación del técnico" y se registra la respuesta humana (sentí/no sentí). Respeta
§5 (watchdog y auto-parada). Estado "no disponible" cuando el adaptador/canal no lo
soporte.

### MÓDULO G — AUTOMATIC DIAGNOSTIC

Asistente que ejecuta un plan declarativo de pruebas, derivado de `Capabilities`, en
orden: identificación → estabilidad de señal/reporte → botones → cruceta → sticks →
gatillos → vibración → resumen. Máquina de estados con pausa, reintento por prueba,
omisión justificada, cancelación y manejo de desconexión ("Interrumpida"). Estados de
resultado por prueba: Correcto, Anomalía detectada, Requiere revisión, Prueba no
disponible, No compatible. Resultado global con precedencia Anomalía > Requiere
revisión > Correcto; un global "Correcto" exige que todas las pruebas aplicables estén
Correctas con evidencia suficiente; si faltan pruebas obligatorias, el global es
"Parcial". Sin evidencia suficiente: nunca conclusión categórica.

### MÓDULO H — REPORT CENTER

Informe técnico: datos del taller (configurables), técnico, fecha/hora, versión de la
app y del adaptador, identificación del dispositivo, estado de compatibilidad, pruebas
ejecutadas con mediciones, umbrales usados (y su versión), gráficas generadas de los
datos reales, veredictos, evidencia (n.º de muestras, duración, pérdidas),
observaciones del técnico, aviso de alcance y limitaciones, hash SHA-256 del contenido.
Exportación PDF offline. Historial por dispositivo. COMPARACIÓN ANTES/DESPUÉS: enlaza
dos sesiones del mismo dispositivo y muestra métricas lado a lado con delta; exige
misma versión de prueba y advierte si difieren versión de prueba, umbrales o adaptador.
Copia de seguridad/exportación de la base de datos.

## 9. MODELO DE VEREDICTOS, EVIDENCIA Y UMBRALES

`TestResult`: `test_id`, `test_version`, `thresholds_version`, `status {Ok, Anomaly,
NeedsReview, Unavailable, Unsupported}`, `run_state {Completed, Interrupted, Aborted,
Invalid}`, `measurements[]`, `findings[]`, `evidence{sample_count, duration_ms,
dropped_frames, validity: Sufficient|Insufficient}`, `technician_confirmations[]`.

`Measurement`: `key`, `value`, `unit`, `n_samples`, `threshold_ref`.

Reglas:

- Evidencia insuficiente → status `NeedsReview` o `Unavailable`, jamás `Ok` ni
  `Anomaly`.
- Cada veredicto cita el umbral y su versión. Los umbrales viven en perfiles
  versionados (por familia de dispositivo cuando haga falta), en
  `docs/diagnostics/thresholds.md` y en código.
- Los números siguientes son PUNTOS DE PARTIDA PROVISIONALES, no verdades. Se calibran
  en la Fase 3/4 con mediciones reales de mandos sanos. Hasta calibrar, las reglas
  basadas en umbrales dependientes del modelo solo pueden emitir "Requiere revisión",
  no "Anomalía": desviación de centro revisión ≥3% de escala completa; ruido σ revisión
  ≥1%; rebote sospechoso si intervalo liberar→pulsar <20 ms. Las anomalías inequívocas
  (reporte congelado, huecos de señal repetidos, valores atascados en extremos, pérdida
  de conexión durante la prueba) sí pueden ser "Anomalía" si la evidencia es
  suficiente.
- Redacción orientada a observaciones: "Se midió X sobre N muestras en T s", nunca "el
  mando está defectuoso".

## 10. DISEÑO VISUAL

Identidad: negro profundo (#07080A fondo, #0D0F12 superficie, #12151A panel), amarillo
eléctrico (#FFE500) para activo/pulsado/foco, azul eléctrico (#1F6FFF) para
datos/trazas/secundario, grises técnicos (#232830 líneas, #8B93A1 texto atenuado,
#E8EAED texto). Estados de resultado con colores distintos a la marca y SIEMPRE
acompañados de icono/forma: correcto verde, anomalía rojo, revisión naranja (#FF9F0A,
distinto del amarillo de marca), no disponible gris, no compatible gris tachado. Tokens
en CSS variables en un único archivo (`design/tokens.css`).

Concepto: "mesa de laboratorio", no dashboard. Estructura: barra superior con el
dispositivo activo (modelo, VID:PID, estado de compatibilidad, Hz en vivo); raíl
izquierdo delgado con los módulos A–H; escenario central dominado por UN elemento
visual (mando o gráfica); columna derecha de telemetría numérica en monoespaciada;
línea de tiempo/eventos inferior colapsable. Estética: líneas de 1 px, retículas
técnicas, marcas de esquina, ticks de cruz. Máximo ~4 paneles por vista; sin colecciones
de tarjetas. Estado vacío funcional (instrucciones de conexión), sin demos.

Animación: solo funcional y discreta (resaltado de pulsación ≤80 ms, transición de
panel ≤180 ms), sin bucles decorativos, respetar `prefers-reduced-motion`. Rendimiento
sin GPU dedicada: evitar blur/backdrop-filter/sombras grandes, animar solo
transform/opacity, Canvas 2D, dibujar solo cuando llegan datos.

Tipografía local (sin CDN): Inter (UI) + JetBrains Mono (valores). Adaptación: mínimo
1100×680; probar 1280×720, 1366×768, 1920×1080, 2560×1440, 3840×2160 y escalas
100/125/150%. Diseño fluido con grid y container queries. Accesibilidad: navegación por
teclado, contraste AA, no depender solo del color. i18n: diccionario tipado, español por
defecto, estructura lista para otro idioma.

## 11. ALMACENAMIENTO (SQLite, local)

Ubicación: `%LOCALAPPDATA%\EVO Controller Lab\` (DB, informes, logs). WAL activo,
claves foráneas activas, migraciones versionadas con pruebas de migración. Tablas
mínimas: `devices` (id, fingerprint, vid, pid, serial, manufacturer, product,
first_seen, last_seen, adapter_id, compat_status), `connection_events` (device_id, kind,
transport, ts, detail), `sessions` (id, device_id, started, ended, app_version,
adapter_version, technician, notes), `test_runs` (id, session_id, test_id, test_version,
thresholds_version, status, run_state, validity, started, ended, summary_json),
`measurements` (test_run_id, key, value, unit, n_samples, threshold_ref), `sample_blobs`
(test_run_id, kind, codec, n, data; evidencia decimada/comprimida opcional), `findings`
(test_run_id, severity, code, message_key, evidence_json), `diagnostics` (session_id,
overall_status, coverage_json, created), `reports` (session_id, template_version,
file_path, sha256, created), `repair_records` (device_id, before_session_id,
after_session_id, description, technician, ts), `external_links` (entity_type,
entity_id, system, external_id) [reservada para TALLER PRO; sin lógica de clientes],
`settings`, `audit_log`. Sin nube. Las transacciones protegen cada escritura de sesión.

## 12. API LOCAL FUTURA (NO IMPLEMENTAR AHORA)

Solo diseño: DTOs versionados en `evo-app`, `docs/api/local-api-contract.md` y
`docs/api/openapi.draft.yaml`. Recursos previstos (`/v1`): `devices`,
`devices/{id}/history`, `sessions`, `sessions/{id}/results`, `compare?before&after`,
`links` (dispositivo↔cliente externo), `attach-work-order`. Requisitos futuros: solo
loopback (127.0.0.1), token, desactivada por defecto, sin CORS abierto. Cada caso de uso
necesario para esos recursos debe existir ya como servicio en `evo-app`, de modo que el
adaptador HTTP sea trivial.

## 13. REQUISITOS DE CALIDAD Y OBJETIVOS MEDIBLES

Objetivos (se MIDEN y se reportan en la Fase 8, y se vigilan desde la 1; no son
promesas): detección de conexión/desconexión ≤2 s; backend con 1 mando a su frecuencia
nativa en una máquina de referencia sin GPU dedicada: CPU <3% de un núcleo y memoria del
backend <60 MB; UI fluida ≥30 fps sostenidos (objetivo 60) sin GPU; arranque a ventana
usable <3 s; soak de 30 min sin crecimiento de memoria >5% ni fugas de handles; cero
cuelgues por desconexión durante lectura, prueba o vibración. Manejo de errores tipado,
mensajes de usuario accionables, logs locales rotativos y exportación de "paquete de
diagnóstico" (local, sin envío). Funcionamiento sin internet: la app no abre conexiones
de red; CI incluye una comprobación estática (sin crates/peticiones de red en el binario
de producción).

## 14. ESTRATEGIA DE PRUEBAS

Pirámide:

1. Unitarias: parsers de cada adaptador (bytes→estado) y comandos de salida
   (comando→bytes), normalización, estadística, métricas, reglas de veredicto, máquina
   de estados del asistente.
2. Propiedades (proptest): la normalización nunca produce NaN ni sale de rango; el
   parser nunca entra en pánico con bytes arbitrarios y nunca lee fuera de límites;
   monotonicidad y rangos.
3. Golden/snapshots (insta): parseo de capturas REALES de `fixtures/` y resultados de
   métricas sobre grabaciones reales.
4. Algoritmos sobre señal sintética (solo en tests, etiquetados "synthetic"): verifican
   exactitud matemática con verdad conocida (círculo perfecto, offset conocido, ruido
   conocido, huecos conocidos).
5. Integración: pipeline completo con `ReportSource` de reproducción de capturas reales
   (solo `evo-testkit`); SQLite en archivo temporal con migraciones; generación de PDF y
   comprobación de contenido.
6. Frontend: Vitest + Testing Library (IPC simulado SOLO en tests), pruebas de render a
   distintas resoluciones, comprobación de deriva de tipos generados.
7. E2E de la app empaquetada: `tauri-driver` o equivalente si es viable en CI; si no,
   checklist manual documentado.
8. Rendimiento: criterion para caminos calientes (parseo, normalización, estadística);
   medición de CPU/memoria/fps en máquina de referencia.
9. Pruebas físicas guiadas (las ejecuta el humano): plantillas en
   `docs/validation/templates/`. Cada una produce una carpeta de evidencia: modelo,
   serie, VID/PID observados, versión de la app, fecha, técnico, pasos, resultados,
   capturas de pantalla y archivo de captura. Matriz resumen en
   `docs/validation/matrix.md`.
10. Pruebas de robustez físicas: desconectar durante lectura, durante prueba y durante
    vibración; reconectar; conectar varios mandos; mando con otra app abierta.

Sin pruebas físicas disponibles, el trabajo se reporta como "Pendiente de validación
física", nunca como terminado.

## 15. PLAN POR FASES

Cada fase tiene: Objetivos · Tareas · Archivos · Criterios de aceptación · Pruebas
automatizadas · Pruebas físicas · Resultado verificable. GATE = automático (Arena) +
físico (humano). Nada avanza con errores críticos abiertos (§16).

### FASE 0 — Inspección, arquitectura, estructura y decisiones

**Objetivos**: conocer el repositorio, fijar arquitectura, crear el esqueleto
compilable y resolver incógnitas técnicas con spikes. No se escribe lógica de producto.

**Tareas**:

1. Inspección del repositorio (R1) → `docs/progress/PHASE-0-inspection.md`.
2. Guardar esta especificación en `docs/ARENA_MASTER_SPEC.md`; crear `AGENTS.md`,
   `PROGRESS.md`, `README`, `CHANGELOG`.
3. Workspace Rust con los 11 crates vacíos y reglas de dependencia; `apps/desktop`
   (Tauri 2 + React + TS estricto + Vite); pnpm workspace; configuración de rustfmt,
   clippy, eslint, prettier, tsconfig estricto, `deny.toml`.
4. CI (windows-latest) con todos los chequeos de §6 y `xtask check-compat` /
   `check-no-testkit`.
5. ADRs: ADR-0001 stack, 0002 sin SDL3/RawInput/DirectInput, 0003 modelo de dominio,
   0004 política de escritura, 0005 estados de compatibilidad, 0006 modelo de veredictos.
6. SPIKES (cada uno con informe en `docs/architecture/spikes/` y decisión):
   S1 hidapi en Windows: enumerar, obtener descriptor de reporte (¿función del crate o
   `HidP_*`?), lectura, escritura, hotplug. S2 Identidad de Xbox por XInput: ¿VID/PID por
   `XInputGetCapabilitiesEx` o por correlación con rutas HID "IG_"? Definir fallback
   ("XInput slot N" sin VID/PID) si no es fiable. S3 Hotplug con
   `CM_Register_Notification` sin ventana, más reenumeración de respaldo. S4 Pila PDF
   (printpdf vs genpdf, gráficas con plotters), incluido texto en español y calidad de
   imagen. S5 Streaming Tauri a 60 Hz (Channel) y coste de CPU en la UI; viabilidad de
   `Windows.Gaming.Input` para rumble de gatillos (decidir si se queda para Fase 5).
   S6 Instalador offline: modo WebView2 más adecuado (Windows 11 lo incluye; evaluar
   `embedBootstrapper` vs `offlineInstaller`).
7. `tools/evo-probe` v0: `list` y `descriptor` (volcado JSON de dispositivos HID reales
   con descriptor), para que el humano lo ejecute con sus mandos y devuelva los JSON.
8. Ventana Tauri mínima "EVO CONTROLLER LAB" que muestra versión vía un comando IPC
   (solo para verificar el pipeline Rust↔UI).

**Archivos**: raíz, `crates/*/(Cargo.toml, lib.rs vacíos)`, `tools/*`, `apps/desktop/*`,
`docs/*`, `.github/*`.

**Criterios de aceptación**: build, clippy (`-D warnings`), fmt, tests, typecheck, lint
de todo el workspace en verde; `tauri build --debug` genera la app y abre la ventana;
`xtask check-compat` y `check-no-testkit` funcionan; 6 ADRs y 6 informes de spike
escritos (un spike que requiera hardware queda "Pendiente de ejecución humana" con el
procedimiento exacto); ningún código de producto fuera del alcance.

**Pruebas automatizadas**: las del CI; test que verifica que los tipos TS generados no
derivan.

**Pruebas físicas**: el humano ejecuta `evo-probe` con cada mando disponible y entrega
los JSON (se guardan en `fixtures/probe/`).

**Resultado verificable**: repositorio compilable con CI en verde, documentación de
arquitectura y decisiones, y volcados de `evo-probe` de hardware real.

### FASE 1 — Motor nativo de detección USB y lectura real

**Objetivos**: el motor funciona de extremo a extremo SIN interfaz: detección,
identificación, lectura real, desconexión robusta.

**Tareas**: 1. `evo-core`: tipos y traits de §4. 2. `evo-hal`: enumerador HID, backend
XInput, hotplug, sesión de lectura por dispositivo, timestamps QPC, métricas de reporte
(Hz, jitter, huecos). 3. `evo-registry` + `data/compat/registry.toml` (semillas §3;
estados honestos). 4. `evo-protocols` (lectura solamente en esta fase): `generic_hid`
(por descriptor), `xinput`, `ds4`, `dualsense`/Edge. DS3 y Switch Pro: adaptadores
escritos desde documentación como "pending_validation" solo si hay mando físico para
probar en la Fase 5; si no, quedan como "detected". 5. `evo-signal`: normalización con
valor crudo conservado, convención de ejes, estadística base. 6. `evo-app`: `FrameHub`
(último estado, Recorder sin pérdidas, métricas), `DeviceService`, registro en memoria
de eventos de conexión. 7. `tools/evo-probe monitor` (flujo de frames en consola) y
`tools/evo-capture` (grabación con metadatos).

**Archivos**: `crates/evo-{core,hal,registry,protocols,signal,app,testkit}`, `tools/*`,
`data/compat`, `docs/protocols/*`, `fixtures/captures`.

**Criterios de aceptación**: con un mando real, `evo-probe monitor` muestra VID/PID/
modelo correctos y los valores cambian de forma coherente con cada botón/eje/gatillo
manipulado; desconexión detectada ≤2 s sin cuelgue ni pánico y reconexión recupera la
lectura; XInput identifica el slot y, si el spike S2 lo permitió, VID/PID; Hz medido
razonable y estable; sin fuga de memoria/handles en un soak de 30 min; Recorder sin
pérdidas a carga normal (contador en 0) o se reporta.

**Pruebas automatizadas**: parsers con buffers construidos de offsets documentados
(etiquetar "synthetic": NO cuentan como validación) y con capturas reales cuando
existan; proptest de parsers (sin pánico, sin salida de rango) y normalización; tests
del registro; tests de la máquina de conexión/desconexión con un transporte de prueba
SOLO en `evo-testkit`.

**Pruebas físicas**: plantilla "Fase 1" por mando (conectar, mover cada control,
desconectar en lectura, reconectar, dos mandos a la vez, soak). El humano devuelve
evidencia y capturas reales.

**Resultado verificable**: video/log del monitor con hardware real y fixtures reales en
el repositorio; compat registry actualizado por el humano.

### FASE 2 — Interfaz principal y Live Tester

**Objetivos**: la app muestra Device Center y Live Tester con datos reales.

**Tareas**: sistema de diseño (tokens, tipografías locales, layout "mesa de
laboratorio"); shell con raíl de módulos; Device Center (Módulo A); Live Tester
(Módulo B) con SVG propio para DS4, DualSense/Edge, Xbox y layout genérico por
descriptor; telemetría numérica; Hz; monitor de eventos; visor hex; canal de frames
Tauri ≤60 Hz; manejo visual de conexión/desconexión; estado vacío funcional; i18n
básico.

**Archivos**: `apps/desktop/ui/src/{app,modules/device-center,modules/live-tester,
controllers-svg,components,design,ipc,state,i18n}`, `apps/desktop/src-tauri/{commands,
events}`, `crates/evo-app` (DTOs, comandos), `docs/design/*`.

**Criterios**: cada elemento visual se corresponde con la señal real (verificado con el
mando); sin re-render completo por frame; CPU en reposo mínimo y UI ≥30 fps sin GPU en
la máquina de referencia; layouts correctos en las 5 resoluciones y escalas 100–150%;
navegación por teclado; `prefers-reduced-motion`; el estado de compatibilidad siempre
visible.

**Pruebas automatizadas**: Vitest de store/IPC y componentes; snapshots de render por
resolución; lint y typecheck; deriva de tipos.

**Pruebas físicas**: manipular todos los controles y contrastar visual vs monitor
numérico; hot-plug con la UI abierta; capturas de pantalla en las resoluciones.

**Resultado verificable**: app ejecutable con lectura en vivo y capturas anexadas.

### FASE 3 — Analog Lab y diagnóstico de drift

**Objetivos**: laboratorio de sticks completo (Módulo C) con métricas reales y
veredictos con evidencia.

**Tareas**: implementar en `evo-signal` y `evo-diagnostics` las métricas de §8-C;
`docs/diagnostics/metrics-definitions.md` con definición matemática de cada métrica;
procedimientos guiados con instrucciones en pantalla; scatter XY, polar de
circularidad, series uPlot, tabla de estadísticas; veredictos por reglas con perfil de
umbrales v0 (provisional); validez de evidencia; repetibilidad (ejecutar 3 veces y
comparar); registro de resultados en memoria (persistencia en Fase 7).

**Archivos**: `crates/evo-signal`, `crates/evo-diagnostics`, `crates/evo-app`
(`DiagnosticService`), `ui/src/modules/analog-lab`, `ui/src/charts`,
`docs/diagnostics/*`.

**Criterios**: cada métrica reproduce valores conocidos en tests sintéticos (error
numérico documentado); sobre un mando real sano las métricas son plausibles y
repetibles; con un mando con drift real (si el humano dispone de uno) se detecta;
"evidencia insuficiente" se activa por cobertura/duración/pérdida; ninguna anomalía
categórica con umbrales no calibrados.

**Pruebas automatizadas**: proptest (invariantes: radio≥0, cobertura∈[0,1]), tests
sintéticos con verdad conocida, snapshots sobre grabaciones reales, benchmarks de
cálculo.

**Pruebas físicas**: 3 repeticiones por stick en ≥1 mando sano por familia; mando con
drift si existe; entregar grabaciones reales para calibrar umbrales (propuesta de
umbrales v1 en `docs/diagnostics/thresholds.md` para aprobación humana).

**Resultado verificable**: informe de métricas con grabaciones reales y propuesta de
calibración.

### FASE 4 — Button Lab y Trigger Lab

**Objetivos**: Módulos D y E completos.

**Tareas**: pruebas de §8-D y §8-E; detección de rebote, repeticiones involuntarias,
intervalos; confirmación guiada para fallos intermitentes; barridos de gatillo;
comparación L2/R2; manejo de gatillos digitales (prueba analógica "no disponible");
touchpad como botón/táctil si existe; vistas y estadísticas; calibración de umbrales con
datos reales.

**Archivos**: `crates/evo-diagnostics/{button,trigger}`,
`ui/src/modules/{button-lab,trigger-lab}`, `docs/diagnostics/*`.

**Criterios**: cada botón declarado por `Capabilities` es evaluable individualmente;
rebote simulado NO (se prueba con capturas reales de pulsaciones y con sintéticos solo
para el algoritmo); mensajes de evidencia correctos ("N pulsaciones observadas"); L2/R2
comparables; gatillos digitales tratados correctamente.

**Pruebas automatizadas**: tests de la máquina de cada prueba, sintéticos etiquetados,
snapshots reales.

**Pruebas físicas**: pulsar cada botón ≥10 veces, mantener, pulsar rápido, probar un
botón dañado si existe, tres barridos por gatillo.

**Resultado verificable**: informes de Button/Trigger Lab sobre un mando real.

### FASE 5 — Vibration Lab y protocolos específicos

**Objetivos**: Módulo F y escritura segura de salida; completar protocolos.

**Tareas**: `OutputPort` y comandos de salida en la lista blanca de cada adaptador (DS4,
DualSense/Edge, XInput; DS3 y Switch Pro si hay mando físico y se validó el handshake);
watchdog/auto-parada/pánico (§5); intensidad y motores independientes; confirmación del
técnico; spike de `Windows.Gaming.Input` para gatillos de Xbox One/Series (según S5);
documentación de cada protocolo con fuentes y licencias; completar capacidades
específicas (touchpad, batería, botones extra del Edge) si se pueden validar.

**Archivos**: `crates/evo-protocols/*`, `crates/evo-hal` (escritura),
`crates/evo-diagnostics/vibration`, `ui/src/modules/vibration-lab`,
`docs/protocols/*`.

**Criterios**: ninguna escritura fuera de la lista blanca (test automático que enumera
los bytes emitidos por cada comando); motores se detienen al desconectar, al cerrar la
app, al expirar el temporizador y en pánico; estado "no disponible" donde no aplique;
nada se promociona a "implemented" sin evidencia.

**Pruebas automatizadas**: bytes de salida exactos por comando contra la
especificación; tests del watchdog con transporte de prueba (`evo-testkit`).

**Pruebas físicas**: cada motor por separado, intensidades, desconexión durante
vibración, cierre abrupto de la app, repetir ≥3 veces.

**Resultado verificable**: matriz de vibración por dispositivo con evidencia humana.

### FASE 6 — Automatic Diagnostic

**Objetivos**: Módulo G.

**Tareas**: plan declarativo derivado de `Capabilities`; máquina de estados (pausa,
reintento, omisión, cancelación, interrupción); agregación de veredictos y cobertura;
reglas de evidencia; textos de guía paso a paso; resumen final; manejo de desconexión a
mitad de plan; tests de regresión de reglas.

**Archivos**: `crates/evo-diagnostics/{plan,wizard,verdict}`, `crates/evo-app`,
`ui/src/modules/auto-diagnostic`, `docs/diagnostics/verdict-rules.md`.

**Criterios**: los 5 estados por prueba y global con precedencia correcta; "Correcto"
global imposible con pruebas obligatorias ausentes o evidencia insuficiente;
reproducible; desconexión → "Interrumpida" sin pérdida de lo ya medido.

**Pruebas automatizadas**: tabla de verdad de agregación; tests de la máquina de estados
con transportes de prueba; snapshots de resumen.

**Pruebas físicas**: diagnóstico completo en cada familia disponible; interrupción
deliberada; un mando con falla conocida.

**Resultado verificable**: diagnóstico completo de punta a punta sobre mando real.

### FASE 7 — Historial, SQLite e informes PDF

**Objetivos**: persistencia completa y Módulo H.

**Tareas**: esquema §11 con migraciones y pruebas de migración; repositorios;
persistencia de dispositivos, eventos de conexión, sesiones, pruebas, mediciones,
hallazgos, diagnósticos, informes y reparaciones; evidencia decimada opcional; modelo de
informe y plantilla PDF (según S4) con gráficas de datos reales y hash; historial por
dispositivo; vincular sesión "antes" y "después"; comparación con advertencias de
versión; datos del taller y técnico; exportación/backup de la BD; ajustes.

**Archivos**: `crates/evo-storage`, `crates/evo-reports`, `crates/evo-app`,
`ui/src/modules/report-center`, `docs/api/*` (contrato futuro).

**Criterios**: integridad tras cierre abrupto (transacciones); migraciones desde esquema
N-1; PDF abre en visores estándar, con tildes/ñ correctas y gráficas legibles;
comparación correcta con deltas; sin red; estado de compatibilidad y limitaciones en el
informe.

**Pruebas automatizadas**: SQLite temporal, migraciones, round-trip, comparación,
contenido del PDF (texto y hash), rendimiento con historial grande (≥10 000 mediciones).

**Pruebas físicas**: flujo completo: diagnóstico → informe → reparación simulada por el
técnico (cambia de mando/estado real) → diagnóstico "después" → comparación.

**Resultado verificable**: PDFs reales e historial persistente tras reiniciar.

### FASE 8 — Optimización, compatibilidad, pruebas y distribución

**Objetivos**: calidad de producto y release candidate.

**Tareas**: perfilado y optimización (CPU, memoria, fps, arranque) en máquina sin GPU
dedicada; E2E; soak; robustez (desconexiones, varios mandos, apps concurrentes); matriz
de compatibilidad final publicada con estados honestos; auditoría de
dependencias/licencias (`cargo deny`); revisión de seguridad (CSP, capabilities, lista
blanca de escrituras); instalador NSIS/MSI con WebView2 según S6 funcionando sin
internet; manual de usuario y de mantenimiento; checklist de release; registro de
limitaciones conocidas. Sin publicar nada.

**Criterios**: objetivos de §13 medidos y reportados (cumplan o no); instalación y
desinstalación limpias en Windows 11 limpio; funciona offline; cero errores críticos;
documentación completa.

**Pruebas automatizadas**: suite completa en CI; benchmark; verificación de no-red.

**Pruebas físicas**: instalación en equipo limpio, matriz completa de mandos
disponibles, pruebas de estrés.

**Resultado verificable**: instalador, informe de rendimiento, matriz de compatibilidad y
checklist de release firmada por el humano.

## 16. GATES, SEVERIDAD E INFORME DE FASE

Severidad CRÍTICA (bloquea el avance): cuelgue o pánico, pérdida de datos, identificación
errónea de dispositivo, diagnóstico falso, escritura no autorizada al mando, motor de
vibración que no se detiene, fuga de memoria/handles, bloqueo por desconexión, afirmación
de compatibilidad sin evidencia, fixture presentado como lectura real.

Severidad ALTA: funcionalidad principal incorrecta o sin probar. Severidad MEDIA/BAJA:
resto.

Al terminar CADA fase:

1. Ejecuta toda la batería automática y corrige fallos.
2. Escribe `docs/progress/phase-N-report.md` con: resumen; commits; comandos ejecutados y
   resultados reales (resumidos, sin inventar); tabla de requisitos → estado (R5);
   defectos abiertos por severidad; deuda técnica; PRUEBAS FÍSICAS REQUERIDAS con pasos
   exactos y qué evidencia entregar; métricas de rendimiento medidas; actualización de
   `PROGRESS.md`.
3. DETENTE. No inicies la fase siguiente. Espera el mensaje "APROBADA FASE N" o una
   lista de correcciones. El humano puede autorizar explícitamente avanzar con deuda;
   regístrala en `PROGRESS.md`.

Si el entorno de Arena no puede compilar para Windows o ejecutar pruebas de hardware:
dilo explícitamente en el informe, no marques como probado lo que no ejecutaste, compila
lo que sí pueda (por ejemplo `cargo check --target x86_64-pc-windows-msvc`, o los crates
puros) y deja el resto como "Pendiente de ejecución humana" con instrucciones.

## 17. REGISTRO DE RIESGOS

1. XInput no expone VID/PID → spike S2; fallback "XInput slot N" y cadena de producto
   cuando sea posible; documentar limitaciones en UI.
2. XInput: máx. 4 mandos, gatillos 8 bits, sin botón Guide en la API pública → mostrar
   como limitación del canal; no usar APIs no documentadas sin ADR y aislamiento.
3. DS3 puede requerir driver o feature report de activación y no enumerar bien sin driver
   → "pending_validation" hasta evidencia; nunca prometer.
4. Switch Pro por USB requiere handshake; Joy-Con es principalmente Bluetooth → Charging
   Grip como "pending_validation"; Bluetooth pospuesto y marcado "unsupported en esta
   versión".
5. Escritura accidental dañina → política §5, lista blanca, tests de bytes emitidos.
6. Conflictos con otro software que acapara el mando (Steam Input, DS4Windows, HidHide) →
   detectar fallos de apertura/lectura, mensaje accionable, documentación.
7. Umbrales de diagnóstico sin base → provisionales, versionados, calibración con
   mediciones reales, veredicto máximo "Requiere revisión" hasta calibrar.
8. Lecturas por sondeo XInput limitan resolución temporal → declarar el límite y medir
   cambios por `dwPacketNumber`; nunca atribuir esa limitación al mando.
9. Jitter por temporizador de Windows → temporizador de alta resolución en hilos de
   sondeo; medir en backend.
10. Pérdida de muestras en carga → Recorder sin pérdidas con contador; prueba inválida si
    hay pérdidas.
11. UI lenta sin GPU → Canvas 2D, mutación directa de DOM en el Live Tester, coalescencia
    ≤60 Hz, sin efectos costosos.
12. Hotplug inestable (rebotes de conexión) → debounce y reenumeración de respaldo.
13. Falta de mandos físicos para validar → gates físicos, plantillas, estados honestos.
14. Latencia física no medible → no se mide ni se afirma; solo intervalo/jitter de
    reporte.
15. WebView2 ausente sin internet → decisión S6 y verificación en equipo limpio (Windows
    11 lo incluye).
16. Contaminación de licencias (GPL) → R12, cargo deny, notices.
17. Identidad de dispositivo sin número de serie → avisar; asociación manual; no asumir
    identidad entre sesiones.
18. Instalador sin firma de código → SmartScreen puede advertir; documentarlo como
    pendiente de certificado.
19. Mandos clónicos/genéricos que reportan VID/PID de otras marcas → mostrar "identificado
    por VID/PID, no verificado como original" y no afirmar autenticidad.

## 18. TAREA ACTUAL

EJECUTA ÚNICAMENTE LA FASE 0 (§15). No escribas lógica de producto ni adelantes fases.
Sigue §2, §16 y entrega `docs/progress/phase-0-report.md`. Después detente y espera
instrucciones.

## 19. DATOS A COMPLETAR POR EL USUARIO ANTES DE EJECUTAR

- Repositorio/rama: [COMPLETAR]
- Máquina de referencia (CPU/RAM/GPU): [COMPLETAR]
- Inventario de mandos físicos disponibles (modelo, revisión, ¿con falla conocida?):
  [COMPLETAR]
- Nombre del taller y del técnico para informes: [COMPLETAR]
- ¿Puede Arena compilar para Windows? (sí/no/parcial): [COMPLETAR]
