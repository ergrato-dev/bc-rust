//! Soluciones - Práctica 03: Fn Traits

fn main() {
    println!("=== Soluciones: Fn Traits ===\n");

    // Ejercicio 1
    let x = 10;
    let add = |y| x + y;
    let result = apply_fn(5, add);
    println!("Ejercicio 1 - Fn: {}", result);

    // Ejercicio 2
    let mut counter = 0;
    let mut increment = || {
        counter += 1;
        counter
    };
    let results = apply_fn_mut_times(&mut increment, 3);
    println!("Ejercicio 2 - FnMut: {:?}", results);

    // Ejercicio 3
    let data = vec![1, 2, 3, 4, 5];
    let consume = move || data.iter().sum();
    let total = apply_fn_once(consume);
    println!("Ejercicio 3 - FnOnce: {}", total);

    // Ejercicio 4
    let nums = vec![1, 2, 3, 4, 5];
    let evens = filter_items(&nums, |x| x % 2 == 0);
    println!("Ejercicio 4 - Filtrar pares: {:?}", evens);

    // Ejercicio 5
    let mult = make_boxed_multiplier(5);
    println!("Ejercicio 5 - Box<dyn Fn>: 3*5={}", mult(3));

    println!("\n✅ Todas las soluciones funcionan!");
}

// SOLUCIÓN Ejercicio 1
fn apply_fn<F>(value: i32, f: F) -> i32
where
    F: Fn(i32) -> i32,
{
    f(value)
}

// SOLUCIÓN Ejercicio 2
fn apply_fn_mut_times<F>(f: &mut F, times: usize) -> Vec<i32>
where
    F: FnMut() -> i32,
{
    let mut results = Vec::with_capacity(times);
    for _ in 0..times {
        results.push(f());
    }
    results
}

// SOLUCIÓN Ejercicio 3
fn apply_fn_once<F>(f: F) -> i32
where
    F: FnOnce() -> i32,
{
    f()
}

// SOLUCIÓN Ejercicio 4
fn filter_items<F>(list: &[i32], predicate: F) -> Vec<i32>
where
    F: Fn(&i32) -> bool,
{
    list.iter().filter(|x| predicate(x)).copied().collect()
}

// SOLUCIÓN Ejercicio 5
fn make_boxed_multiplier(factor: i32) -> Box<dyn Fn(i32) -> i32> {
    Box::new(move |x| x * factor)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_solutions() {
        // Test Fn
        assert_eq!(apply_fn(5, |x| x * 2), 10);

        // Test FnMut
        let mut n = 0;
        let mut generator = || { n += 1; n };
        assert_eq!(apply_fn_mut_times(&mut generator, 3), vec![1, 2, 3]);

        // Test FnOnce
        let v = vec![1, 2, 3];
        assert_eq!(apply_fn_once(move || v.iter().sum()), 6);

        // Test filtrar
        assert_eq!(filter_items(&[1, 2, 3, 4], |x| x % 2 == 0), vec![2, 4]);

        // Test Box<dyn Fn>
        let m = make_boxed_multiplier(3);
        assert_eq!(m(4), 12);
    }
}
