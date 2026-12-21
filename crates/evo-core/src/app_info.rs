use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Identidad de la aplicación expuesta a la interfaz.
///
/// Es el DTO mínimo que permite comprobar el pipeline completo
/// Rust → Tauri → React durante la Fase 0. El tipo TypeScript correspondiente se
/// genera con `cargo run -p xtask -- gen-types` y CI falla si deriva.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AppInfo {
    /// Nombre comercial del producto.
    pub name: String,
    /// Versión de la aplicación (semver, de `CARGO_PKG_VERSION`).
    pub version: String,
    /// Triple de destino de compilación (p. ej. `x86_64-pc-windows-msvc`).
    pub target: String,
    /// Perfil de compilación: `debug` o `release`.
    pub profile: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_with_camel_case_keys() {
        let info = AppInfo {
            name: "EVO CONTROLLER LAB".to_string(),
            version: "0.1.0".to_string(),
            target: "x86_64-pc-windows-msvc".to_string(),
            profile: "debug".to_string(),
        };

        let json = serde_json::to_string(&info).expect("AppInfo debe serializar a JSON");
        assert!(json.contains("\"name\""), "json inesperado: {json}");
        assert!(json.contains("\"version\""), "json inesperado: {json}");
        assert!(json.contains("\"target\""), "json inesperado: {json}");
        assert!(json.contains("\"profile\""), "json inesperado: {json}");
    }

    #[test]
    fn round_trips_through_json() {
        let info = AppInfo {
            name: "EVO CONTROLLER LAB".to_string(),
            version: "0.1.0".to_string(),
            target: "x86_64-pc-windows-msvc".to_string(),
            profile: "release".to_string(),
        };

        let json = serde_json::to_string(&info).expect("serializa");
        let back: AppInfo = serde_json::from_str(&json).expect("deserializa");
        assert_eq!(info, back);
    }
}
