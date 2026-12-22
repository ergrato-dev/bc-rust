# Práctica 04: Crates Externos

## 🎯 Objetivo

Aprender a agregar y usar dependencias externas de crates.io en proyectos Rust.

## 📦 Crates a Utilizar

| Crate | Descripción | Uso |
|-------|-------------|-----|
| `serde` | Serialización/Deserialización | JSON, configs |
| `serde_json` | Soporte JSON para serde | Parsear/generar JSON |
| `time` | Manejo de fechas y tiempo | Timestamps |
| `rand` | Generación de números aleatorios | IDs, tokens |

## 📋 Instrucciones

El código inicial compila, pero las funciones pendientes contienen `todo!("pista")`: sustitúyelo por tu
código, función por función. `cargo test` te dice cuáles faltan.

### Ejercicio 1: Serialización con Serde

Crea un sistema de eventos serializable:

```rust
use serde::{Serialize, Deserialize};
use time::OffsetDateTime;

#[derive(Debug, Serialize, Deserialize)]
pub struct Event {
    pub id: u64,
    pub title: String,
    pub description: String,
    pub date: OffsetDateTime,
    pub participants: Vec<String>,
}

impl Event {
    pub fn new(title: &str, description: &str) -> Self {
        // TODO: Generar ID aleatorio con rand
        todo!()
    }
    
    pub fn to_json(&self) -> String {
        // TODO: Serializar a JSON
        todo!()
    }
    
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        // TODO: Deserializar desde JSON
        todo!()
    }
}
```

### Ejercicio 2: Generación de Datos Aleatorios

Usa `rand` para generar datos:

```rust
use rand::RngExt;

pub struct TokenGenerator;

impl TokenGenerator {
    /// Genera un token alfanumérico de longitud específica
    pub fn generate_token(length: usize) -> String {
        // TODO: Usar rand para generar
        todo!()
    }
    
    /// Genera un ID numérico aleatorio
    pub fn generate_id() -> u64 {
        // TODO: Implementar
        todo!()
    }
    
    /// Genera un código de verificación de 6 dígitos
    pub fn generate_verification_code() -> String {
        // TODO: Implementar
        todo!()
    }
}
```

### Ejercicio 3: Manejo de Fechas con time

Implementa un sistema de tareas con fechas:

```rust
use time::{Duration, OffsetDateTime};

#[derive(Debug, Serialize, Deserialize)]
pub struct Task {
    pub title: String,
    pub created_at: OffsetDateTime,
    pub due_date: Option<OffsetDateTime>,
    pub completed: Option<OffsetDateTime>,
}

impl Task {
    pub fn new(title: &str, days_limit: Option<i64>) -> Self {
        // TODO: Crear con fecha actual y límite opcional
        todo!()
    }
    
    pub fn complete(&mut self) {
        // TODO: Marcar como completada con timestamp actual
        todo!()
    }
    
    pub fn is_overdue(&self) -> bool {
        // TODO: Verificar si pasó la fecha límite
        todo!()
    }
    
    pub fn time_remaining(&self) -> Option<Duration> {
        // TODO: Calcular tiempo hasta la fecha límite
        todo!()
    }
}
```

### Ejercicio 4: Integración Completa

Crea un mini sistema de gestión que combine todo:

```rust
use std::collections::HashMap;

pub struct EventManager {
    events: HashMap<u64, Event>,
}

impl EventManager {
    pub fn new() -> Self { /* TODO */ }
    
    pub fn create_event(&mut self, title: &str, desc: &str) -> u64 { /* TODO */ }
    
    pub fn add_participant(&mut self, event_id: u64, name: &str) -> Result<(), String> { /* TODO */ }
    
    pub fn export_json(&self) -> String { /* TODO */ }
    
    pub fn import_json(json: &str) -> Result<Self, String> { /* TODO */ }
}
```

## ✅ Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_event_serialization() {
        let event = Event::new("Reunión", "Revisión de proyecto");
        let json = event.to_json();
        let recovered = Event::from_json(&json).unwrap();
        assert_eq!(event.title, recovered.title);
    }

    #[test]
    fn test_token_length() {
        let token = TokenGenerator::generate_token(32);
        assert_eq!(token.len(), 32);
    }

    #[test]
    fn test_overdue_task() {
        let mut task = Task::new("Test", Some(-1)); // Vencida ayer
        assert!(task.is_overdue());
    }
}
```

## 🎯 Criterios de Evaluación

| Criterio | Puntos |
|----------|--------|
| Serde funciona correctamente | 30% |
| Rand genera datos válidos | 20% |
| time maneja fechas bien | 25% |
| Integración completa | 25% |

## 💡 Comandos Útiles

```bash
# Agregar dependencia
cargo add serde --features derive

# Ver árbol de dependencias
cargo tree

# Actualizar dependencias
cargo update

# Verificar documentación de crate
cargo doc --open
```
