//! # evo-capture — grabación de reportes REALES para fixtures
//!
//! Graba reportes de un mando físico junto a los metadatos de procedencia
//! (dispositivo, VID/PID, fecha, técnico, herramienta y versión) en
//! `fixtures/captures/<modelo>/<fecha>/`.
//!
//! **Estado: no implementado (Fase 1).** Requiere el motor de lectura
//! (`evo-hal` + `evo-protocols`) que se construye en la Fase 1. La herramienta
//! existe desde la Fase 0 como esqueleto para dejar fijado el contrato de la CLI y
//! la estructura de las fixtures.
//!
//! No hay modo simulación ni grabación sintética: las fixtures se toman siempre de
//! hardware real y nunca se presentan como otra cosa (R3).
#![forbid(unsafe_code)]

use std::process::ExitCode;

use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(
    name = "evo-capture",
    version,
    about = "Grabación de reportes reales con metadatos para fixtures (EVO CONTROLLER LAB)"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Graba reportes de un dispositivo real durante N segundos.
    Record {
        /// VID:PID del dispositivo a grabar (p. ej. `054C:09CC`).
        #[arg(long, value_name = "VVVV:PPPP")]
        vid_pid: String,
        /// Duración de la grabación en segundos.
        #[arg(long, default_value_t = 30)]
        seconds: u64,
        /// Nombre del técnico que realiza la captura (queda en `meta.json`).
        #[arg(long, value_name = "NOMBRE")]
        technician: String,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    match cli.command {
        Command::Record {
            vid_pid,
            seconds,
            technician,
        } => {
            // Se valida la forma del argumento para que el esqueleto sea coherente,
            // pero no se inventa ninguna grabación.
            let parts: Vec<&str> = vid_pid.split(':').collect();
            let valid = parts.len() == 2
                && parts
                    .iter()
                    .all(|part| part.len() == 4 && part.chars().all(|c| c.is_ascii_hexdigit()));

            if !valid {
                eprintln!("error: --vid-pid debe tener el formato VVVV:PPPP en hexadecimal (p. ej. 054C:09CC)");
                return ExitCode::from(2);
            }
            if technician.trim().is_empty() {
                eprintln!(
                    "error: --technician no puede estar vacío: la captura debe estar firmada"
                );
                return ExitCode::from(2);
            }

            eprintln!(
                "error: `evo-capture record` no está implementado todavía (Fase 1).\n\
                 Solicitud válida para {vid_pid} durante {seconds} s por {technician}, pero no se \
                 ha grabado nada: esta herramienta nunca genera datos que no vengan de hardware real."
            );
            ExitCode::FAILURE
        },
    }
}
