# Proyecto: Biblioteca de Geometría Modular

## 🎯 Objetivo

Crear una biblioteca de geometría bien estructurada usando módulos, visibilidad apropiada y organización de archivos profesional.

## 📁 Estructura del Proyecto

```
project-geometry/
├── Cargo.toml
├── src/
│   ├── lib.rs              # Raíz de la biblioteca
│   ├── shapes.rs           # Declara submódulos de formas
│   ├── shapes/
│   │   ├── circle.rs
│   │   ├── rectangle.rs
│   │   └── triangle.rs
│   ├── calculations.rs         # Declara submódulos de cálculos
│   ├── calculations/
│   │   ├── area.rs
│   │   └── perimeter.rs
│   ├── format.rs          # Formateo y display
│   └── main.rs             # Demo de la biblioteca
└── tests/
    └── integration_test.rs
```

## 🚦 Cómo Empezar

El código inicial compila, pero las funciones pendientes contienen `todo!("pista")`: sustitúyelo por tu
código, función por función. `cargo test` te dice cuáles faltan.
`Circle` ya está resuelto como ejemplo; `Rectangle` y `Triangle` siguen el mismo patrón.

## 📋 Requisitos

### 1. Módulo `shapes`

Cada forma debe implementar:

```rust
pub trait Shape {
    fn name(&self) -> &str;
    fn is_valid(&self) -> bool;
}

pub struct Circle {
    pub radius: f64,
}

pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

pub struct Triangle {
    pub side_a: f64,
    pub side_b: f64,
    pub side_c: f64,
}
```

### 2. Módulo `calculations`

Funciones de cálculo separadas:

```rust
// calculations/area.rs
pub fn circle_area(circle: &Circle) -> f64;
pub fn rectangle_area(rect: &Rectangle) -> f64;
pub fn triangle_area(tri: &Triangle) -> f64;

// calculations/perimeter.rs
pub fn circle_perimeter(circle: &Circle) -> f64;
pub fn rectangle_perimeter(rect: &Rectangle) -> f64;
pub fn triangle_perimeter(tri: &Triangle) -> f64;
```

### 3. Módulo `format`

Formateo de salida:

```rust
pub fn format_result(name: &str, area: f64, perimeter: f64) -> String;
pub fn format_table(shapes: &[(&str, f64, f64)]) -> String;
```

### 4. Visibilidad

- `Shape` trait: público
- Structs de formas: públicos con campos públicos
- Funciones de cálculo: públicas
- Constantes internas (PI): `pub(crate)`
- Helpers de validación: privados

### 5. Re-exports en `lib.rs`

```rust
// lib.rs - API pública limpia
pub mod shapes;
pub mod calculations;
pub mod format;

// Re-exports para uso simplificado
pub use shapes::{Circle, Rectangle, Triangle, Shape};
pub use calculations::{area, perimeter};
```

## ✅ Tests Requeridos

### Tests Unitarios (en cada módulo)

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_circle_area() {
        let c = Circle { radius: 1.0 };
        let area = area::circle_area(&c);
        assert!((area - std::f64::consts::PI).abs() < 0.0001);
    }
}
```

### Tests de Integración

```rust
// tests/integration_test.rs
use project_geometry::*;

#[test]
fn test_full_library() {
    let circle = Circle { radius: 5.0 };
    let rect = Rectangle { width: 4.0, height: 3.0 };
    
    assert!(circle.is_valid());
    assert!(rect.is_valid());
    
    let area_c = calculations::area::circle_area(&circle);
    let area_r = calculations::area::rectangle_area(&rect);
    
    assert!(area_c > 0.0);
    assert_eq!(area_r, 12.0);
}
```

## 🎯 Criterios de Evaluación

| Criterio | Puntos |
|----------|--------|
| Estructura de archivos correcta | 25% |
| Visibilidad apropiada | 20% |
| Trait `Shape` implementado | 20% |
| Cálculos correctos | 20% |
| Tests completos | 15% |

## 💡 Pistas

1. Usa `std::f64::consts::PI` para cálculos con π
2. Para el área del triángulo, usa la fórmula de Herón
3. Valida que las dimensiones sean positivas en `is_valid()`
4. Un triángulo es válido si cumple la desigualdad triangular

## 📝 Entrega

1. El proyecto debe compilar sin warnings
2. `cargo test` debe pasar todos los tests
3. `cargo clippy` sin errores
4. `cargo doc` debe generar documentación válida
