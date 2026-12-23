//! Práctica 01: Raw Pointers
//!
//! Los tests describen el resultado esperado. Completa los `todo!()` y escribe
//! un comentario `// SAFETY:` en cada bloque `unsafe`.

/// Lee un `i32` a través de un `*const i32`.
///
/// Es segura: la referencia de entrada ya garantiza que el puntero es válido.
fn read_through_pointer(value: &i32) -> i32 {
    todo!("Crea un *const i32 desde la referencia y léelo")
}

/// Suma 1 a un `i32` a través de un `*mut i32`.
fn increment_through_pointer(value: &mut i32) {
    todo!("Crea un *mut i32 y suma 1 a través de él")
}

/// Lee el valor apuntado, o devuelve `None` si el puntero es nulo.
///
/// # Safety
/// Si `ptr` no es nulo, debe estar alineado y apuntar a un `T` inicializado.
unsafe fn read_or_none<T: Copy>(ptr: *const T) -> Option<T> {
    todo!("is_null() antes de desreferenciar")
}

/// Suma los elementos recorriendo el slice con aritmética de punteros.
fn sum_with_pointers(numbers: &[i32]) -> i32 {
    todo!("Recorre con as_ptr() y add(i), sin indexar")
}

fn main() {
    let mut x = 42;
    println!("Leído: {}", read_through_pointer(&x));

    increment_through_pointer(&mut x);
    println!("Incrementado: {x}");

    // SAFETY: `&x` es un puntero válido durante toda la llamada.
    println!("No nulo: {:?}", unsafe { read_or_none(&x) });

    println!("Suma: {}", sum_with_pointers(&[10, 20, 30]));

    // TODO (ejercicio 5): explica en un comentario por qué leer `dangling` sería UB.
    // Crear el puntero no es un error; desreferenciarlo, sí.
    let dangling: *const i32 = {
        let temporary = 7;
        &temporary
    };
    println!("¿Es nulo? {}", dangling.is_null());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_value() {
        assert_eq!(read_through_pointer(&99), 99);
    }

    #[test]
    fn increments_value() {
        let mut x = 9;
        increment_through_pointer(&mut x);
        assert_eq!(x, 10);
    }

    #[test]
    fn null_pointer_is_none() {
        // SAFETY: un puntero nulo cumple el contrato de la función.
        assert_eq!(unsafe { read_or_none(std::ptr::null::<i32>()) }, None);
    }

    #[test]
    fn valid_pointer_is_some() {
        let x = 1.5_f64;
        // SAFETY: `&x` apunta a un valor vivo e inicializado.
        assert_eq!(unsafe { read_or_none(&x) }, Some(1.5));
    }

    #[test]
    fn sums_slice() {
        assert_eq!(sum_with_pointers(&[1, 2, 3, 4]), 10);
        assert_eq!(sum_with_pointers(&[]), 0);
    }
}
