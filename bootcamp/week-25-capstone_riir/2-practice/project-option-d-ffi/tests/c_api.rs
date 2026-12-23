//! Llama a la API igual que lo haría un programa en C.
//!
//! Un `panic!` en una función `extern "C"` aborta el proceso, y `todo!()` lo es:
//! mientras quede alguno, ejecuta los tests de uno en uno.

use project_option_d_ffi::*;
use std::ptr::{null, null_mut};

#[test]
fn crc32_writes_the_result() {
    let mut out = 0;
    // SAFETY: los punteros son de datos vivos de este test.
    let status = unsafe { hash_crc32(b"123456789".as_ptr(), 9, &mut out) };
    assert_eq!((status, out), (HashStatus::Ok, 0xCBF4_3926));
}

#[test]
fn hasher_accumulates_pieces() {
    let mut out = 0;
    // SAFETY: `hasher` viene de hasher_new y se libera una sola vez, al final.
    unsafe {
        let hasher = hasher_new();
        assert_eq!(hasher_update(hasher, b"foo".as_ptr(), 3), HashStatus::Ok);
        assert_eq!(hasher_update(hasher, null(), 0), HashStatus::Ok);
        assert_eq!(hasher_update(hasher, b"bar".as_ptr(), 3), HashStatus::Ok);
        assert_eq!(hasher_finish(hasher, &mut out), HashStatus::Ok);
        hasher_free(hasher);
    }
    assert_eq!(out, 0x8594_4171_f739_67e8);
}

#[test]
fn null_pointers_are_rejected() {
    let mut out = 7;
    // SAFETY: la API acepta punteros nulos y responde con un error.
    unsafe {
        let hasher = hasher_new();
        let null_error = HashStatus::NullPointer;
        assert_eq!(hash_crc32(null(), 3, &mut 0), null_error);
        assert_eq!(hash_crc32(b"a".as_ptr(), 1, null_mut()), null_error);
        assert_eq!(hasher_update(null_mut(), null(), 0), null_error);
        assert_eq!(hasher_update(hasher, null(), 3), null_error);
        assert_eq!(hasher_finish(null(), &mut out), null_error);
        assert_eq!(hasher_finish(hasher, null_mut()), null_error);
        hasher_free(hasher);
        hasher_free(null_mut());
    }
    assert_eq!(out, 7, "si hay error, out no cambia");
}
