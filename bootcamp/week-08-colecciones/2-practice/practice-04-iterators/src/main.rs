//! # Práctica 04: Iteradores
//!
//! Ejercicios para dominar iteradores en Rust.

use std::collections::HashMap;

fn main() {
    println!("=== Práctica 04: Iteradores ===\n");

    // Ejercicio 1: Tipos de iteradores
    demo_iterator_types();

    // Ejercicio 2: Adaptadores
    demo_adapters();

    // Ejercicio 3: Consumidores
    demo_consumers();

    // Ejercicio 4: Procesador de datos
    demo_processor();
}

// ============================================================================
// EJERCICIO 1: Tipos de Iteradores
// ============================================================================

/// Suma elementos usando iter() - préstamo inmutable
fn sum_elements(numbers: &[i32]) -> i32 {
    numbers.iter().sum()
}

/// Duplica elementos in-place usando iter_mut() - préstamo mutable
fn double_elements(numbers: &mut [i32]) {
    todo!("iter_mut() y *num")
}

/// Convierte a mayúsculas consumiendo el vector - into_iter()
fn to_uppercase_vec(words: Vec<String>) -> Vec<String> {
    todo!("into_iter() y map()")
}

/// Filtra y transforma sin consumir el original
fn filter_positives(numbers: &[i32]) -> Vec<i32> {
    todo!("filter() y copied()")
}

/// Encuentra el máximo sin consumir
fn find_maximum(numbers: &[i32]) -> Option<i32> {
    todo!("max()")
}

fn demo_iterator_types() {
    println!("--- Ejercicio 1: Tipos de Iteradores ---");

    // iter() - préstamo inmutable
    let numbers = vec![1, 2, 3, 4, 5];
    let total = sum_elements(&numbers);
    println!("Suma de {:?}: {}", numbers, total);

    // iter_mut() - préstamo mutable
    let mut nums = vec![1, 2, 3];
    println!("Antes de duplicar: {:?}", nums);
    double_elements(&mut nums);
    println!("Después de duplicar: {:?}", nums);

    // into_iter() - consume el vector
    let words = vec!["hola".to_string(), "mundo".to_string()];
    let uppercase = to_uppercase_vec(words);
    // palabras ya no es accesible aquí
    println!("En mayúsculas: {:?}", uppercase);

    // Filtrar positivos
    let mixed = vec![-2, -1, 0, 1, 2, 3];
    let positives = filter_positives(&mixed);
    println!("Positivos de {:?}: {:?}", mixed, positives);

    // Máximo
    let values = vec![42, 17, 93, 5, 68];
    if let Some(max) = find_maximum(&values) {
        println!("Máximo de {:?}: {}", values, max);
    }

    println!();
}

// ============================================================================
// EJERCICIO 2: Adaptadores
// ============================================================================

/// Aplica una función a cada elemento
fn map_squares(numbers: &[i32]) -> Vec<i32> {
    numbers.iter().map(|n| n * n).collect()
}

/// Filtra elementos que cumplen un predicado
fn filter_evens(numbers: &[i32]) -> Vec<i32> {
    todo!("filter() con n % 2 == 0")
}

/// Combina filter y map
fn squares_of_evens(numbers: &[i32]) -> Vec<i32> {
    todo!("filter() y map()")
}

/// Usa enumerate para obtener índices
fn with_indices(elements: &[&str]) -> Vec<(usize, String)> {
    todo!("enumerate()")
}

/// Combina dos iteradores con zip
fn combine_pairs(first: &[i32], second: &[i32]) -> Vec<(i32, i32)> {
    todo!("zip()")
}

/// Aplana estructuras anidadas con flat_map
fn flatten_nested(nested: &[Vec<i32>]) -> Vec<i32> {
    todo!("flat_map()")
}

/// Toma los primeros n elementos
fn first_n(elements: &[i32], n: usize) -> Vec<i32> {
    todo!("take()")
}

/// Salta los primeros n elementos
fn skip_first_n(elements: &[i32], n: usize) -> Vec<i32> {
    todo!("skip()")
}

/// Toma mientras se cumple la condición
fn take_while_positive(elements: &[i32]) -> Vec<i32> {
    todo!("take_while()")
}

/// Cadena de operaciones
fn complete_pipeline(numbers: &[i32]) -> Vec<i32> {
    todo!("Positivos, duplicados, menores que 20 y solo los 3 primeros")
}

