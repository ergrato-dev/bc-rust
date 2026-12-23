//! Hashes no criptográficos con API C.
//!
//! Este archivo solo traduce entre C y Rust. Los algoritmos están en `hash`.
//! `cargo build` genera `capstone_d.h` a partir de los tipos y comentarios.
#![deny(missing_docs)]
#![deny(clippy::undocumented_unsafe_blocks)]

mod hash;

use hash::Fnv1a;
use std::ptr::NonNull;

/// Resultado de cada llamada.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub enum HashStatus {
    /// Todo fue bien.
    Ok = 0,
    /// Un puntero obligatorio era nulo. No se escribió nada.
    NullPointer = 1,
}

/// Cálculo en curso. C solo guarda el puntero; no ve su contenido.
pub struct Hasher(Fnv1a);

/// Convierte el par puntero y longitud de C en un slice.
///
/// Un puntero nulo solo se acepta con longitud 0: es un buffer vacío.
///
/// # Safety
///
/// Si `data` no es nulo, debe apuntar a `len` bytes legibles que nadie modifique
/// durante `'a`.
unsafe fn bytes<'a>(data: *const u8, len: usize) -> Option<&'a [u8]> {
    match NonNull::new(data.cast_mut()) {
        // SAFETY: no es nulo, y quien llama garantiza los `len` bytes.
        Some(data) => Some(unsafe { std::slice::from_raw_parts(data.as_ptr(), len) }),
        None if len == 0 => Some(&[]),
        None => None,
    }
}

/// Calcula el CRC-32 de un buffer y lo escribe en `out`.
///
/// # Safety
///
/// `data` debe apuntar a `len` bytes legibles, o ser nulo si `len` es 0. `out`
/// debe ser nulo o apuntar a un `uint32_t` donde se pueda escribir.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hash_crc32(data: *const u8, len: usize, out: *mut u32) -> HashStatus {
    // SAFETY: son las mismas condiciones que exige esta función.
    let Some(data) = (unsafe { bytes(data, len) }) else {
        return HashStatus::NullPointer;
    };
    // SAFETY: `out` es nulo o válido para escribir.
    let Some(out) = (unsafe { out.as_mut() }) else {
        return HashStatus::NullPointer;
    };
    *out = hash::crc32(data);
    HashStatus::Ok
}

/// Crea un cálculo FNV-1a. Hay que liberarlo con `hasher_free`.
#[unsafe(no_mangle)]
pub extern "C" fn hasher_new() -> *mut Hasher {
    todo!(
        "Reserva un Hasher y entrega el puntero a C: {}",
        Fnv1a::new().finish()
    )
}

/// Añade `len` bytes al cálculo.
///
/// # Safety
///
/// TODO: qué debe garantizar quien llama
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hasher_update(
    hasher: *mut Hasher,
    data: *const u8,
    len: usize,
) -> HashStatus {
    todo!("Comprueba los dos punteros: {hasher:?} {data:?} {len}")
}

/// Escribe en `out` el hash de lo añadido hasta ahora. Se puede seguir añadiendo.
///
/// # Safety
///
/// TODO: qué debe garantizar quien llama
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hasher_finish(hasher: *const Hasher, out: *mut u64) -> HashStatus {
    todo!("Escribe el resultado en {out:?} solo si {hasher:?} es válido")
}

/// Libera el cálculo. Con un puntero nulo no hace nada, igual que `free`.
///
/// # Safety
///
/// TODO: qué debe garantizar quien llama
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hasher_free(hasher: *mut Hasher) {
    todo!("Recupera el Box para que se libere {hasher:?}")
}
