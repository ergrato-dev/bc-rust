//! Práctica 01: Llamar a C desde Rust
//!
//! `getpid` y `process_id` están resueltas y sirven de modelo.

use libc::{c_char, c_int, c_void, size_t};
use std::ffi::CString;

unsafe extern "C" {
    // `safe`: no recibe nada y nunca falla, así que se llama sin `unsafe`.
    safe fn getpid() -> c_int;

    // TODO: declara strlen, abs, toupper, malloc y free.
    // Copia los tipos del manual de C (`man 3 strlen`) con los de `libc`.
}

/// Identificador de este proceso.
fn process_id() -> i32 {
    getpid()
}

/// Longitud en bytes, medida por `strlen`. `None` si `s` contiene un byte nulo.
fn strlen_safe(s: &str) -> Option<usize> {
    todo!("Convierte s en CString y llama a strlen")
}

/// Valor absoluto, calculado por `abs`.
///
/// En C, `abs(INT_MIN)` es comportamiento indefinido: devuelve `None` en ese caso.
fn abs_safe(n: i32) -> Option<i32> {
    todo!("Descarta i32::MIN y llama a abs")
}

/// Pasa a mayúsculas las letras ASCII, byte a byte, con `toupper`.
fn to_upper_c(s: &str) -> String {
    todo!("Llama a toupper con cada byte y reconstruye el String")
}

/// Copia `data` en un buffer de `malloc`, lo lee de vuelta y lo libera con `free`.
///
/// Devuelve `None` si `malloc` no consigue memoria.
fn round_trip_malloc(data: &[u8]) -> Option<Vec<u8>> {
    todo!("malloc, comprobar nulo, copiar, leer y free. ¿Qué pasa si data está vacío?")
}

fn main() {
    println!("pid = {}", process_id());
    println!("strlen(\"hola\") = {:?}", strlen_safe("hola")); // Some(4)
    println!("abs(-42) = {:?}", abs_safe(-42)); // Some(42)
    println!("{}", to_upper_c("hola, ferris")); // HOLA, FERRIS
    println!("{:?}", round_trip_malloc(b"abc")); // Some([97, 98, 99])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn process_id_matches_std() {
        assert_eq!(process_id() as u32, std::process::id());
    }

    #[test]
    fn strlen_counts_bytes() {
        assert_eq!(strlen_safe(""), Some(0));
        assert_eq!(strlen_safe("hello"), Some(5));
        assert_eq!(strlen_safe("ñ"), Some(2));
    }

    #[test]
    fn strlen_rejects_interior_nul() {
        assert_eq!(strlen_safe("a\0b"), None);
    }

    #[test]
    fn abs_both_signs() {
        assert_eq!(abs_safe(10), Some(10));
        assert_eq!(abs_safe(-10), Some(10));
    }

    #[test]
    fn abs_min_has_no_result() {
        assert_eq!(abs_safe(i32::MIN), None);
    }

    #[test]
    fn to_upper_only_changes_ascii() {
        assert_eq!(to_upper_c("rust 2024"), "RUST 2024");
        assert_eq!(to_upper_c("año"), "AñO");
    }

    #[test]
    fn malloc_round_trip() {
        assert_eq!(round_trip_malloc(&[1, 2, 3]), Some(vec![1, 2, 3]));
        assert_eq!(round_trip_malloc(&[]), Some(vec![]));
    }
}
