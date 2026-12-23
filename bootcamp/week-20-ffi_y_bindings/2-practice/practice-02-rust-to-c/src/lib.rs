//! Práctica 02: Exportar Rust a C
//!
//! `point_new` está resuelta y sirve de modelo.

use std::ffi::{CStr, c_char};

/// Punto 2D exportado a C.
#[repr(C)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// Lectura de un sensor. C la declara con los campos en este mismo orden.
// TODO: sin un atributo, Rust reordena estos campos. Añádelo.
pub struct Sample {
    pub kind: u8,
    pub value: f64,
    pub valid: u8,
}

/// Crea un `Point` en el heap de Rust. C debe liberarlo con `point_free`.
#[unsafe(no_mangle)]
pub extern "C" fn point_new(x: f64, y: f64) -> *mut Point {
    Box::into_raw(Box::new(Point { x, y }))
}

/// Libera un `Point` creado con `point_new`. Con un puntero nulo no hace nada.
///
/// # Safety
/// `ptr` es nulo o viene de `point_new`, y no se ha liberado antes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn point_free(ptr: *mut Point) {
    todo!("Comprueba nulo y recupera el Box")
}

/// Distancia euclidiana entre dos puntos, o `-1.0` si alguno es nulo.
///
/// # Safety
/// TODO: documenta qué debe garantizar el caller
#[unsafe(no_mangle)]
pub unsafe extern "C" fn point_distance(a: *const Point, b: *const Point) -> f64 {
    todo!("Comprueba los nulos, crea referencias y calcula la distancia")
}

/// Número de caracteres (no de bytes) de una cadena C en UTF-8.
///
/// Devuelve `-1` si `s` es nulo o no es UTF-8 válido.
///
/// # Safety
/// `s` es nulo o apunta a una cadena terminada en nulo.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn count_chars(s: *const c_char) -> i64 {
    todo!("Comprueba nulo, usa CStr::from_ptr y trata el error de to_str")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{offset_of, size_of};
    use std::ptr;

    // SAFETY (todos los tests): los punteros son nulos o vienen de datos vivos del test.

    #[test]
    fn sample_has_c_layout() {
        assert_eq!(offset_of!(Sample, kind), 0);
        assert_eq!(offset_of!(Sample, value), 8);
        assert_eq!(offset_of!(Sample, valid), 16);
        assert_eq!(size_of::<Sample>(), 24);
    }

    #[test]
    fn distance_basic() {
        let a = Point { x: 0.0, y: 0.0 };
        let b = Point { x: 3.0, y: 4.0 };
        assert!((unsafe { point_distance(&a, &b) } - 5.0).abs() < 1e-10);
    }

    #[test]
    fn distance_null_returns_minus_one() {
        let a = Point { x: 0.0, y: 0.0 };
        assert_eq!(unsafe { point_distance(&a, ptr::null()) }, -1.0);
        assert_eq!(unsafe { point_distance(ptr::null(), &a) }, -1.0);
    }

    #[test]
    fn point_new_and_free() {
        let p = point_new(1.0, 2.0);
        assert!(!p.is_null());
        assert_eq!(unsafe { (*p).y }, 2.0);
        unsafe { point_free(p) };
    }

    #[test]
    fn free_accepts_null() {
        unsafe { point_free(ptr::null_mut()) };
    }

    #[test]
    fn count_chars_is_not_strlen() {
        assert_eq!(unsafe { count_chars(c"año".as_ptr()) }, 3);
        assert_eq!(unsafe { count_chars(c"".as_ptr()) }, 0);
    }

    #[test]
    fn count_chars_reports_errors() {
        assert_eq!(unsafe { count_chars(ptr::null()) }, -1);
        assert_eq!(unsafe { count_chars(c"\xFF".as_ptr()) }, -1);
    }
}
