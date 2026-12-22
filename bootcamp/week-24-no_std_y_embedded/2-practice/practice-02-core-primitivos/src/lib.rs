//! Demostración de primitivos de `core::` disponibles en `no_std`.
#![no_std]

use core::mem;
use core::ptr;

/// Retorna el tamaño en bytes de un tipo en compile-time.
pub const fn size_of_type<T>() -> usize {
    mem::size_of::<T>()
}

/// Retorna la alineación de un tipo en compile-time.
pub const fn align_of_type<T>() -> usize {
    mem::align_of::<T>()
}

/// Intercambia dos valores en memoria.
pub fn swap_values<T>(a: &mut T, b: &mut T) {
    mem::swap(a, b);
}

/// Copia bytes de `src` a `dst` con `core::ptr::copy_nonoverlapping`.
///
/// # Safety
/// `dst` debe tener al menos `n` bytes de espacio disponible.
/// `src` y `dst` no deben solaparse.
pub unsafe fn copy_bytes(src: *const u8, dst: *mut u8, n: usize) {
    // SAFETY: la función es unsafe — el caller garantiza los invariantes.
    unsafe { ptr::copy_nonoverlapping(src, dst, n) };
}

/// Rellena un slice con un valor constante.
pub fn fill<T: Copy>(slice: &mut [T], value: T) {
    for elem in slice.iter_mut() {
        *elem = value;
    }
}

/// Demuestra tamaños de tipos comunes (verificable en compile-time).
pub const U8_SIZE: usize = size_of_type::<u8>();
pub const U32_SIZE: usize = size_of_type::<u32>();
pub const F64_SIZE: usize = size_of_type::<f64>();

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_correct() {
        assert_eq!(U8_SIZE, 1);
        assert_eq!(U32_SIZE, 4);
        assert_eq!(F64_SIZE, 8);
    }

    #[test]
    fn swap_works() {
        let (mut a, mut b) = (10i32, 20i32);
        swap_values(&mut a, &mut b);
        assert_eq!(a, 20);
        assert_eq!(b, 10);
    }

    #[test]
    fn fill_works() {
        let mut data = [0u8; 8];
        fill(&mut data, 0xFF);
        assert!(data.iter().all(|&x| x == 0xFF));
    }

    #[test]
    fn copy_bytes_safe() {
        let src = [1u8, 2, 3, 4];
        let mut dst = [0u8; 4];
        // SAFETY: dst tiene 4 bytes, src tiene 4 bytes, no se solapan.
        unsafe { copy_bytes(src.as_ptr(), dst.as_mut_ptr(), 4) };
        assert_eq!(dst, src);
    }
}
