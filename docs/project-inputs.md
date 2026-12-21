# Datos del proyecto aportados por el usuario (§19)

Registro de los datos que la especificación maestra (§19) exige **antes** de ejecutar las fases.
Se mantiene aquí para que cualquier sesión futura sepa qué hay, qué falta y qué está bloqueado por
cada dato ausente. **No se rellena ningún campo por suposición**: un campo vacío es un
requisito pendiente, no un dato.

Última actualización: 2026-12-21.

## Estado

| Dato | Valor | Estado | Fecha |
| --- | --- | --- | --- |
| Repositorio / rama | `EVOLABSPC/ServicioTecnico` · rama de sesión `arena/5dee3068-serviciotecnico` (base `b6932fd` de `main`) | **Completado por el agente** (derivado del repositorio, no del usuario) | 2026-12-21 |
| Máquina de referencia (CPU / RAM / GPU / build de Windows 11) | — | **PENDIENTE** | — |
| Mandos físicos (modelo, revisión, ¿falla conocida?) | — | **PENDIENTE** | — |
| Taller / técnico para los informes | — | **PENDIENTE** | — |
| ¿Puede Arena compilar para Windows? | **NO** | **CONFIRMADO por el usuario** y verificado por el agente (sin toolchain Rust; sin acceso a `static.rust-lang.org` ni a `index.crates.io`) | 2026-12-21 |

## Qué bloquea cada dato que falta

### Máquina de referencia — bloquea la medición, no la implementación

§13 exige medir y reportar: CPU < 3 % de un núcleo, memoria del backend < 60 MB, ≥ 30 fps sin GPU,
arranque < 3 s y soak de 30 min sin crecimiento > 5 %. Sin la máquina de referencia:

- Las fases 1–7 se pueden **implementar y validar automáticamente**, pero las cifras de rendimiento
  quedan como **"no medidas"** (nunca estimadas).
- La Fase 8 no se puede cerrar (sus criterios son medidas reales).
- Se puede empezar a medir en cuanto se indique el equipo; basta con CPU, RAM, GPU (o "sin GPU
  dedicada") y build de Windows 11.

### Mandos físicos — determina qué adaptadores se escriben

Es el dato con más impacto en el alcance real:

| Mando disponible | Consecuencia |
| --- | --- |
| DualShock 4 (v1/v2) | `ds4` puede pasar de `detected` a `pending_validation` en Fase 1 y a validación física en Fase 5 |
| DualSense / Edge | ídem para `dualsense` (+ botones del Edge y touchpad, si se confirman) |
| Xbox 360 / One / Series | XInput + resolución del spike S2; rumble de gatillo (S5) |
| DualShock 3 | **Sin mando físico no se escribe el adaptador** (riesgo 3): queda `detected` |
| Switch Pro | **Sin mando físico no se escribe el adaptador** (handshake, riesgo 4): queda `detected` |
| Joy-Con / Charging Grip | Joy-Con: `unsupported` en v1 (Bluetooth). Grip: `detected` hasta evidencia |

También hace falta saber **si alguno tiene una falla conocida**: un mando con avería real es el
mejor banco de pruebas para verificar que el diagnóstico detecta lo que debe detectar (y el único
modo de comprobar que no produce falsos negativos).

### Taller / técnico — necesario para los informes y la evidencia

- Los informes PDF (Fase 7) incluyen datos del taller y del técnico (configurables en Ajustes).
- La evidencia de validación exige una línea `Técnico:` firmada; `xtask check-compat` la verifica.
- Sin este dato se puede desarrollar, pero **ningún dispositivo podrá promocionarse a `implemented`**
  porque la evidencia no estaría firmada.

## Consecuencia confirmada: Arena no compila para Windows

Confirmado por el usuario el 2026-12-21 y verificado por el agente. Reglas que se derivan y que
aplican a **todas** las fases:

1. **Ningún cambio en Rust puede declararse "Implementado y probado automáticamente" por el
   agente.** El estado máximo que puede declarar sobre código Rust es **"Pendiente de compilación y
   ejecución en Windows"** (abreviado **PC** en los informes).
2. **El gate automático real de Rust es el CI de GitHub Actions** (`windows-latest`,
   `.github/workflows/ci.yml`) o una máquina Windows del taller. La primera ejecución del CI es,
   por tanto, parte del entregable de cada fase, no un extra.
3. El agente **sí** puede verificar de forma real: todo el frontend (TypeScript, ESLint, Prettier,
   Vitest, build de Vite), la coherencia de los datos del repositorio (registro de compatibilidad,
   JSON/YAML, estructura de crates y documentos) y la revisión estática del código Rust.
4. Ninguna cifra de rendimiento de §13 puede medirse desde el entorno del agente.

## Cómo se completa este documento

Cuando el usuario aporte un dato, se actualiza la fila correspondiente (valor + estado
`COMPLETADO` + fecha) y, si cambia el alcance, se refleja en `docs/validation/matrix.md` y en
`docs/progress/PROGRESS.md`.
