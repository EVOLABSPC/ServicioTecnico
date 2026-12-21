# Registro de riesgos

Copiado de §17 de la especificación maestra y ampliado con el estado real y la mitigación
prevista. Se mantiene vivo: cada fase actualiza la columna **Estado**.

Leyenda de estado: **Abierto** · **Mitigado (diseño)** · **Mitigado (implementado)** ·
**Cerrado**

| # | Riesgo | Impacto | Mitigación | Estado |
| --- | --- | --- | --- | --- |
| 1 | XInput no expone VID/PID | Identificación errónea (crítico) | Spike S2; fallback "XInput slot N" sin VID/PID, mostrado como limitación del canal; correlación opcional con interfaces HID `IG_` | Abierto (spike S2 pendiente de ejecución humana) |
| 2 | XInput: máx. 4 mandos, gatillos 8 bits, sin botón Guide | Diagnóstico incompleto percibido como fallo del mando | Declarar la limitación en `Capabilities` y en el informe; no usar APIs no documentadas sin ADR | Mitigado (diseño) |
| 3 | DS3 requiere driver o feature report de activación | No enumera / no lee | `pending_validation` hasta evidencia; nunca prometer; mensaje accionable en UI | Abierto |
| 4 | Switch Pro requiere handshake USB; Joy-Con es Bluetooth | Lectura incompleta | Handshake en lista blanca (§5) solo con mando físico; Joy-Con marcado `unsupported` en v1 | Abierto (Joy-Con ya marcado `unsupported`) |
| 5 | Escritura accidental dañina | Daño al mando del cliente (crítico) | Política §5, lista blanca por adaptador, test que enumera bytes emitidos, watchdog | Mitigado (diseño) |
| 6 | Steam Input / DS4Windows / HidHide acaparan el mando | Fallo de apertura o lectura | Abrir en modo compartido; detectar y explicar; documentar conflictos en la UI y en el manual | Mitigado (diseño) |
| 7 | Umbrales sin base científica | Diagnóstico falso (crítico) | Perfiles versionados, umbral máximo "Requiere revisión" hasta calibrar, calibración con datos reales en Fase 3/4 | Mitigado (diseño) |
| 8 | El sondeo XInput limita la resolución temporal | Atribuir al mando una limitación del canal | Medir por `dwPacketNumber`, declarar la limitación, no inferir latencia | Mitigado (diseño) |
| 9 | Jitter por temporizador de Windows | Métricas de intervalos contaminadas | `timeBeginPeriod(1)` en hilos de sondeo + guard; medir jitter en backend | Abierto (Fase 1) |
| 10 | Pérdida de muestras bajo carga | Evidencia no fiable | Recorder con cola acotada y contador; pérdidas ⇒ `Insufficient` | Mitigado (diseño) |
| 11 | UI lenta sin GPU dedicada | Mala experiencia y fps < 30 | Canvas 2D, mutación de refs, coalescencia ≤60 Hz, sin blur/sombras | Mitigado (diseño) |
| 12 | Hotplug inestable (rebotes) | Conexiones/desconexiones fantasma | Debounce + reenumeración de respaldo cada ~2 s + deduplicación por `DeviceId` | Abierto (Fase 1) |
| 13 | Falta de mandos físicos para validar | Nada se puede declarar `implemented` | Gates físicos, plantillas, estados honestos, `evo-probe` para recoger datos | Abierto (permanente) |
| 14 | Latencia física no medible | Promesa imposible | Prohibido afirmarla; solo intervalo de reporte y jitter | Mitigado (regla de producto) |
| 15 | WebView2 ausente sin internet | Instalación fallida | Decisión S6 (`offlineInstaller`), verificación en equipo limpio (Fase 8) | Mitigado (diseño, S6) |
| 16 | Contaminación de licencias (GPL) | Problema legal | R12, `cargo deny`, `THIRD_PARTY_NOTICES.md`, revisión de fuentes de protocolo | Mitigado (proceso) |
| 17 | Dispositivo sin número de serie | Identidad no garantizable entre sesiones | Aviso explícito en UI e informe + asociación manual al historial | Mitigado (diseño) |
| 18 | Instalador sin firma de código | SmartScreen advierte | Documentar como pendiente de certificado; no ocultar el aviso | Abierto (Fase 8) |
| 19 | Clones que declaran VID/PID de marca | Afirmación falsa de autenticidad | "Identificado por VID/PID, no verificado como original"; nunca afirmar autenticidad | Mitigado (regla de producto) |
| 20 | *(nuevo, Fase 0)* **Confirmado por el usuario:** el entorno del agente no compila para Windows (ni Rust/crates.io) | Código Rust entregado sin verificación | Se declara explícitamente en el informe; CI en `windows-latest` es el gate; los crates puros se pueden compilar en cualquier máquina con toolchain | Abierto (Fase 0) |
| 21 | *(nuevo, Fase 0)* Versiones exactas de `windows`/`hidapi`/`ts-rs` no verificadas (sin red al registro) | Errores de compilación en el primer CI | API usada de forma conservadora; una sola función Win32 aislada; el informe indica exactamente qué revisar si falla | Abierto (Fase 0) |
| 22 | *(nuevo, Fase 0)* Tipos TS generados escritos a mano en esta fase | Deriva silenciosa | `xtask gen-types --check` en CI regenera y compara; si difiere, el comando indica exactamente que hay que regenerar y commitear | Mitigado (proceso) |

## Riesgos aceptados conscientemente

- **Riesgo 13** (falta de hardware) no se puede eliminar: es la razón por la que el producto
  distingue estados de compatibilidad en lugar de prometer.
- **Riesgo 18** (firma de código) requiere un certificado que no existe en este proyecto
  todavía; se documentará en el release candidate.
