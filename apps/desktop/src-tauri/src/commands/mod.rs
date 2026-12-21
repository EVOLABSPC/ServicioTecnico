//! Comandos IPC expuestos a la interfaz (lista blanca explícita).
//!
//! Reglas:
//! - Un comando por caso de uso; nombre en `snake_case` (Tauri lo expone igual).
//! - Ningún comando recibe rutas arbitrarias del sistema de ficheros ni ejecuta
//!   procesos.
//! - Todo dato devuelto sale de `evo-app` (o de `evo-core` vía `evo-app`), nunca de
//!   constantes inventadas ni de ejemplos.

use evo_core::AppInfo;

/// Devuelve la identidad real del binario en ejecución (nombre, versión, target y
/// perfil de compilación).
///
/// La interfaz lo usa en la ventana mínima de la Fase 0 para comprobar que el
/// canal IPC funciona de extremo a extremo.
#[tauri::command]
#[must_use]
pub fn app_info() -> AppInfo {
    evo_app::app_info()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_returns_the_real_build_identity() {
        let info = app_info();
        assert_eq!(info, evo_app::app_info());
        assert!(!info.version.is_empty());
    }
}
