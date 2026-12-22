# Proyecto: Pipeline de Procesamiento de Datos

## 🎯 Descripción

Implementa un sistema de **pipeline configurable** que procese datos usando closures e iteradores. El proyecto integra todos los conceptos de la semana:

- **Closures** para definir transformaciones
- **Fn traits** para aceptar diferentes tipos de closures
- **Iteradores** para procesamiento lazy y encadenado
- **Box<dyn Fn>** para almacenar closures dinámicamente

## 📋 Requisitos

### Parte 1: Pipeline de Números (8 puntos)

Implementa `process_numbers` que:
1. Filtre números pares
2. Multiplique cada uno por 2
3. Sume 10 a cada resultado

```rust
fn process_numbers(numbers: &[i32]) -> Vec<i32> {
    numbers.iter()
        .filter(...)
        .map(...)
        .map(...)
        .collect()
}
```

### Parte 2: Pipeline de Strings (8 puntos)

Implementa `clean_texts` que:
1. Aplique `trim()` a cada string
2. Filtre strings vacíos
3. Convierta a minúsculas
4. Ordene por longitud

```rust
fn clean_texts(texts: &[&str]) -> Vec<String>
```

### Parte 3: Estadísticas (7 puntos)

Implementa `compute_statistics` usando iteradores:

```rust
struct Statistics {
    count: usize,
    sum: i32,
    average: f64,
    min: i32,
    max: i32,
}

fn compute_statistics(data: &[i32]) -> Option<Statistics>
```

### Parte 4: Pipeline Configurable (7 puntos)

Implementa una estructura `Pipeline<T>` que:
- Almacene etapas como `Vec<Box<dyn Fn(T) -> T>>`
- Permita añadir etapas con `add_stage`
- Ejecute el pipeline con `execute`

```rust
struct Pipeline<T> {
    stages: Vec<Box<dyn Fn(T) -> T>>,
}

impl<T: Copy> Pipeline<T> {
    fn new() -> Self { ... }
    fn add_stage(&mut self, stage: Box<dyn Fn(T) -> T>) -> &mut Self { ... }
    fn execute(&self, data: &[T]) -> Vec<T> { ... }
}
```

## 💡 Conceptos Aplicados

| Concepto | Uso en el Proyecto |
|----------|-------------------|
| Closures | Definir transformaciones inline |
| `Fn` trait | Closures que solo leen |
| `Box<dyn Fn>` | Almacenar closures en Vec |
| `map` | Transformar elementos |
| `filter` | Filtrar elementos |
| `fold` | Aplicar etapas secuencialmente |
| `collect` | Materializar resultados |

## 🧪 Tests

```bash
cargo test
```

## ✅ Criterios de Evaluación

| Parte | Puntos | Criterio |
|-------|--------|----------|
| Números | 8 | Pipeline funcional con filter+map |
| Strings | 8 | Limpieza y ordenamiento correcto |
| Stats | 7 | Cálculos correctos, manejo de vacío |
| Pipeline | 7 | Estructura genérica y configurable |
| **Total** | **30** | |

## 📚 Recursos

- [Iterator in std::iter](https://doc.rust-lang.org/std/iter/trait.Iterator.html)
- [Fn traits](https://doc.rust-lang.org/book/ch13-01-closures.html)