fn demo_adapters() {
    println!("--- Ejercicio 2: Adaptadores ---");

    let numbers = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

    // Map
    println!("Cuadrados: {:?}", map_squares(&numbers));

    // Filter
    println!("Pares: {:?}", filter_evens(&numbers));

    // Filter + Map
    println!("Cuadrados de pares: {:?}", squares_of_evens(&numbers));

    // Enumerate
    let fruits = vec!["manzana", "pera", "naranja"];
    println!("Con índices: {:?}", with_indices(&fruits));

    // Zip
    let a = vec![1, 2, 3];
    let b = vec![10, 20, 30];
    println!("Combinados: {:?}", combine_pairs(&a, &b));

    // Flat map
    let nested = vec![vec![1, 2], vec![3, 4, 5], vec![6]];
    println!("Aplanado: {:?}", flatten_nested(&nested));

    // Take y Skip
    println!("Primeros 3: {:?}", first_n(&numbers, 3));
    println!("Sin primeros 3: {:?}", skip_first_n(&numbers, 3));

    // Take while
    let mixed = vec![5, 3, 8, -1, 4, 6];
    println!("Mientras positivo: {:?}", take_while_positive(&mixed));

    // Pipeline completo
    println!("Pipeline completo: {:?}", complete_pipeline(&numbers));

    println!();
}

// ============================================================================
// EJERCICIO 3: Consumidores
// ============================================================================

/// Recolecta en un vector
fn to_vector(iter: impl Iterator<Item = i32>) -> Vec<i32> {
    iter.collect()
}

/// Recolecta en un HashMap
fn to_hashmap(pairs: impl Iterator<Item = (String, i32)>) -> HashMap<String, i32> {
    todo!("collect() sirve para varias colecciones")
}

/// Suma con fold
fn sum_with_fold(numbers: &[i32]) -> i32 {
    numbers.iter().fold(0, |acc, &n| acc + n)
}

/// Producto con fold
fn product_with_fold(numbers: &[i32]) -> i32 {
    todo!("Ver sum_with_fold(): ¿qué valor inicial necesita un producto?")
}

/// Concatena strings con fold
fn join_with_separator(words: &[&str], separator: &str) -> String {
    todo!("fold() con un String; enumerate() para no poner el separador al inicio")
}

/// Reduce para encontrar el máximo
fn maximum_with_reduce(numbers: &[i32]) -> Option<i32> {
    todo!("reduce() devuelve None si no hay elementos")
}

/// Encuentra el primer elemento que cumple
fn first_even(numbers: &[i32]) -> Option<i32> {
    todo!("find()")
}

/// Encuentra la posición del primer elemento que cumple
fn position_greater_than(numbers: &[i32], threshold: i32) -> Option<usize> {
    todo!("position()")
}

/// Verifica si algún elemento cumple
fn any_negative(numbers: &[i32]) -> bool {
    todo!("any()")
}

/// Verifica si todos los elementos cumplen
fn all_positive(numbers: &[i32]) -> bool {
    todo!("all()")
}

/// Cuenta elementos que cumplen
fn count_evens(numbers: &[i32]) -> usize {
    todo!("filter() y count()")
}

/// Particiona en dos grupos
fn partition_by_parity(numbers: &[i32]) -> (Vec<i32>, Vec<i32>) {
    todo!("partition()")
}

fn demo_consumers() {
    println!("--- Ejercicio 3: Consumidores ---");

    let numbers = vec![1, 2, 3, 4, 5];

    // Collect a vector
    let squares: Vec<i32> = to_vector(numbers.iter().map(|n| n * n));
    println!("Cuadrados: {:?}", squares);

    // Collect a HashMap
    let evens = vec![
        ("uno".to_string(), 1),
        ("dos".to_string(), 2),
    ];
    let map = to_hashmap(evens.into_iter());
    println!("HashMap: {:?}", map);

    // Fold
    println!("Suma con fold: {}", sum_with_fold(&numbers));
    println!("Producto con fold: {}", product_with_fold(&numbers));

    // Concatenar
    let words = vec!["Rust", "es", "genial"];
    println!("Concatenado: {}", join_with_separator(&words, " "));

    // Reduce
    let vals = vec![5, 2, 9, 1, 7];
    if let Some(max) = maximum_with_reduce(&vals) {
        println!("Máximo con reduce: {}", max);
    }

    // Find
    if let Some(par) = first_even(&numbers) {
        println!("Primer par: {}", par);
    }

    // Position
    if let Some(pos) = position_greater_than(&numbers, 3) {
        println!("Posición del primer > 3: {}", pos);
    }

    // Any y All
    let mixed = vec![1, -2, 3, -4];
    let positives = vec![1, 2, 3, 4];
    println!("Mixtos tiene negativos: {}", any_negative(&mixed));
    println!("Positivos todos > 0: {}", all_positive(&positives));

    // Count
    println!("Cantidad de pares en {:?}: {}", numbers, count_evens(&numbers));

    // Partition
    let (evens, odds) = partition_by_parity(&numbers);
    println!("Pares: {:?}, Impares: {:?}", evens, odds);

    println!();
}

