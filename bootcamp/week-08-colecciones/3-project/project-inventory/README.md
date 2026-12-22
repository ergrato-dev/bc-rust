# 📦 Proyecto: Sistema de Gestión de Inventario

## 🎯 Objetivo

Desarrollar un sistema completo de gestión de inventario que demuestre dominio de
las colecciones de Rust: `Vec<T>`, `String`, `HashMap<K, V>` e iteradores.

## 🚦 Cómo Empezar

El código inicial compila, pero las funciones pendientes contienen `todo!("pista")`: sustitúyelo por tu
código, función por función. `cargo test` te dice cuáles faltan.
Empieza por `product.rs` y `transaction.rs`, sigue con `inventory.rs` y termina en `reports.rs`
(`summary_report` y `transactions_report` ya están resueltos como ejemplo).

## 📋 Requisitos Funcionales

### 1. Gestión de Productos

- Crear, leer, actualizar y eliminar productos
- Cada producto tiene: ID, nombre, descripción, precio, categoría, stock
- Búsqueda por nombre (parcial) y por categoría

### 2. Gestión de Categorías

- Lista de categorías dinámicas
- Productos agrupados por categoría
- Estadísticas por categoría

### 3. Transacciones de Inventario

- Registrar entradas de stock
- Registrar salidas de stock  
- Historial de movimientos

### 4. Reportes

- Productos con stock bajo
- Valor total del inventario
- Top productos por valor
- Historial de movimientos

## 🏗️ Estructura del Proyecto

```
project-inventory/
├── src/
│   ├── main.rs          # Punto de entrada y demo
│   ├── lib.rs           # Re-exportaciones
│   ├── product.rs      # Struct Product
│   ├── inventory.rs    # Sistema de inventario
│   ├── transaction.rs   # Movimientos de stock
│   └── reports.rs      # Generación de reportes
├── Cargo.toml
└── README.md
```

## 📐 Modelo de Datos

```rust
struct Product {
    id: u32,
    name: String,
    description: String,
    price: f64,
    category: String,
    stock: u32,
}

enum TransactionType {
    Entry,
    Exit,
}

struct Transaction {
    product_id: u32,
    transaction_type: TransactionType,
    quantity: u32,
    date: String,
    note: Option<String>,
}
```

## 🚀 Ejecución

```bash
# Ejecutar demo
cargo run

# Ejecutar tests
cargo test

# Tests con output
cargo test -- --nocapture
```

## 📊 Rúbrica de Evaluación

| Criterio | Puntos | Descripción |
|----------|--------|-------------|
| Funcionalidad | 40 | CRUD completo, búsquedas, transacciones |
| Uso de colecciones | 30 | Vec, String, HashMap correctamente usados |
| Iteradores | 20 | Uso idiomático de map, filter, fold, etc. |
| Código limpio | 10 | Formateo, documentación, tests |

## 💡 Pistas

1. Usa `HashMap<u32, Product>` para acceso rápido por ID
2. Usa `HashMap<String, Vec<u32>>` para índice por categoría
3. Implementa `Display` para reportes legibles
4. Usa `Entry API` para operaciones de inventario

## 🎨 Extensiones Opcionales

- Exportar a formato CSV
- Importar desde CSV
- Sistema de alertas de stock
- Categorías jerárquicas
