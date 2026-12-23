//! `rwc`: cuenta líneas, palabras y bytes, como `wc`.

use clap::Parser;
use std::path::PathBuf;
use std::process::ExitCode;

/// Cuenta líneas, palabras y bytes de cada archivo.
#[derive(Parser)]
#[command(name = "rwc", version)]
struct Args {
    /// Muestra las líneas
    #[arg(short, long)]
    lines: bool,

    // TODO: añade -w/--words y -c/--bytes
    /// Archivos que leer. Sin ninguno, lee la entrada estándar
    files: Vec<PathBuf>,
}

fn main() -> ExitCode {
    let args = Args::parse();
    todo!(
        "Cuenta {} archivos (líneas: {}) y devuelve un código de salida",
        args.files.len(),
        args.lines
    )
}