// ============================================================================
// EJERCICIO 4: Procesador de Datos
// ============================================================================

#[derive(Debug, Clone)]
struct Product {
    id: u32,
    name: String,
    price: f64,
    category: String,
    stock: u32,
}

impl Product {
    fn new(id: u32, name: &str, price: f64, category: &str, stock: u32) -> Self {
        Self {
            id,
            name: name.to_string(),
            price,
            category: category.to_string(),
            stock,
        }
    }

    fn inventory_value(&self) -> f64 {
        todo!("price * stock")
    }
}

struct Inventory {
    products: Vec<Product>,
}

impl Inventory {
    fn new(products: Vec<Product>) -> Self {
        Self { products }
    }

    /// Filtra productos por categoría
    fn by_category(&self, category: &str) -> Vec<&Product> {
        todo!("filter() por categoría")
    }

    /// Productos con stock bajo
    fn low_stock(&self, threshold: u32) -> Vec<&Product> {
        todo!("stock menor que threshold")
    }

    /// Valor total del inventario
    fn total_value(&self) -> f64 {
        todo!("Suma los inventory_value()")
    }

    /// Producto más caro
    fn most_expensive(&self) -> Option<&Product> {
        todo!("max_by() con total_cmp()")
    }

    /// Producto más barato
    fn cheapest(&self) -> Option<&Product> {
        todo!("min_by() con total_cmp()")
    }

    /// Precio promedio
    fn average_price(&self) -> f64 {
        todo!("0.0 si no hay productos")
    }

    /// Nombres de productos ordenados por precio
    fn names_by_price(&self) -> Vec<String> {
        todo!("Ordena las referencias y luego extrae los nombres")
    }

    /// Agrupa productos por categoría
    fn group_by_category(&self) -> HashMap<String, Vec<&Product>> {
        todo!("entry() y or_default()")
    }

    /// Valor total por categoría
    fn value_by_category(&self) -> HashMap<String, f64> {
        todo!("Reutiliza group_by_category()")
    }

    /// Busca productos por nombre (contiene)
    fn search(&self, text: &str) -> Vec<&Product> {
        todo!("contains() en minúsculas")
    }

    /// Aplicar descuento a una categoría
    fn apply_discount(&mut self, category: &str, percentage: f64) {
        todo!("iter_mut(), filter() y for_each()")
    }

    /// Estadísticas por categoría
    fn statistics(&self) -> Vec<(String, usize, f64, f64)> {
        todo!("Por categoría: (nombre, cantidad, precio promedio, valor total)")
    }

    /// Genera reporte de inventario
    fn report(&self) -> String {
        let mut result = String::from("=== REPORTE DE INVENTARIO ===\n\n");

        result.push_str(&format!(
            "Total productos: {}\n",
            self.products.len()
        ));
        result.push_str(&format!(
            "Valor total: ${:.2}\n",
            self.total_value()
        ));
        result.push_str(&format!(
            "Precio promedio: ${:.2}\n\n",
            self.average_price()
        ));

        if let Some(expensive) = self.most_expensive() {
            result.push_str(&format!(
                "Más caro: {} (${:.2})\n",
                expensive.name, expensive.price
            ));
        }

        if let Some(cheap) = self.cheapest() {
            result.push_str(&format!(
                "Más barato: {} (${:.2})\n\n",
                cheap.name, cheap.price
            ));
        }

        result.push_str("Por categoría:\n");
        for (cat, quantity, avg, value) in self.statistics() {
            result.push_str(&format!(
                "  - {}: {} productos, precio prom: ${:.2}, valor: ${:.2}\n",
                cat, quantity, avg, value
            ));
        }

        let low_stock_items: Vec<_> = self.low_stock(5).iter().map(|p| &p.name).collect();
        if !low_stock_items.is_empty() {
            result.push_str(&format!("\n⚠️ Stock bajo: {:?}\n", low_stock_items));
        }

        result
    }
}

