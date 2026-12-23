//! Practica 01: Tests Unitarios
//!
//! Las funciones ya funcionan: tu trabajo es escribir sus tests.

fn main() {
    println!("=== Practica 01: Tests Unitarios ===\n");

    println!("Suma: 5 + 3 = {}", add(5, 3));
    println!("Resta: 10 - 4 = {}", subtract(10, 4));
    println!("Multiplica: 6 * 7 = {}", multiply(6, 7));
    println!("Divide: 20 / 4 = {}", divide(20, 4));

    match divide_safe(10, 2) {
        Ok(r) => println!("Divide safe: 10 / 2 = {}", r),
        Err(e) => println!("Error: {}", e),
    }

    println!("\nEjecuta: cargo test");
}

// ============================================
// EJERCICIO 1: Operaciones basicas
// ============================================

/// Suma dos numeros.
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

/// Resta dos numeros.
pub fn subtract(a: i32, b: i32) -> i32 {
    a - b
}

/// Multiplica dos numeros.
pub fn multiply(a: i32, b: i32) -> i32 {
    a * b
}

// ============================================
// EJERCICIO 2: Division con panic
// ============================================

/// Divide dos numeros.
///
/// # Panics
///
/// Produce panic si `b` es cero.
pub fn divide(a: i32, b: i32) -> i32 {
    if b == 0 {
        panic!("Division por cero");
    }
    a / b
}

// ============================================
// EJERCICIO 3: Division safe con Result
// ============================================

/// Divide dos numeros de forma segura.
///
/// # Errors
///
/// Retorna error si `b` es cero.
pub fn divide_safe(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err("Division por cero".to_string())
    } else {
        Ok(a / b)
    }
}

// ============================================
// TESTS: reemplaza cada todo!()
// ============================================

#[cfg(test)]
mod tests {
    use super::*;

    // Ejemplo resuelto: un caso, una idea, un nombre que la describe
    #[test]
    fn test_subtract_negative_result() {
        assert_eq!(subtract(3, 10), -7);
    }

    // ------------------------------------------
    // EJERCICIO 1: Tests basicos
    // ------------------------------------------
    mod add_tests {
        use super::*;

        #[test]
        fn test_add_positives() {
            todo!("Compara add(2, 3) con su resultado usando assert_eq!")
        }

        #[test]
        fn test_add_negatives() {
            todo!("Los dos sumandos son negativos")
        }

        #[test]
        fn test_add_with_zero() {
            todo!("Sumar cero no cambia el numero")
        }
    }

    mod multiply_tests {
        use super::*;

        #[test]
        fn test_multiply_by_zero() {
            todo!("Cualquier numero por cero da cero")
        }

        #[test]
        fn test_multiply_negatives() {
            todo!("El producto de dos negativos es positivo: usa assert!")
        }

        #[test]
        fn test_multiply_is_not_add() {
            todo!("Con assert_ne!, busca dos numeros en los que multiply y add difieran")
        }
    }

    // ------------------------------------------
    // EJERCICIO 2: Tests con panic
    // ------------------------------------------
    mod divide_tests {
        use super::*;

        #[test]
        fn test_divide_with_remainder() {
            todo!("La division entera descarta el resto")
        }

        // El mensaje de expected evita aceptar un panic por otra causa
        #[test]
        #[should_panic(expected = "Division por cero")]
        fn test_divide_by_zero() {
            todo!("Llama a divide con divisor 0")
        }
    }

    // ------------------------------------------
    // EJERCICIO 3: Tests con Result
    // ------------------------------------------
    mod divide_safe_tests {
        use super::*;

        #[test]
        fn test_divide_safe_error() {
            todo!("Comprueba el mensaje del Err, no solo que haya error")
        }

        #[test]
        fn test_divide_safe_with_result() -> Result<(), String> {
            todo!("Usa ? sobre divide_safe y termina con Ok(())")
        }
    }

    // ------------------------------------------
    // EJERCICIO 4: Organizacion
    // ------------------------------------------
    // TODO: crea el submodulo subtract_tests, mueve ahi el test de ejemplo
    // y agrega un caso mas.
}
