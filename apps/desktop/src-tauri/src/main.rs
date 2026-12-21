// En release no se abre consola detrás de la ventana (calidad de producto).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![forbid(unsafe_code)]

fn main() {
    evo_controller_lab_lib::run();
}