fn demo_processor() {
    println!("--- Ejercicio 4: Procesador de Datos ---");

    let mut inventory = Inventory::new(vec![
        Product::new(1, "Laptop", 999.99, "Electrónica", 10),
        Product::new(2, "Mouse", 29.99, "Electrónica", 50),
        Product::new(3, "Teclado", 79.99, "Electrónica", 3),
        Product::new(4, "Silla", 199.99, "Muebles", 15),
        Product::new(5, "Escritorio", 299.99, "Muebles", 8),
        Product::new(6, "Lámpara", 49.99, "Muebles", 2),
        Product::new(7, "Cuaderno", 5.99, "Oficina", 100),
        Product::new(8, "Bolígrafo", 1.99, "Oficina", 200),
    ]);

    // Por categoría
    println!("Electrónica:");
    for p in inventory.by_category("Electrónica") {
        println!("  - {} (${:.2})", p.name, p.price);
    }

    // Stock bajo
    println!("\nStock bajo (<5):");
    for p in inventory.low_stock(5) {
        println!("  - {}: {} unidades", p.name, p.stock);
    }

    // Búsqueda
    println!("\nBuscar 'la':");
    for p in inventory.search("la") {
        println!("  - {}", p.name);
    }

    // Aplicar descuento
    println!("\nAplicando 10% descuento a Muebles...");
    inventory.apply_discount("Muebles", 10.0);

    // Reporte completo
    println!("\n{}", inventory.report());
}

