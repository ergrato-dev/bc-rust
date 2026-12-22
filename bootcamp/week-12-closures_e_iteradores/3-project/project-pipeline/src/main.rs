//! Proyecto: Pipeline de Procesamiento de Datos
//!
//! Implementa un sistema de pipeline configurable que procese datos
//! usando closures e iteradores. El pipeline debe ser:
//! - Configurable: añadir etapas dinámicamente
//! - Lazy: no procesar hasta que se consuma
//! - Composable: encadenar múltiples transformaciones

fn main() {
    println!("=== Proyecto: Pipeline de Procesamiento ===\n");

    // Demo 1: Pipeline de números
    demo_numbers();

    // Demo 2: Pipeline de strings
    demo_strings();

    // Demo 3: Pipeline con estadísticas
    demo_statistics();

    // Demo 4: Pipeline personalizado
    demo_custom_pipeline();

    println!("\n✅ Proyecto completado!");
}

// ============================================================
// PARTE 1: Pipeline Básico de Números (8 puntos)
// ============================================================

fn demo_numbers() {
    println!("--- Demo 1: Pipeline de Números ---");
    
    let numbers = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    
    // TODO: Implementa process_numbers
    // Debe: filtrar pares, multiplicar por 2, sumar 10
    let result = process_numbers(&numbers);
    
    println!("  Entrada: {:?}", numbers);
    println!("  Procesado (pares * 2 + 10): {:?}\n", result);
}

/// Procesa números: filtra pares, multiplica por 2, suma 10
fn process_numbers(numbers: &[i32]) -> Vec<i32> {
    // TODO: Implementa el pipeline
    // 1. Filtra números pares
    // 2. Multiplica cada uno por 2
    // 3. Suma 10 a cada resultado
    todo!("Implementa process_numbers")
}

// ============================================================
// PARTE 2: Pipeline de Strings (8 puntos)
// ============================================================

fn demo_strings() {
    println!("--- Demo 2: Pipeline de Strings ---");
    
    let texts = vec![
        "  HOLA  ",
        "mundo",
        "",
        "  RUST  ",
        "   ",
        "programación",
    ];
    
    // TODO: Implementa clean_texts
    let result = clean_texts(&texts);
    
    println!("  Entrada: {:?}", texts);
    println!("  Limpio: {:?}\n", result);
}

/// Limpia textos: trim, lowercase, filtra vacíos, ordena por longitud
fn clean_texts(texts: &[&str]) -> Vec<String> {
    // TODO: Implementa el pipeline
    // 1. Trim (quitar espacios)
    // 2. Filtrar strings vacíos
    // 3. Convertir a lowercase
    // 4. Ordenar por longitud (más cortos primero)
    todo!("Implementa clean_texts")
}

// ============================================================
// PARTE 3: Pipeline con Estadísticas (7 puntos)
// ============================================================

fn demo_statistics() {
    println!("--- Demo 3: Pipeline con Estadísticas ---");
    
    let data = vec![10, 25, 30, 45, 50, 15, 80, 35];
    
    // TODO: Implementa compute_statistics
    let stats = compute_statistics(&data);
    
    println!("  Datos: {:?}", data);
    println!("  Estadísticas: {:?}\n", stats);
}

#[derive(Debug, PartialEq)]
struct Statistics {
    count: usize,
    sum: i32,
    average: f64,
    min: i32,
    max: i32,
}

/// Calcula estadísticas usando iteradores
fn compute_statistics(data: &[i32]) -> Option<Statistics> {
    // TODO: Implementa usando iteradores
    // Retorna None si datos está vacío
    // Usa: count, sum, min, max
    // Para promedio: suma / cantidad
    todo!("Implementa compute_statistics")
}

// ============================================================
// PARTE 4: Pipeline Configurable (7 puntos)
// ============================================================

fn demo_custom_pipeline() {
    println!("--- Demo 4: Pipeline Configurable ---");
    
    // TODO: Implementa Pipeline
    let mut pipeline: Pipeline<i32> = Pipeline::new();
    
    // Añadir etapas
    pipeline
        .add_stage(Box::new(|x| x * 2))      // duplicar
        .add_stage(Box::new(|x| x + 1))      // sumar 1
        .add_stage(Box::new(|x| x * x));     // elevar al cuadrado
    
    let data = vec![1, 2, 3, 4, 5];
    let result = pipeline.execute(&data);
    
    println!("  Entrada: {:?}", data);
    println!("  Pipeline (x*2+1)²: {:?}\n", result);
}

/// Pipeline configurable con etapas dinámicas
struct Pipeline<T> {
    stages: Vec<Box<dyn Fn(T) -> T>>,
}

impl<T: Copy> Pipeline<T> {
    fn new() -> Self {
        // TODO: Implementa constructor
        todo!("Implementa Pipeline::new")
    }

    fn add_stage(&mut self, stage: Box<dyn Fn(T) -> T>) -> &mut Self {
        // TODO: Añade stage y retorna &mut self para encadenar
        todo!("Implementa add_stage")
    }

    fn execute(&self, data: &[T]) -> Vec<T> {
        // TODO: Aplica todas las etapas a cada elemento
        // Usa fold para aplicar cada stage secuencialmente
        todo!("Implementa execute")
    }
}

// ============================================================
// TESTS
// ============================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process_numbers() {
        // pares: 2,4,6,8,10 -> *2: 4,8,12,16,20 -> +10: 14,18,22,26,30
        let result = process_numbers(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
        assert_eq!(result, vec![14, 18, 22, 26, 30]);
    }

    #[test]
    fn test_clean_texts() {
        let texts = vec!["  ABC  ", "xy", "", "  Z  "];
        let result = clean_texts(&texts);
        // Ordenados por longitud: z(1), xy(2), abc(3)
        assert_eq!(result, vec!["z", "xy", "abc"]);
    }

    #[test]
    fn test_statistics() {
        let stats = compute_statistics(&[10, 20, 30]).unwrap();
        assert_eq!(stats.count, 3);
        assert_eq!(stats.sum, 60);
        assert_eq!(stats.average, 20.0);
        assert_eq!(stats.min, 10);
        assert_eq!(stats.max, 30);
    }

    #[test]
    fn test_statistics_empty() {
        assert!(compute_statistics(&[]).is_none());
    }

    #[test]
    fn test_pipeline() {
        let mut pipeline: Pipeline<i32> = Pipeline::new();
        pipeline
            .add_stage(Box::new(|x| x + 1))
            .add_stage(Box::new(|x| x * 2));
        
        // (1+1)*2=4, (2+1)*2=6, (3+1)*2=8
        assert_eq!(pipeline.execute(&[1, 2, 3]), vec![4, 6, 8]);
    }
}
