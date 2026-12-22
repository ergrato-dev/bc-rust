//! # rwc — Contador de palabras/líneas/bytes (RIIR de `wc`)
//!
//! Reemplazo de la utilidad `wc` de Unix, implementado en Rust.
//!
//! ## Uso
//!
//! ```bash
//! rwc file.txt           # líneas, words, bytes
//! rwc -l file.txt        # solo líneas
//! rwc -w file.txt        # solo words
//! rwc -c file.txt        # solo bytes
//! rwc -l -w file.txt     # líneas y palabras
//! echo "hola mundo" | rwc   # leer desde stdin
//! ```

use clap::Parser;
use std::fs;
use std::io::{self, Read};

/// rwc — Reescritura de `wc` en Rust
#[derive(Parser, Debug)]
#[command(
    name = "rwc",
    version = "0.1.0",
    about = "Cuenta líneas, palabras y bytes de archivos de texto"
)]
struct Args {
    /// Archivos a procesar (si no se especifica, lee de stdin)
    files: Vec<String>,

    /// Contar líneas
    #[arg(short = 'l', long)]
    lines: bool,

    /// Contar palabras
    #[arg(short = 'w', long)]
    words: bool,

    /// Contar bytes
    #[arg(short = 'c', long)]
    bytes: bool,
}

/// Resultado del conteo de un texto.
#[derive(Debug, Default, PartialEq)]
struct Counts {
    /// Número de líneas.
    lines: usize,
    /// Número de palabras.
    words: usize,
    /// Número de bytes.
    bytes: usize,
}

/// Cuenta líneas, palabras y bytes de un texto.
fn count(text: &str) -> Counts {
    Counts {
        lines: text.lines().count(),
        words: text.split_whitespace().count(),
        bytes: text.len(),
    }
}

fn print_counts(counts: &Counts, name: &str, args: &Args) {
    let show_all = !args.lines && !args.words && !args.bytes;
    let mut partes = Vec::new();

    if args.lines || show_all {
        partes.push(format!("{:8}", counts.lines));
    }
    if args.words || show_all {
        partes.push(format!("{:8}", counts.words));
    }
    if args.bytes || show_all {
        partes.push(format!("{:8}", counts.bytes));
    }

    println!("{} {name}", partes.join(""));
}

fn main() -> io::Result<()> {
    let args = Args::parse();

    if args.files.is_empty() {
        // Leer de stdin
        let mut content = String::new();
        io::stdin().read_to_string(&mut content)?;
        let c = count(&content);
        print_counts(&c, "", &args);
    } else {
        let mut total = Counts::default();
        let show_total = args.files.len() > 1;

        for file in &args.files {
            match fs::read_to_string(file) {
                Ok(content) => {
                    let c = count(&content);
                    total.lines += c.lines;
                    total.words += c.words;
                    total.bytes += c.bytes;
                    print_counts(&c, file, &args);
                }
                Err(e) => {
                    eprintln!("rwc: {file}: {e}");
                }
            }
        }

        if show_total {
            print_counts(&total, "total", &args);
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_empty() {
        let c = count("");
        assert_eq!(c, Counts { lines: 0, words: 0, bytes: 0 });
    }

    #[test]
    fn count_one_line() {
        let c = count("hola mundo\n");
        assert_eq!(c.lines, 1);
        assert_eq!(c.words, 2);
        assert_eq!(c.bytes, 11);
    }

    #[test]
    fn count_multiple_lines() {
        let text = "hola\nmundo\nRust\n";
        let c = count(text);
        assert_eq!(c.lines, 3);
        assert_eq!(c.words, 3);
    }

    #[test]
    fn count_multiple_spaces() {
        let c = count("  hola   mundo  ");
        assert_eq!(c.words, 2);
    }
}
