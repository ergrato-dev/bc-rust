//! Práctica 01: Closures Básicos
//!
//! En esta práctica aprenderás a:
//! - Crear closures con diferentes sintaxis
//! - Pasar closures como argumentos
//! - Retornar closures de funciones

fn main() {
    println!("=== Práctica 01: Closures Básicos ===\n");

    // Ejercicio 1: Crear closures simples
    let double = make_doubler();
    println!("Ejercicio 1 - Duplicar 5: {}", double(5));

    // Ejercicio 2: Closure que suma
    let result = apply_operation(10, 20, make_adder());
    println!("Ejercicio 2 - Suma: {}", result);

    // Ejercicio 3: Closure con múltiples operaciones
    let numbers = vec![1, 2, 3, 4, 5];
    let processed = process_list(&numbers, make_transformer());
    println!("Ejercicio 3 - Procesados: {:?}", processed);

    // Ejercicio 4: Closure como filtro
    let filtered: Vec<i32> = numbers.iter()
        .filter(make_even_filter())
        .copied()
        .collect();
    println!("Ejercicio 4 - Pares: {:?}", filtered);

    // Ejercicio 5: Closure que retorna closure
    let multiplier = make_multiplier(3);
    println!("Ejercicio 5 - 7 * 3 = {}", multiplier(7));;

    println!("\n✅ Todos los ejercicios completados!");
}

// ============================================================
// EJERCICIO 1: Crear un closure que duplica
// ============================================================
// Implementa un closure que multiplique por 2
//
// TODO: Retorna un closure que duplique el valor
// ============================================================

fn make_doubler() -> impl Fn(i32) -> i32 {
    // TODO: Retorna un closure que multiplique x por 2
    // ↓ Cambia esto por: |x| x * 2
    |x| x
}

// ============================================================
// EJERCICIO 2: Closure que suma dos números
// ============================================================
// Crea un closure que sume sus dos argumentos
//
// TODO: Retorna un closure que sume a + b
// ============================================================

fn make_adder() -> impl Fn(i32, i32) -> i32 {
    // TODO: Retorna un closure que sume dos números
    // ↓ Cambia esto por: |a, b| a + b
    |a, _b| a
}

/// Aplica una operación a dos números
fn apply_operation<F>(a: i32, b: i32, op: F) -> i32
where
    F: Fn(i32, i32) -> i32,
{
    op(a, b)
}

// ============================================================
// EJERCICIO 3: Transformador de lista
// ============================================================
// Crea un closure que transforme cada elemento:
// - Si es par, multiplica por 2
// - Si es impar, suma 1
//
// TODO: Implementa la lógica de transformación
// ============================================================

fn make_transformer() -> impl Fn(i32) -> i32 {
    // TODO: Retorna closure que transforma según la regla
    // ↓ Cambia esto por: |x| if x % 2 == 0 { x * 2 } else { x + 1 }
    |x| x
}

/// Procesa una lista aplicando una función a cada elemento
fn process_list<F>(list: &[i32], f: F) -> Vec<i32>
where
    F: Fn(i32) -> i32,
{
    list.iter().map(|&x| f(x)).collect()
}

// ============================================================
// EJERCICIO 4: Closure como predicado de filtro
// ============================================================
// Crea un closure que retorne true si el número es par
//
// TODO: Retorna un closure que filtre pares
// ============================================================

fn make_even_filter() -> impl Fn(&&i32) -> bool {
    // TODO: Retorna closure que retorne true si es par
    // ↓ Cambia esto por: |x| *x % 2 == 0
    |_x| true
}

// ============================================================
// EJERCICIO 5: Factory de closures
// ============================================================
// Crea una función que retorne un closure multiplicador
//
// El closure captura el factor y lo usa para multiplicar
// TODO: Usa 'move' para capturar el factor
// ============================================================

fn make_multiplier(factor: i32) -> impl Fn(i32) -> i32 {
    // TODO: Retorna closure que multiplique por 'factor'
    // Pista: Necesitas usar 'move'
    // ↓ Cambia esto por: move |x| x * factor
    let _ = factor;
    move |x| x
}

// ============================================================
// TESTS
// ============================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_doubler() {
        let dup = make_doubler();
        assert_eq!(dup(5), 10);
        assert_eq!(dup(0), 0);
        assert_eq!(dup(-3), -6);
    }

    #[test]
    fn test_adder() {
        let sum = make_adder();
        assert_eq!(sum(2, 3), 5);
        assert_eq!(sum(-1, 1), 0);
    }

    #[test]
    fn test_transformer() {
        let trans = make_transformer();
        assert_eq!(trans(2), 4);  // par * 2
        assert_eq!(trans(3), 4);  // impar + 1
        assert_eq!(trans(4), 8);  // par * 2
        assert_eq!(trans(5), 6);  // impar + 1
    }

    #[test]
    fn test_even_filter() {
        let filter = make_even_filter();
        assert!(filter(&&2));
        assert!(!filter(&&3));
        assert!(filter(&&0));
    }

    #[test]
    fn test_multiplier() {
        let times_3 = make_multiplier(3);
        let times_5 = make_multiplier(5);
        
        assert_eq!(times_3(4), 12);
        assert_eq!(times_5(4), 20);
    }
}
