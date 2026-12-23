//! Práctica 02: Funciones `unsafe`
//!
//! `sum_slices` está resuelta y sirve de modelo: contrato en `# Safety` y un
//! comentario `// SAFETY:` en cada bloque.

/// Suma dos slices elemento a elemento usando aritmética de punteros.
///
/// # Safety
/// El caller debe garantizar:
/// - `a` y `b` apuntan a `len` elementos inicializados y alineados
/// - `out` apunta a un buffer con espacio para `len` elementos
/// - `out` no se solapa con `a` ni con `b`
unsafe fn sum_slices(a: *const f64, b: *const f64, out: *mut f64, len: usize) {
    for i in 0..len {
        // SAFETY: `i < len` y el caller garantiza `len` elementos en los tres.
        unsafe { *out.add(i) = *a.add(i) + *b.add(i) };
    }
}

/// Copia `count` elementos de `src` a `dst`, sin usar `ptr::copy*`.
///
/// # Safety
/// TODO: documenta qué debe garantizar el caller
unsafe fn copy_manual<T: Copy>(src: *const T, dst: *mut T, count: usize) {
    todo!("Lee y escribe elemento a elemento con add(i)")
}

/// Envoltura segura de `copy_manual`: copia `src` al principio de `dst`.
///
/// # Panics
/// Si `dst` es más corto que `src`.
fn copy_into<T: Copy>(src: &[T], dst: &mut [T]) {
    todo!("Comprueba las longitudes y llama a copy_manual")
}

/// Divide un slice en dos mitades mutables: `[0, mid)` y `[mid, len)`.
///
/// El borrow checker no acepta dos `&mut` del mismo slice, aunque aquí no se
/// solapen. Por eso la biblioteca estándar también usa `unsafe` en este caso.
///
/// # Panics
/// Si `mid > slice.len()`.
fn split_at_mut_manual<T>(slice: &mut [T], mid: usize) -> (&mut [T], &mut [T]) {
    todo!("Comprueba mid y usa slice::from_raw_parts_mut dos veces")
}

fn main() {
    let a = [1.0_f64, 2.0, 3.0];
    let b = [10.0_f64, 20.0, 30.0];
    let mut out = [0.0_f64; 3];
    // SAFETY: los tres arrays tienen 3 elementos y no se solapan.
    unsafe { sum_slices(a.as_ptr(), b.as_ptr(), out.as_mut_ptr(), 3) };
    println!("{out:?}"); // [11.0, 22.0, 33.0]

    let mut buffer = [0; 5];
    copy_into(&[1, 2, 3], &mut buffer);
    println!("{buffer:?}"); // [1, 2, 3, 0, 0]

    let (left, right) = split_at_mut_manual(&mut buffer, 2);
    std::mem::swap(&mut left[0], &mut right[0]);
    println!("{buffer:?}"); // [3, 2, 1, 0, 0]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sum_is_correct() {
        let a = [1.0_f64, 2.0, 3.0];
        let b = [10.0_f64, 20.0, 30.0];
        let mut out = [0.0_f64; 3];
        // SAFETY: arrays con longitud 3, sin solapamiento.
        unsafe { sum_slices(a.as_ptr(), b.as_ptr(), out.as_mut_ptr(), 3) };
        assert_eq!(out, [11.0, 22.0, 33.0]);
    }

    #[test]
    fn copy_manual_copies_only_count() {
        let src = [1, 2, 3];
        let mut dst = [0; 3];
        // SAFETY: ambos arrays tienen al menos 2 elementos.
        unsafe { copy_manual(src.as_ptr(), dst.as_mut_ptr(), 2) };
        assert_eq!(dst, [1, 2, 0]);
    }

    #[test]
    fn copy_into_keeps_the_rest() {
        let mut dst = ['x'; 4];
        copy_into(&['a', 'b'], &mut dst);
        assert_eq!(dst, ['a', 'b', 'x', 'x']);
    }

    #[test]
    #[should_panic(expected = "dst es demasiado corto")]
    fn copy_into_checks_length() {
        copy_into(&[1, 2, 3], &mut [0; 2]);
    }

    #[test]
    fn split_gives_two_mutable_halves() {
        let mut data = [1, 2, 3, 4, 5];
        let (left, right) = split_at_mut_manual(&mut data, 2);
        left[0] = 10;
        right[0] = 30;
        assert_eq!((left.len(), right.len()), (2, 3));
        assert_eq!(data, [10, 2, 30, 4, 5]);
    }

    #[test]
    fn split_accepts_both_ends() {
        let mut data = [1, 2];
        assert!(split_at_mut_manual(&mut data, 0).0.is_empty());
        assert!(split_at_mut_manual(&mut data, 2).1.is_empty());
    }

    #[test]
    #[should_panic(expected = "mid fuera de rango")]
    fn split_checks_mid() {
        split_at_mut_manual(&mut [1, 2], 3);
    }
}
