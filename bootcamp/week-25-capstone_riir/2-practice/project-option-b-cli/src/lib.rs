//! Conteo de líneas, palabras y bytes, como `wc`.
#![deny(missing_docs)]

use std::io::{self, BufRead};
use std::ops::AddAssign;

/// Resultado de contar una entrada.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Counts {
    /// Saltos de línea. Si la última línea no acaba en uno, no cuenta.
    pub lines: u64,
    /// Palabras separadas por espacios ASCII.
    pub words: u64,
    /// Bytes.
    pub bytes: u64,
}

impl AddAssign for Counts {
    fn add_assign(&mut self, other: Self) {
        todo!("Suma cada campo de {other:?}")
    }
}

/// Cuenta una entrada sin cargarla entera en memoria.
///
/// La entrada no tiene que ser UTF-8: `wc` también cuenta archivos binarios.
///
/// # Errors
///
/// Devuelve el error de lectura, si lo hay.
///
/// # Examples
///
/// ```
/// let counts = project_option_b_cli::count("hola mundo\n".as_bytes())?;
/// assert_eq!((counts.lines, counts.words, counts.bytes), (1, 2, 11));
/// # Ok::<(), std::io::Error>(())
/// ```
pub fn count(mut reader: impl BufRead) -> io::Result<Counts> {
    todo!("Lee trozo a trozo con BufRead::read_until")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn counts(input: &[u8]) -> (u64, u64, u64) {
        let c = count(input).unwrap();
        (c.lines, c.words, c.bytes)
    }

    #[test]
    fn counts_like_wc() {
        assert_eq!(counts(b""), (0, 0, 0));
        assert_eq!(counts(b"hola mundo\nRust\n"), (2, 3, 16));
        assert_eq!(counts(b"  hola   mundo  "), (0, 2, 16));
        assert_eq!(counts(b"\n\n\n"), (3, 0, 3));
    }

    #[test]
    fn last_line_without_newline_is_not_counted() {
        assert_eq!(counts(b"uno\ndos"), (1, 2, 7));
    }

    #[test]
    fn accepts_invalid_utf8() {
        assert_eq!(counts(&[0xFF, b' ', 0xFE, b'\n']), (1, 2, 4));
    }

    #[test]
    fn small_reads_do_not_split_words() {
        // Un buffer de 2 bytes obliga a leer cada palabra a trozos
        let reader = io::BufReader::with_capacity(2, &b"palabra larga\n"[..]);
        assert_eq!(count(reader).unwrap().words, 2);
    }

    #[test]
    fn counts_can_be_added() {
        let mut total = count(&b"a b\n"[..]).unwrap();
        total += count(&b"c\n"[..]).unwrap();
        assert_eq!(
            total,
            Counts {
                lines: 2,
                words: 3,
                bytes: 6
            }
        );
    }
}
