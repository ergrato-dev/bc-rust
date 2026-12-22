// practice-04-attribute-macro/src/main.rs
//
// Crate consumidor de los attribute macros `#[log_call]` y `#[rename]`.
// Implementa el crate -impl y este archivo compilará + pasará los tests.

use practice_04_attribute_macro_impl::{log_call, rename};

// ── Funciones anotadas con #[log_call] ───────────────────────────────────────

#[log_call]
fn sum(a: i32, b: i32) -> i32 {
    a + b
}

#[log_call]
fn greeting(name: &str) -> String {
    format!("Hola, {}!", name)
}

// ── Función renombrada con #[rename] ─────────────────────────────────────────

// Nota: el nombre original en el source es `add`, pero el macro
// lo renombra a `addition` — la función se llama como `addition(...)`.
#[rename("addition")]
fn add(x: i32, y: i32) -> i32 {
    x + y
}

fn main() {
    // log_call debe imprimir antes y después del resultado
    let s = sum(3, 4);
    println!("suma = {s}");

    let g = greeting("mundo");
    println!("{g}");

    let r = addition(10, 5);
    println!("adicion = {r}");
}

#[cfg(test)]
mod tests {
    use super::*;

    // ── Tests de #[log_call] ─────────────────────────────────────────────
    #[test]
    fn test_log_call_returns_correct_value() {
        // El macro no debe cambiar el valor de retorno
        assert_eq!(sum(2, 3), 5);
    }

    #[test]
    fn test_log_call_strings() {
        let r = greeting("Rust");
        assert_eq!(r, "Hola, Rust!");
    }

    #[test]
    fn test_log_call_multiple_calls() {
        // Múltiples invocaciones deben funcionar igual
        assert_eq!(sum(0, 0), 0);
        assert_eq!(sum(-1, 1), 0);
        assert_eq!(sum(100, -50), 50);
    }

    // ── Tests de #[rename] ───────────────────────────────────────────────
    #[test]
    fn test_rename_renamed_function() {
        // La función debe ser accesible con el nuevo nombre
        assert_eq!(addition(3, 4), 7);
    }

    #[test]
    fn test_rename_correct_value() {
        assert_eq!(addition(-5, 5), 0);
        assert_eq!(addition(100, 200), 300);
    }
}
