# ADR-0004 — Política de escritura en el dispositivo (lista blanca y watchdog)

- **Estado**: Aceptado (implementación en la Fase 5)
- **Fecha**: 2026-12-21
- **Fase**: 0

## Contexto

El mando es propiedad del cliente y puede estar en el banco de trabajo a medio reparar. Una
escritura equivocada puede dejarlo en un estado raro (calibración alterada, LED bloqueado,
motores girando) o, en el peor caso, dañarlo lógicamente. A la vez, hay escrituras
**imprescindibles**: la vibración (que es una prueba del producto) y algún handshake de
activación sin el cual ciertos mandos no emiten reportes completos.

## Decisión

### 1. Todo es solo lectura por defecto

`evo-core::DeviceTransport` expone `read` de forma obligatoria; la escritura es una capacidad
adicional (`OutputPort`) que cada adaptador debe **declarar explícitamente**.

### 2. Lista blanca por adaptador

Cada adaptador publica una constante auditable con los únicos comandos que puede emitir:

```rust
pub struct WhitelistedCommand {
    pub id: &'static str,          // "rumble", "led.basic", "handshake.activate"
    pub max_payload: usize,
    pub max_duration_ms: Option<u32>,
    pub rationale: &'static str,   // por qué es necesario + fuente documentada
}
```

Sin entrada en esa lista, el comando **no existe** en el código. Un test automático enumera
todos los bytes que cada comando puede emitir y los compara con la especificación documentada en
`docs/protocols/*.md` (Fase 5).

### 3. Prohibiciones explícitas de v1

- Escritura de calibración.
- Actualización de firmware.
- Cambios de emparejamiento o de dirección MAC.
- Feature reports desconocidos.
- Fuzzing de comandos (ni siquiera en pruebas con hardware real).

### 4. Vibración: cuatro redes de seguridad

| Red | Mecanismo |
| --- | --- |
| Duración máxima | Cada pulso declara `max_duration_ms`; el watchdog programa "motores a 0" **antes** de enviar el pulso |
| Desconexión | El hilo de salida detecta el fallo de escritura y el cierre del handle; intenta parada y registra |
| Cierre de app | `Drop` del `VibrationGuard` envía la parada (por eso **no** se usa `panic = "abort"`) |
| Pánico | `panic hook` global envía la parada antes de abortar el proceso |

Ninguna prueba de vibración puede dejar los motores activos: si no se puede confirmar la parada,
se registra como defecto crítico y el producto debe negarse a vibrar de nuevo hasta reiniciar.

### 5. Modo compartido y no interferencia

Los dispositivos se abren con `FILE_SHARE_READ | FILE_SHARE_WRITE` y, cuando la operación lo
permite, **sin** permisos de escritura (la consulta de descriptor es el ejemplo ya implementado
en `evo-hal::windows_hid`). Si otra aplicación tiene el mando en exclusiva, se informa como
`DeviceBusy` con un mensaje accionable que nombra a los sospechosos habituales (Steam Input,
DS4Windows, HidHide).

## Consecuencias

- **Positivas**: la superficie de riesgo queda reducida a comandos enumerables y revisables; el
  técnico puede confiar en que conectar un mando a EVO no lo va a modificar.
- **Negativas**: algunos dispositivos requerirán un handshake para dar datos completos; sin él
  el adaptador se queda en `pending_validation` (honesto) en lugar de "arreglarlo" escribiendo a
  ciegas.
- **Riesgos asociados**: 5 (escritura dañina) y 6 (conflictos con otro software).

## Alternativas descartadas

- **Permitir escritura genérica con confirmación del usuario**: un diálogo no protege contra un
  bug; una lista blanca sí.
- **Desactivar la vibración por completo**: es una de las pruebas del producto (Módulo F) y su
  ausencia impediría diagnosticar un motor roto.
