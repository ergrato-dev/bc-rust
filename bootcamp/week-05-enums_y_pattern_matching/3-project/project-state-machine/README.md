# 🎰 Proyecto: Máquina de Estados

## 📋 Descripción

Implementarás una **máquina de estados** para un sistema de pedidos de una tienda online, aplicando todos los conceptos de enums y pattern matching de esta semana.

## 🎯 Objetivos de Aprendizaje

- Modelar estados con enums
- Transiciones con pattern matching
- Manejar datos asociados a cada estado
- Usar Option y Result para operaciones
- Aplicar if let y guards

## 📦 El Sistema de Pedidos

Un pedido puede estar en los siguientes estados:

```
Created → Paid → Shipped → Delivered
   ↓         ↓                    ↓
Cancelled Cancelled            Returned
```

## 🚦 Cómo Empezar

El código inicial compila, pero las funciones pendientes contienen `todo!("pista")`: sustitúyelo por tu
código, función por función. `cargo test` te dice cuáles faltan.

## 🔧 Requisitos

### 1. Enum `OrderStatus`

```rust
enum OrderStatus {
    Created { date: String },
    Paid { date: String, amount: f64 },
    Shipped { date: String, amount: f64, tracking: String },
    Delivered { date: String, amount: f64, tracking: String },
    Cancelled { date: String, reason: String },
    Returned { date: String, reason: String },
}
```

### 2. Struct `Order`

```rust
struct Order {
    id: u32,
    customer: String,
    items: Vec<String>,
    status: OrderStatus,
}
```

### 3. Métodos del Pedido

| Método | Descripción |
|--------|-------------|
| `new()` | Crea un pedido en estado `Created` |
| `pay()` | Transición a `Paid` (solo desde `Created`) |
| `ship()` | Transición a `Shipped` (solo desde `Paid`) |
| `deliver()` | Transición a `Delivered` (solo desde `Shipped`) |
| `cancel()` | Transición a `Cancelled` (desde `Created` o `Paid`) |
| `return_order()` | Transición a `Returned` (solo desde `Delivered`) |
| `can_cancel()` | Verifica si se puede cancelar |
| `status_description()` | Descripción legible del estado |

### 4. Sistema de Gestión

```rust
struct OrderManager {
    orders: Vec<Order>,
}
```

Con métodos para:
- Agregar pedidos
- Buscar por ID
- Listar por estado
- Obtener estadísticas

## 🧪 Tests Requeridos

```bash
cargo test
```

Mínimo 12 tests cubriendo:
- Transiciones válidas
- Transiciones inválidas (retornan Error)
- Búsquedas con Option
- Filtrado por estado

## ✅ Criterios de Evaluación

| Criterio | Peso |
|----------|------|
| Enums bien definidos | 20% |
| Transiciones correctas | 25% |
| Pattern matching exhaustivo | 20% |
| Uso de Option/Result | 20% |
| Tests completos | 15% |

## 💡 Pistas

<details>
<summary>Pista: Transición con Result</summary>

```rust
fn pay(&mut self, amount: f64) -> Result<(), &'static str> {
    match &self.status {
        OrderStatus::Created { .. } => {
            self.status = OrderStatus::Paid { 
                date: get_date(), 
                amount 
            };
            Ok(())
        }
        _ => Err("Solo se puede pay un pedido creado")
    }
}
```

</details>

<details>
<summary>Pista: matches! para filtrar</summary>

```rust
fn list_paid(&self) -> Vec<&Order> {
    self.orders.iter()
        .filter(|p| matches!(p.status, OrderStatus::Paid { .. }))
        .collect()
}
```

</details>

## 🚀 Extensiones Opcionales

1. **Historial**: Guardar historial de estados
2. **Reembolsos**: Calcular reembolsos según estado
3. **Notificaciones**: Enum de notificaciones por transición
4. **Validaciones**: Tiempos mínimos entre transiciones
