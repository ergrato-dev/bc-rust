//! Soluciones - Práctica 01: Closures Básicos

fn main() {
    println!("=== Soluciones: Closures Básicos ===\n");

    // Ejercicio 1
    let double = make_doubler();
    println!("Duplicar 5: {}", double(5));

    // Ejercicio 2
    let result = apply_operation(10, 20, make_adder());
    println!("Suma: {}", result);

    // Ejercicio 3
    let numbers = vec![1, 2, 3, 4, 5];
    let processed = process_list(&numbers, make_transformer());
    println!("Procesados: {:?}", processed);

    // Ejercicio 4
    let filtered: Vec<i32> = numbers.iter()
        .filter(make_even_filter())
        .copied()
        .collect();
    println!("Pares: {:?}", filtered);

    // Ejercicio 5
    let multiplier = make_multiplier(3);
    println!("7 * 3 = {}", multiplier(7));;

    println!("\n✅ Todas las soluciones funcionan!");
}

// SOLUCIÓN Ejercicio 1
fn make_doubler() -> impl Fn(i32) -> i32 {
    |x| x * 2
}

// SOLUCIÓN Ejercicio 2
fn make_adder() -> impl Fn(i32, i32) -> i32 {
    |a, b| a + b
}

fn apply_operation<F>(a: i32, b: i32, op: F) -> i32
where
    F: Fn(i32, i32) -> i32,
{
    op(a, b)
}

// SOLUCIÓN Ejercicio 3
fn make_transformer() -> impl Fn(i32) -> i32 {
    |x| {
        if x % 2 == 0 {
            x * 2
        } else {
            x + 1
        }
    }
}

fn process_list<F>(list: &[i32], f: F) -> Vec<i32>
where
    F: Fn(i32) -> i32,
{
    list.iter().map(|&x| f(x)).collect()
}

// SOLUCIÓN Ejercicio 4
fn make_even_filter() -> impl Fn(&&i32) -> bool {
    |x| **x % 2 == 0
}

// SOLUCIÓN Ejercicio 5
fn make_multiplier(factor: i32) -> impl Fn(i32) -> i32 {
    move |x| x * factor
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_solutions() {
        // Test duplicador
        let dup = make_doubler();
        assert_eq!(dup(5), 10);

        // Test sumador
        let sum = make_adder();
        assert_eq!(sum(2, 3), 5);

        // Test transformador
        let trans = make_transformer();
        assert_eq!(trans(2), 4);
        assert_eq!(trans(3), 4);

        // Test filtro
        let filter = make_even_filter();
        assert!(filter(&&2));
        assert!(!filter(&&3));

        // Test multiplicador
        let times_3 = make_multiplier(3);
        assert_eq!(times_3(4), 12);
    }
}
