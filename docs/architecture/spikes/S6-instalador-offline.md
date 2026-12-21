# Spike S6 — Instalador offline y modo de despliegue de WebView2

- **Estado**: **Decidido** (aplicado en `tauri.conf.json`). Verificación en equipo limpio:
  **Pendiente de ejecución humana** (Fase 8).
- **Fecha**: 2026-12-21
- **Fase**: 0

## Pregunta

¿Qué modo de instalación de WebView2 garantiza que EVO CONTROLLER LAB se instale en un equipo de
taller **sin internet**?

## Contexto

- Windows 11 incluye WebView2 Runtime de serie, pero puede faltar o estar dañado en equipos
  restaurados, con imágenes personalizadas o tras limpiezas agresivas.
- El producto se define como 100 % offline: un instalador que requiera descargar WebView2
  incumpliría §1 y §13.

## Opciones de Tauri 2 (`bundle.windows.webviewInstallMode`)

| Modo | Comportamiento | ¿Apto offline? |
| --- | --- | --- |
| `downloadBootstrapper` | Descarga el bootstrapper y luego el runtime | **No** |
| `embedBootstrapper` | Incluye el bootstrapper (pequeño) pero **descarga** el runtime al instalar | **No** |
| `offlineInstaller` | Incluye el instalador completo de WebView2 dentro del paquete | **Sí** |
| `fixedRuntime` | Empaqueta un runtime fijo junto a la app | Sí, pero infla mucho y complica actualizaciones de seguridad |
| `skip` | No instala nada (asume WebView2 presente) | No para equipos limpios |

Fuente: documentación pública de Microsoft sobre distribución de WebView2
(<https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/distribution>) y de Tauri 2
sobre empaquetado de Windows (<https://v2.tauri.app/distribute/windows-installer/>).

## Decisión

- `webviewInstallMode = { type = "offlineInstaller", silent = true }` (ya configurado).
- Empaquetado con **NSIS** (`installMode = "perMachine"`, idiomas español e inglés).
- Coste aceptado: el instalador crece del orden de 100–150 MB por incluir el runtime.
- `fixedRuntime` se descarta en v1: añade ~200 MB y obliga a mantener el runtime actualizado a
  mano, con riesgo de seguridad. Se reconsiderará si el taller encuentra equipos sin WebView2 y
  sin posibilidad de instalarlo.
- **Firma de código**: no hay certificado. SmartScreen mostrará advertencia; se documenta como
  limitación conocida (riesgo 18) y **no** se oculta.

## Verificación pendiente (procedimiento, Fase 8)

En una máquina **Windows 11 limpia** (máquina virtual recién creada, **sin** conexión a red):

1. Copiar el instalador por USB y ejecutarlo.
2. Comprobar que la instalación termina sin pedir red ni mostrar errores de WebView2.
3. Abrir la aplicación y verificar que arranca a ventana usable en < 3 s.
4. Desinstalar desde Configuración → Aplicaciones: no deben quedar carpetas de datos del usuario
   (`%LOCALAPPDATA%\EVO Controller Lab\` se conserva a propósito: contiene historial; documentar
   el comportamiento y ofrecer borrado manual en el manual de usuario).
5. Repetir en un equipo con WebView2 **desinstalado a propósito** para probar el camino difícil.
6. Registrar tamaño del instalador y tiempo de instalación reales en el informe de Fase 8.

### Criterios de aceptación

- [ ] Instalación completa sin red.
- [ ] Arranque correcto en equipo sin WebView2 preinstalado.
- [ ] Desinstalación limpia (sin restos en Archivos de programa).
- [ ] Tamaño y tiempos documentados.

## Riesgos relacionados

15 (WebView2 ausente) y 18 (SmartScreen sin firma).
