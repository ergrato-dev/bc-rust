# Práctica 01: Módulos Básicos

## 🎯 Objetivo

Aprender a crear y organizar módulos en Rust, entender la declaración `mod` y la navegación con paths.

## 📋 Instrucciones

El código inicial compila, pero las funciones pendientes contienen `todo!("pista")`: sustitúyelo por tu
código, función por función. `cargo test` te dice cuáles faltan.

### Ejercicio 1: Módulos Inline

Completa los módulos inline de una calculadora básica:

```rust
// Módulo 'operations' con funciones:
// - add(a: i32, b: i32) -> i32   (ya resuelta, como ejemplo)
// - subtract(a: i32, b: i32) -> i32

// Submódulo 'advanced' dentro de 'operations' con:
// - multiply(a: i32, b: i32) -> i32
// - divide(a: i32, b: i32) -> Option<i32>

fn main() {
    // Usa paths absolutos para llamar las funciones
    let sum = crate::operations::add(10, 5);
    let product = crate::operations::advanced::multiply(3, 4);
    
    println!("Suma: {}", sum);
    println!("Producto: {}", product);
}
```

### Ejercicio 2: Navegación con super y self

Implementa módulos que usen `super` y `self`:

```rust
mod library {
    pub const NAME: &str = "Rust Library";
    
    pub mod books {
        pub fn full_title(title: &str) -> String {
            // TODO: Usar super:: para acceder a NAME
            // Retornar: "NAME: title"
            todo!()
        }
        
        mod internal {
            pub fn process(title: &str) -> String {
                // TODO: Usar super:: para llamar a full_title
                todo!()
            }
        }
        
        pub fn process_public(title: &str) -> String {
            // TODO: Usar self:: para llamar a internal::process
            todo!()
        }
    }
}
```

### Ejercicio 3: Árbol de Módulos

Completa esta estructura de módulos (`Car` es el ejemplo ya resuelto):

```
crate
├── vehicles
│   ├── ground
│   │   ├── car (struct Car)
│   │   └── motorcycle (struct Motorcycle)
│   └── aerial
│       └── airplane (struct Airplane)
└── main
```

Cada struct debe tener:
- Un campo `brand: String`
- Un método `describe() -> String`

## ✅ Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_operations() {
        assert_eq!(operations::add(5, 3), 8);
        assert_eq!(operations::subtract(10, 4), 6);
    }

    #[test]
    fn test_advanced_operations() {
        assert_eq!(operations::advanced::multiply(6, 7), 42);
        assert_eq!(operations::advanced::divide(10, 2), Some(5));
        assert_eq!(operations::advanced::divide(10, 0), None);
    }

    #[test]
    fn test_library() {
        let title = library::books::full_title("El Quijote");
        assert!(title.contains("Rust Library"));
        assert!(title.contains("El Quijote"));
    }

    #[test]
    fn test_vehicles() {
        let car = vehicles::ground::car::Car::new("Toyota");
        assert!(car.describe().contains("Toyota"));
        
        let airplane = vehicles::aerial::airplane::Airplane::new("Boeing");
        assert!(airplane.describe().contains("Boeing"));
    }
}
```

## 🎯 Criterios de Evaluación

| Criterio | Puntos |
|----------|--------|
| Módulos inline correctos | 25% |
| Uso correcto de super/self | 25% |
| Árbol de módulos completo | 30% |
| Tests pasan | 20% |

## 💡 Pistas

1. Los módulos se declaran con `mod name { ... }`
2. `crate::` siempre apunta a la raíz del crate
3. `super::` sube un nivel en el árbol de módulos
4. `self::` es opcional pero hace explícito el módulo actual
5. Todo es privado por defecto - usa `pub` para hacer visible
