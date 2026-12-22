# 👥 Proyecto Semanal: Sistema de Usuarios

## 📋 Descripción

Desarrollarás un sistema de gestión de usuarios que demuestra el uso de structs, métodos y funciones asociadas en Rust.

## 🎯 Objetivos de Aprendizaje

- Definir structs con campos apropiados
- Implementar constructores con `new()`
- Crear métodos de lectura y modificación
- Usar structs anidados
- Aplicar el patrón newtype

## 📁 Estructura del Proyecto

```
project-user-system/
├── Cargo.toml
├── src/
│   └── main.rs
└── README.md
```

## 🚦 Cómo Empezar

El código inicial compila, pero las funciones pendientes contienen `todo!("pista")`: sustitúyelo por tu
código, función por función. `cargo test` te dice cuáles faltan.

## 🔧 Requisitos Funcionales

### Nivel 1: Básico (Obligatorio)

1. **Struct `User`**
   - Campos: `id`, `name`, `email`, `age`, `active`
   - Constructor `new()`
   - Métodos: `display()` (ya resuelto), `is_adult()`, `deactivate()`

2. **Struct `Profile`**
   - Campos: `bio`, `website`, `location`
   - Constructor y métodos básicos

3. **Struct `CompleteUser`**
   - Combina `User` y `Profile`
   - Métodos para acceder a ambos

### Nivel 2: Intermedio (Recomendado)

4. **Newtype para IDs**
   - `UserId(u64)`, ya resuelto como ejemplo
   
5. **Sistema de Roles**
   - Struct `Role`
   - Permisos asociados

### Nivel 3: Avanzado (Opcional)

6. **Gestor de Usuarios (`UserManager`)**
   - Struct que contiene `Vec<User>`
   - Métodos: `add()`, `find_by_id()`, `list()`, `active_users()`, `adult_users()`

## ✅ Criterios de Evaluación

| Criterio | Peso | Descripción |
|----------|------|-------------|
| Compilación | 20% | Sin errores ni warnings |
| Funcionalidad | 30% | Requisitos implementados |
| Diseño | 25% | Uso correcto de structs/métodos |
| Código limpio | 15% | Documentación, formato |
| Tests | 10% | Cobertura de casos |

## 🧪 Ejecutar

```bash
cargo run
cargo test
cargo clippy
```

## 💡 Pistas

```rust
// Struct básico
struct User {
    id: u64,
    name: String,
    // ...
}

// Constructor
impl User {
    fn new(name: String) -> Self {
        Self { id: 0, name, ... }
    }
}

// Método de lectura
fn is_adult(&self) -> bool {
    self.age >= 18
}

// Método de modificación
fn have_birthday(&mut self) {
    self.age += 1;
}
```

## 📅 Entrega

- **Tiempo estimado**: 60-90 minutos
- **Formato**: Proyecto Cargo completo
