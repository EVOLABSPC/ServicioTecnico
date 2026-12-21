# Evidencia de validación física

Cada carpeta de esta jerarquía es la prueba de que un dispositivo se ha validado
físicamente con EVO CONTROLLER LAB. Sin evidencia aquí, ninguna entrada de
`data/compat/registry.toml` puede estar en estado `implemented` (§3).

Estructura obligatoria:

```
docs/validation/evidence/<id-del-registro>/<AAAA-MM-DD>/
├─ README.md          # plantilla cumplimentada: pasos, resultados, Técnico:
├─ captura.json       # volcado de `evo-probe` / grabación de `evo-capture`
├─ pantalla-*.png     # capturas de pantalla de la aplicación
└─ (opcional) notas adicionales
```

El nombre de `<id-del-registro>` debe coincidir exactamente con el campo `id` de la
entrada correspondiente de `data/compat/registry.toml`, y el nombre de la carpeta
fechada debe ser una fecha ISO (`AAAA-MM-DD`).

`cargo run -p xtask -- check-compat` comprueba:

1. Que cada entrada `implemented` tiene al menos una carpeta fechada con
   `README.md` no vacío.
2. Que ese `README.md` contiene una línea `Técnico: <nombre>`.
3. Que el resto del esquema del registro es coherente (ids y VID:PID únicos,
   familias y estados conocidos).

Nada de esto lo puede generar el agente: la evidencia la aporta el técnico.
