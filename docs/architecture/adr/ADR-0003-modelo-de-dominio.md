# ADR-0003 — Modelo de dominio y conservación del valor crudo

- **Estado**: Aceptado (tipos completos se implementan en la Fase 1; este ADR fija la forma)
- **Fecha**: 2026-12-21
- **Fase**: 0

## Contexto

El diagnóstico técnico depende de datos que un "tester" normal descarta: el valor crudo del eje,
el rango declarado, el informe de reporte original, el número de secuencia y el timestamp
monótono. Si el modelo de dominio normaliza "hacia delante" (guarda solo el valor convertido a
−1..1), la información necesaria para detectar drift, zona muerta o saltos se pierde para
siempre.

## Decisión

### 1. El valor crudo nunca se descarta

```rust
pub struct AxisSample {
    pub raw: i32,        // valor tal como llegó del dispositivo
    pub raw_min: i32,    // rango declarado por el adaptador o el descriptor
    pub raw_max: i32,
    pub norm: f32,       // −1.0 ..= 1.0 (convención X→derecha+, Y→arriba+)
}
```

`raw_report: Option<RawReport>` se conserva en el `InputFrame` (para el visor hex) y el
`Recorder` guarda los bytes tal cual durante una prueba.

### 2. Unidades y convenciones fijas

| Campo | Tipo | Convención |
| --- | --- | --- |
| `t_host_ns` | `u64` | Nanosegundos desde el inicio del proceso (QPC/`Instant`), monótono |
| `seq` | `u64` | Contador por dispositivo, sin huecos salvo pérdida (que se detecta) |
| `axes[].norm` | `f32` | `[-1.0, 1.0]`; X→derecha+, Y→arriba+ (el "arriba" es +1, no −1) |
| `triggers[].norm` | `f32` | `[0.0, 1.0]`; reposo 0, fondo 1 |
| `buttons` | bitset | Sobre `LogicalButton` (enum estable, nunca reordenado) |
| `hat` | `HatState` | 8 direcciones + 4 booleanos para permitir diagonales simultáneas |

`norm` nunca es `NaN` ni `inf`: la normalización tiene tests de propiedad que lo garantizan
(§14.2). Si `raw_max == raw_min` el resultado es `0.0` y se registra un hallazgo de
configuración inválida del adaptador.

### 3. `Capabilities` es un contrato, no una promesa

`Capabilities` declara **solo** lo que el adaptador o el descriptor HID demuestran: lista de
botones presentes, ejes, tipo de gatillo (analógico/digital), motores de vibración y si se puede
controlar intensidad, touchpad, IMU, batería y `limitations` (texto para la UI, p. ej. "XInput:
gatillos de 8 bits, sin botón Guide"). La UI **no** puede mostrar controles que no estén
declarados: no hay placeholders decorativos.

### 4. Identidad de dispositivo

`DeviceId` se compone de: VID, PID, número de serie (si existe), número de interfaz y ruta del
dispositivo. Si no hay serie, la identidad **no** se garantiza entre sesiones: el DTO incluye
`identity_stable: bool` y la UI debe avisarlo (riesgo 17). La asociación al historial es manual.

### 5. Errores

Un único enum de error de dominio en `evo-core` (`EvoError`) con variantes tipadas
(`DeviceNotFound`, `DeviceBusy`, `ReadTimeout`, `ProtocolUnsupported`, `PermissionDenied`,
`InvalidConfiguration`, `Storage`, `Internal`). `anyhow` se permite **solo** en los bordes
(binarios de `tools/*` y el `main` de Tauri), nunca en las capas de dominio.

## Consecuencias

- **Positivas**: cualquier métrica futura (drift, histéresis, saltos, zona muerta) se puede
  recalcular desde una grabación; los tests pueden comparar `raw` contra capturas reales; los
  adaptadores pueden cambiar de convención sin perder datos.
- **Negativas**: los frames ocupan más memoria (accionable: `raw_report` es `Option` y el
  Recorder puede decimar la evidencia persistida, nunca la de análisis).
- **Dependencias**: `evo-core` mantiene el grafo limpio; los tipos se derivan con `serde` y
  `ts-rs` para que el DTO de la UI no derive nunca.

## Verificación prevista (Fase 1)

- Proptest: `normalize(raw, min, max)` siempre en rango y nunca `NaN`.
- Golden test: parsear una captura real y comparar con un snapshot `insta` de los campos `raw`.
