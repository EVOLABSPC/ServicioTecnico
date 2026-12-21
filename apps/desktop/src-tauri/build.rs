//! Script de compilación de Tauri: genera el contexto, las capabilities y los
//! recursos necesarios para empaquetar la aplicación.
//!
//! Nota para CI y desarrollo: `tauri::generate_context!()` incrusta el contenido de
//! `frontendDist` (`apps/desktop/ui/dist`), así que el frontend debe compilarse
//! **antes** que este crate.

fn main() {
    tauri_build::build();
}
