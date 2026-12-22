# Práctica 03: Estructura de Archivos

## 🎯 Objetivo

Aprender a organizar código Rust en múltiples archivos y carpetas usando el estilo moderno (Rust 2018+).

## 📋 Estructura a Crear

```
src/
├── main.rs
├── products.rs         # Declara submódulos
├── products/
│   ├── inventory.rs
│   └── pricing.rs
├── sales.rs            # Declara submódulos
└── sales/
    ├── cart.rs
    └── invoice.rs
```

## 📋 Instrucciones

### Paso 1: Crear `products.rs`

```rust
// src/products.rs
pub mod inventory;
pub mod pricing;

// Re-exportar items importantes
pub use inventory::Product;
pub use pricing::calculate_final_price;
```

### Paso 2: Crear `products/inventory.rs`

```rust
// src/products/inventory.rs

#[derive(Debug, Clone)]
pub struct Product {
    pub id: u32,
    pub name: String,
    pub quantity: u32,
    base_price: f64,  // privado
}

impl Product {
    pub fn new(id: u32, name: &str, price: f64) -> Self {
        // TODO: Implementar
        todo!()
    }
    
    pub fn base_price(&self) -> f64 {
        self.base_price
    }
    
    pub fn add_stock(&mut self, quantity: u32) {
        // TODO: Implementar
        todo!()
    }
    
    pub fn reduce_stock(&mut self, quantity: u32) -> Result<(), &'static str> {
        // TODO: Verificar que hay suficiente stock
        todo!()
    }
}
```

### Paso 3: Crear `products/pricing.rs`

```rust
// src/products/pricing.rs
use super::inventory::Product;

pub const TAX: f64 = 0.21;

pub fn calculate_final_price(product: &Product, quantity: u32) -> f64 {
    // TODO: base_price * cantidad * (1 + IVA)
    todo!()
}

pub fn apply_discount(price: f64, percentage: f64) -> f64 {
    // TODO: Implementar
    todo!()
}
```

### Paso 4: Crear módulo `sales`

Crea la misma estructura para ventas con:

- `Cart`: lista de productos y cantidades
- `Factura`: genera resumen de compra

### Paso 5: Actualizar `main.rs`

```rust
// src/main.rs
mod products;
mod sales;

use products::Product;
use sales::cart::Cart;

fn main() {
    // Crear productos
    let laptop = Product::new(1, "Laptop", 999.99);
    let mouse = Product::new(2, "Mouse", 29.99);
    
    // Crear carrito y agregar productos
    let mut cart = Cart::new();
    cart.add(laptop.clone(), 1);
    cart.add(mouse.clone(), 2);
    
    // Mostrar resumen
    println!("{}", cart.summary());
}
```

## ✅ Tests

Los tests deben estar en cada archivo de módulo:

```rust
// En products/inventory.rs
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_product() {
        let p = Product::new(1, "Test", 100.0);
        assert_eq!(p.id, 1);
        assert_eq!(p.name, "Test");
        assert_eq!(p.base_price(), 100.0);
    }

    #[test]
    fn test_stock() {
        let mut p = Product::new(1, "Test", 100.0);
        p.add_stock(10);
        assert_eq!(p.quantity, 10);
        
        assert!(p.reduce_stock(5).is_ok());
        assert_eq!(p.quantity, 5);
        
        assert!(p.reduce_stock(10).is_err());
    }
}
```

## 🎯 Criterios de Evaluación

| Criterio | Puntos |
|----------|--------|
| Estructura de archivos correcta | 30% |
| Módulo productos funcional | 25% |
| Módulo ventas funcional | 25% |
| Tests en cada módulo | 20% |

## 💡 Pistas

1. El archivo `modulo.rs` declara los submódulos con `pub mod name;`
2. Los submódulos van en la carpeta `modulo/`
3. Usa `pub use` para re-exportar y simplificar imports
4. `super::` accede al módulo padre (útil entre submódulos)
5. Ejecuta `cargo build` frecuentemente para verificar la estructura
