# 🎨 Proyecto: Sistema de Formas Geométricas

## Descripción

Sistema polimórfico para trabajar con formas geométricas usando traits.

## Objetivos

- Definir traits para comportamiento geométrico
- Implementar traits para múltiples formas
- Usar traits derivables apropiadamente
- Implementar Display y Default
- Crear funciones genéricas con trait bounds

## Estructura del Proyecto

```
project-shapes/
├── Cargo.toml
├── src/
│   ├── main.rs
│   ├── lib.rs
│   ├── traits.rs      # Definición de traits
│   ├── shapes.rs      # Implementación de formas
│   └── canvas.rs      # Canvas para dibujar
└── README.md
```

## Cómo Empezar

El código inicial compila, pero las funciones pendientes contienen `todo!("pista")`: sustitúyelo por tu
código, función por función. `cargo test` te dice cuáles faltan.
`Circle` ya está resuelto como ejemplo: `Rectangle`, `Square` y `Triangle` siguen el mismo patrón.

## Traits

- `Shape`: área, perímetro, nombre
- `Drawable`: dibujar en ASCII
- `Transformable`: escalar
- `Positionable`: posición y desplazamiento
- `ComparableShape`: comparar áreas
- `Display`: formato legible
- `Default`: valores por defecto

## Formas

- `Circle` (ejemplo)
- `Rectangle`
- `Square`
- `Triangle`

## Ejecutar

```bash
cargo run --package project-shapes
```

## Tests

```bash
cargo test --package project-shapes
```

## Ejemplo de Uso

```rust
use project_shapes::*;

fn main() {
    let circle = Circle::new(5.0);
    let rectangle = Rectangle::new(10.0, 5.0);
    
    println!("Círculo: área = {:.2}", circle.area());
    println!("Rectángulo: perímetro = {:.2}", rectangle.perimeter());
    
    // Polimorfismo con trait bounds
    print_info(&circle);
    print_info(&rectangle);
}

fn print_info(shape: &impl Shape) {
    println!("{}: área={:.2}, perímetro={:.2}", 
        shape.name(), shape.area(), shape.perimeter());
}
```
