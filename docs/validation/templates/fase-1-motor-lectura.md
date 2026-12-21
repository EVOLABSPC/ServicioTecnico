# Plantilla — Fase 1: motor de lectura y robustez (a ejecutar cuando el motor exista)

Este documento se entrega ya en la Fase 0 para que el taller conozca **qué se le va a pedir** y con
qué criterio se aceptará la Fase 1.

> **Estado**: no ejecutable todavía. La Fase 1 no está implementada. Ningún resultado de esta
> plantilla existe aún; cualquier casilla marcada sin evidencia sería un incumplimiento de R5.

## Datos a registrar

| Campo | Valor |
| --- | --- |
| Fecha y hora | |
| Técnico | |
| Modelo y VID:PID observados | |
| Versión de la app | |
| Adaptador usado | |

## Pruebas (todas obligatorias)

### 1. Identificación y lectura básica

```powershell
cargo run -p evo-probe -- monitor
```

- [ ] Muestra VID/PID y modelo coherentes con el mando.
- [ ] Al pulsar cada botón, **solo** cambia el botón correspondiente (recorrer todos).
- [ ] Al mover cada stick, los valores cambian de forma monótona y vuelven cerca del centro.
- [ ] Al recorrer cada gatillo, el valor va de reposo a fondo.
- [ ] La frecuencia de reporte mostrada es estable (± 10 % en reposo).

### 2. Desconexión durante lectura

- [ ] Desconectar el cable en plena lectura: sin cuelgue, sin pánico, mensaje claro.
- [ ] Detección en **≤ 2 s** (cronometrar).
- [ ] En el Administrador de tareas los handles **no** crecen tras 20 ciclos de conectar/desconectar.

### 3. Reconexión

- [ ] Reconectar: se recupera la lectura automáticamente sin reiniciar la aplicación.
- [ ] No aparecen dispositivos duplicados en el registro de eventos.

### 4. Dos mandos a la vez

- [ ] Ambos aparecen identificados por separado.
- [ ] Desconectar uno **no** interrumpe la lectura del otro.

### 5. Mando con otra aplicación abierta

- [ ] Con Steam abierto (y con DS4Windows/HidHide si el taller los usa): documentar qué pasa.
- [ ] Si falla la apertura, el mensaje nombra el software sospechoso y sugiere cerrarlo.

### 6. Soak de 30 minutos

- [ ] Con el mando conectado y en reposo, 30 min: memoria del proceso sin crecer > 5 %.
- [ ] Handles estables.
- [ ] Ningún error en el log.

### 7. Pérdidas del recorder

- [ ] Ejecutar una captura de prueba: el contador de pérdidas debe ser **0**.
- [ ] Si no es 0, anotar la cifra y el escenario exacto (es un defecto a corregir, no un dato a
      esconder).

## Evidencia a entregar

- [ ] Registro (`log`) de la sesión de `monitor`.
- [ ] Grabación real (`evo-capture`) de 30 s por mando, en `fixtures/captures/`.
- [ ] Capturas de pantalla de la app y del Administrador de tareas (memoria/handles).
- [ ] Esta plantilla cumplimentada, con **Técnico:** y fecha.

## Criterio de aceptación de la fase

La matriz `docs/validation/matrix.md` se actualiza fila a fila. Solo entonces la Fase 1 puede
declararse "Pendiente de validación física" → "Validado físicamente (con evidencia)" para un
modelo concreto, y solo el humano puede tocar `data/compat/registry.toml`.
