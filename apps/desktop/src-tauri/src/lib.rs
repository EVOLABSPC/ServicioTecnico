//! # Contenedor de escritorio de EVO CONTROLLER LAB
//!
//! Responsabilidad única: exponer casos de uso de `evo-app` a la interfaz mediante
//! comandos y eventos explícitos (lista blanca). Aquí **no** hay lógica de
//! diagnóstico, ni acceso a hardware, ni I/O de dispositivos.
//!
//! En la Fase 0 solo existe el comando `app_info`, que sirve para verificar el
//! pipeline completo Rust → Tauri → React sin datos simulados.
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod commands;
pub mod events;

/// Arranca el bucle principal de la aplicación.
///
/// La ventana es la definida en `tauri.conf.json`; las capabilities están en
/// `capabilities/default.json` (mínimas: sin shell, sin acceso amplio al sistema de
/// ficheros).
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![commands::app_info])
        .run(tauri::generate_context!())
        .expect("el bucle principal de Tauri finalizó con un error irrecuperable");
}