// ============================================================================
// TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    // Tests Ejercicio 1
    #[test]
    fn test_sum_elements() {
        assert_eq!(sum_elements(&[1, 2, 3, 4, 5]), 15);
        assert_eq!(sum_elements(&[]), 0);
    }

    #[test]
    fn test_double_elements() {
        let mut nums = vec![1, 2, 3];
        double_elements(&mut nums);
        assert_eq!(nums, vec![2, 4, 6]);
    }

    #[test]
    fn test_to_uppercase() {
        let words = vec!["hola".to_string(), "mundo".to_string()];
        assert_eq!(to_uppercase_vec(words), vec!["HOLA", "MUNDO"]);
    }

    #[test]
    fn test_filter_positives() {
        assert_eq!(filter_positives(&[-2, -1, 0, 1, 2]), vec![1, 2]);
    }

    #[test]
    fn test_find_max() {
        assert_eq!(find_maximum(&[3, 1, 4, 1, 5]), Some(5));
        assert_eq!(find_maximum(&[]), None);
    }

    // Tests Ejercicio 2
    #[test]
    fn test_map_squares() {
        assert_eq!(map_squares(&[1, 2, 3]), vec![1, 4, 9]);
    }

    #[test]
    fn test_filter_evens() {
        assert_eq!(filter_evens(&[1, 2, 3, 4, 5]), vec![2, 4]);
    }

    #[test]
    fn test_squares_of_evens() {
        assert_eq!(squares_of_evens(&[1, 2, 3, 4]), vec![4, 16]);
    }

    #[test]
    fn test_combine_pairs() {
        assert_eq!(
            combine_pairs(&[1, 2], &[10, 20]),
            vec![(1, 10), (2, 20)]
        );
    }

    #[test]
    fn test_flatten() {
        let nested = vec![vec![1, 2], vec![3, 4]];
        assert_eq!(flatten_nested(&nested), vec![1, 2, 3, 4]);
    }

    #[test]
    fn test_first_n() {
        assert_eq!(first_n(&[1, 2, 3, 4, 5], 3), vec![1, 2, 3]);
    }

    #[test]
    fn test_skip_first_n() {
        assert_eq!(skip_first_n(&[1, 2, 3, 4, 5], 2), vec![3, 4, 5]);
    }

    #[test]
    fn test_take_while_positive() {
        assert_eq!(take_while_positive(&[3, 2, -1, 4]), vec![3, 2]);
    }

    // Tests Ejercicio 3
    #[test]
    fn test_sum_with_fold() {
        assert_eq!(sum_with_fold(&[1, 2, 3, 4]), 10);
    }

    #[test]
    fn test_product_with_fold() {
        assert_eq!(product_with_fold(&[1, 2, 3, 4]), 24);
    }

    #[test]
    fn test_join_with_separator() {
        assert_eq!(
            join_with_separator(&["a", "b", "c"], "-"),
            "a-b-c"
        );
    }

    #[test]
    fn test_maximum_with_reduce() {
        assert_eq!(maximum_with_reduce(&[3, 7, 2, 9, 1]), Some(9));
        assert_eq!(maximum_with_reduce(&[]), None);
    }

    #[test]
    fn test_first_even() {
        assert_eq!(first_even(&[1, 3, 4, 5]), Some(4));
        assert_eq!(first_even(&[1, 3, 5]), None);
    }

    #[test]
    fn test_position_greater_than() {
        assert_eq!(position_greater_than(&[1, 2, 5, 3], 4), Some(2));
        assert_eq!(position_greater_than(&[1, 2, 3], 10), None);
    }

    #[test]
    fn test_any_negative() {
        assert!(any_negative(&[1, -2, 3]));
        assert!(!any_negative(&[1, 2, 3]));
    }

    #[test]
    fn test_all_positive() {
        assert!(all_positive(&[1, 2, 3]));
        assert!(!all_positive(&[1, -2, 3]));
    }

    #[test]
    fn test_count_evens() {
        assert_eq!(count_evens(&[1, 2, 3, 4, 5, 6]), 3);
    }

    #[test]
    fn test_partition_by_parity() {
        let (evens, odds) = partition_by_parity(&[1, 2, 3, 4]);
        assert_eq!(evens, vec![2, 4]);
        assert_eq!(odds, vec![1, 3]);
    }

    // Tests Ejercicio 4
    #[test]
    fn test_product_inventory_value() {
        let p = Product::new(1, "Test", 10.0, "Cat", 5);
        assert_eq!(p.inventory_value(), 50.0);
    }

    #[test]
    fn test_inventory_by_category() {
        let inv = Inventory::new(vec![
            Product::new(1, "A", 10.0, "X", 1),
            Product::new(2, "B", 20.0, "Y", 1),
            Product::new(3, "C", 30.0, "X", 1),
        ]);
        assert_eq!(inv.by_category("X").len(), 2);
    }

    #[test]
    fn test_inventory_low_stock() {
        let inv = Inventory::new(vec![
            Product::new(1, "A", 10.0, "X", 2),
            Product::new(2, "B", 20.0, "X", 10),
        ]);
        assert_eq!(inv.low_stock(5).len(), 1);
    }

    #[test]
    fn test_inventory_total_value() {
        let inv = Inventory::new(vec![
            Product::new(1, "A", 10.0, "X", 2),  // 20
            Product::new(2, "B", 20.0, "X", 3),  // 60
        ]);
        assert_eq!(inv.total_value(), 80.0);
    }

    #[test]
    fn test_inventory_most_expensive() {
        let inv = Inventory::new(vec![
            Product::new(1, "A", 10.0, "X", 1),
            Product::new(2, "B", 50.0, "X", 1),
        ]);
        assert_eq!(inv.most_expensive().unwrap().name, "B");
    }

    #[test]
    fn test_inventory_search() {
        let inv = Inventory::new(vec![
            Product::new(1, "Laptop", 10.0, "X", 1),
            Product::new(2, "Lampara", 20.0, "X", 1),
        ]);
        assert_eq!(inv.search("la").len(), 2);
    }

    #[test]
    fn test_inventory_apply_discount() {
        let mut inv = Inventory::new(vec![
            Product::new(1, "A", 100.0, "X", 1),
            Product::new(2, "B", 200.0, "Y", 1),
        ]);
        inv.apply_discount("X", 10.0);
        assert_eq!(inv.products[0].price, 90.0);
        assert_eq!(inv.products[1].price, 200.0);
    }

    #[test]
    fn test_with_indices() {
        assert_eq!(with_indices(&["a", "b"]), vec![(0, "a".to_string()), (1, "b".to_string())]);
    }

    #[test]
    fn test_complete_pipeline() {
        assert_eq!(complete_pipeline(&[-1, 4, 30, 5, 6, 7]), vec![8, 10, 12]);
    }

    #[test]
    fn test_collect_targets() {
        assert_eq!(to_vector(1..=3), vec![1, 2, 3]);
        assert_eq!(to_hashmap([("a".to_string(), 1)].into_iter())["a"], 1);
    }

    #[test]
    fn test_inventory_prices_and_categories() {
        let inv = Inventory::new(vec![
            Product::new(1, "Caro", 30.0, "X", 1),
            Product::new(2, "Barato", 10.0, "X", 2),
        ]);
        assert_eq!(inv.cheapest().unwrap().name, "Barato");
        assert_eq!(inv.average_price(), 20.0);
        assert_eq!(Inventory::new(vec![]).average_price(), 0.0);
        assert_eq!(inv.names_by_price(), vec!["Barato", "Caro"]);
        assert_eq!(inv.group_by_category()["X"].len(), 2);
        assert_eq!(inv.value_by_category()["X"], 50.0);
        assert_eq!(inv.statistics(), vec![("X".to_string(), 2, 20.0, 50.0)]);
    }
}
