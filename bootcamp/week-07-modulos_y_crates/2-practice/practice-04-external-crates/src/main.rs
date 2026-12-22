// Práctica 04: Crates Externos
// Semana 07 - Módulos y Crates
//
// Demostración del uso de dependencias externas de crates.io

use rand::RngExt;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use time::{Duration, OffsetDateTime};

// =============================================================================
// EJERCICIO 1: Serialización con Serde
// =============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    pub id: u64,
    pub title: String,
    pub description: String,
    pub date: OffsetDateTime,
    pub participants: Vec<String>,
}

impl Event {
    pub fn new(title: &str, description: &str) -> Self {
        Self {
            id: TokenGenerator::generate_id(),
            title: title.to_string(),
            description: description.to_string(),
            date: OffsetDateTime::now_utc(),
            participants: Vec::new(),
        }
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_else(|_| "{}".to_string())
    }

    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }

    pub fn add_participant(&mut self, name: &str) {
        if !self.participants.contains(&name.to_string()) {
            self.participants.push(name.to_string());
        }
    }
}

// =============================================================================
// EJERCICIO 2: Generación de Datos Aleatorios
// =============================================================================

pub struct TokenGenerator;

impl TokenGenerator {
    /// Genera un token alfanumérico de longitud específica
    pub fn generate_token(length: usize) -> String {
        let mut rng = rand::rng();
        (0..length)
            .map(|_| {
                let idx = rng.random_range(0..62);
                match idx {
                    0..=9 => (b'0' + idx) as char,
                    10..=35 => (b'A' + idx - 10) as char,
                    _ => (b'a' + idx - 36) as char,
                }
            })
            .collect()
    }

    /// Genera un ID numérico aleatorio
    pub fn generate_id() -> u64 {
        let mut rng = rand::rng();
        rng.random_range(100000..999999)
    }

    /// Genera un código de verificación de 6 dígitos
    pub fn generate_verification_code() -> String {
        let mut rng = rand::rng();
        format!("{:06}", rng.random_range(0..1000000))
    }

    /// Genera un UUID simplificado
    pub fn generate_uuid() -> String {
        let p1 = Self::generate_token(8);
        let p2 = Self::generate_token(4);
        let p3 = Self::generate_token(4);
        let p4 = Self::generate_token(4);
        let p5 = Self::generate_token(12);
        format!("{}-{}-{}-{}-{}", p1, p2, p3, p4, p5)
    }
}

// =============================================================================
// EJERCICIO 3: Manejo de Fechas con time
// =============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: u64,
    pub title: String,
    pub created_at: OffsetDateTime,
    pub due_date: Option<OffsetDateTime>,
    pub completed: Option<OffsetDateTime>,
}

impl Task {
    pub fn new(title: &str, days_limit: Option<i64>) -> Self {
        let now = OffsetDateTime::now_utc();
        let due_date = days_limit.map(|days| now + Duration::days(days));

        Self {
            id: TokenGenerator::generate_id(),
            title: title.to_string(),
            created_at: now,
            due_date,
            completed: None,
        }
    }

    pub fn complete(&mut self) {
        self.completed = Some(OffsetDateTime::now_utc());
    }

    pub fn is_completed(&self) -> bool {
        self.completed.is_some()
    }

    pub fn is_overdue(&self) -> bool {
        if self.is_completed() {
            return false;
        }

        match self.due_date {
            Some(limit) => OffsetDateTime::now_utc() > limit,
            None => false,
        }
    }

    pub fn time_remaining(&self) -> Option<Duration> {
        if self.is_completed() {
            return None;
        }

        self.due_date.map(|limit| limit - OffsetDateTime::now_utc())
    }

    pub fn time_description(&self) -> String {
        if self.is_completed() {
            return "✓ Completada".to_string();
        }

        match self.time_remaining() {
            Some(duration) if duration.whole_seconds() < 0 => {
                format!("⚠ Vencida hace {} días", duration.whole_days().abs())
            }
            Some(duration) if duration.whole_days() == 0 => "⏰ Vence hoy".to_string(),
            Some(duration) if duration.whole_days() == 1 => "📅 Vence mañana".to_string(),
            Some(duration) => format!("📅 {} días restantes", duration.whole_days()),
            None => "Sin fecha límite".to_string(),
        }
    }
}

// =============================================================================
// EJERCICIO 4: Integración Completa - Gestor de Eventos
// =============================================================================

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct EventManager {
    events: HashMap<u64, Event>,
}

impl EventManager {
    pub fn new() -> Self {
        Self {
            events: HashMap::new(),
        }
    }

    pub fn create_event(&mut self, title: &str, description: &str) -> u64 {
        let event = Event::new(title, description);
        let id = event.id;
        self.events.insert(id, event);
        id
    }

    pub fn get_event(&self, id: u64) -> Option<&Event> {
        self.events.get(&id)
    }

    pub fn add_participant(&mut self, event_id: u64, name: &str) -> Result<(), String> {
        match self.events.get_mut(&event_id) {
            Some(event) => {
                event.add_participant(name);
                Ok(())
            }
            None => Err(format!("Evento {} no encontrado", event_id)),
        }
    }

    pub fn list_events(&self) -> Vec<&Event> {
        self.events.values().collect()
    }

    pub fn remove_event(&mut self, id: u64) -> bool {
        self.events.remove(&id).is_some()
    }

    pub fn export_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_else(|_| "{}".to_string())
    }

    pub fn import_json(json: &str) -> Result<Self, String> {
        serde_json::from_str(json).map_err(|e| format!("Error al parsear JSON: {}", e))
    }

    pub fn amount(&self) -> usize {
        self.events.len()
    }
}

// =============================================================================
// FUNCIÓN PRINCIPAL
// =============================================================================

fn main() {
    println!("=== Práctica 04: Crates Externos ===\n");

    // Ejercicio 1: Serde
    println!("--- Ejercicio 1: Serialización con Serde ---");
    let mut event = Event::new("Reunión de Equipo", "Revisión semanal del proyecto");
    event.add_participant("Alice");
    event.add_participant("Bob");
    event.add_participant("Charlie");

    let json = event.to_json();
    println!("Evento serializado:\n{}\n", json);

    let recovered = Event::from_json(&json).expect("Error al deserializar");
    println!("Evento recuperado: {:?}\n", recovered.title);

    // Ejercicio 2: Rand
    println!("--- Ejercicio 2: Generación Aleatoria ---");
    println!("Token (16 chars): {}", TokenGenerator::generate_token(16));
    println!("ID numérico: {}", TokenGenerator::generate_id());
    println!(
        "Código verificación: {}",
        TokenGenerator::generate_verification_code()
    );
    println!("UUID: {}", TokenGenerator::generate_uuid());

    // Ejercicio 3: time
    println!("\n--- Ejercicio 3: Manejo de Fechas ---");

    let mut urgent_task = Task::new("Revisar código", Some(1));
    let normal_task = Task::new("Documentar API", Some(7));
    let overdue_task = Task::new("Tarea atrasada", Some(-2)); // Vencida hace 2 días
    let task_without_limit = Task::new("Tarea eventual", None);

    println!("Tarea urgente: {}", urgent_task.time_description());
    println!("Tarea normal: {}", normal_task.time_description());
    println!("Tarea vencida: {}", overdue_task.time_description());
    println!(
        "Tarea sin límite: {}",
        task_without_limit.time_description()
    );

    urgent_task.complete();
    println!(
        "\nDespués de completar urgente: {}",
        urgent_task.time_description()
    );

    // Ejercicio 4: Integración
    println!("\n--- Ejercicio 4: Gestor de Eventos ---");
    let mut manager = EventManager::new();

    let id1 = manager.create_event("Hackathon", "Competencia de programación");
    let id2 = manager.create_event("Workshop Rust", "Introducción a Rust");

    manager.add_participant(id1, "Dev1").unwrap();
    manager.add_participant(id1, "Dev2").unwrap();
    manager.add_participant(id2, "Estudiante1").unwrap();

    println!("Eventos creados: {}", manager.amount());

    // Exportar e importar
    let export = manager.export_json();
    println!("\nGestor exportado (primeros 200 chars):");
    println!("{}...", &export[..export.len().min(200)]);

    let imported = EventManager::import_json(&export).expect("Error al importar");
    println!("\nEventos después de importar: {}", imported.amount());

    println!("\n=== Fin de la práctica ===");
}

// =============================================================================
// TESTS
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_event_serialization() {
        let mut event = Event::new("Test", "Descripción");
        event.add_participant("User1");

        let json = event.to_json();
        let recovered = Event::from_json(&json).unwrap();

        assert_eq!(event.title, recovered.title);
        assert_eq!(event.description, recovered.description);
        assert_eq!(event.participants, recovered.participants);
    }

    #[test]
    fn test_event_unique_participants() {
        let mut event = Event::new("Test", "");
        event.add_participant("Alice");
        event.add_participant("Alice"); // Duplicado

        assert_eq!(event.participants.len(), 1);
    }

    #[test]
    fn test_token_length() {
        let token = TokenGenerator::generate_token(32);
        assert_eq!(token.len(), 32);

        let short_token = TokenGenerator::generate_token(8);
        assert_eq!(short_token.len(), 8);
    }

    #[test]
    fn test_token_alphanumeric() {
        let token = TokenGenerator::generate_token(100);
        assert!(token.chars().all(|c| c.is_alphanumeric()));
    }

    #[test]
    fn test_verification_code_format() {
        let code = TokenGenerator::generate_verification_code();
        assert_eq!(code.len(), 6);
        assert!(code.chars().all(|c| c.is_ascii_digit()));
    }

    #[test]
    fn test_id_range() {
        for _ in 0..100 {
            let id = TokenGenerator::generate_id();
            assert!(id >= 100000 && id < 999999);
        }
    }

    #[test]
    fn test_new_task() {
        let task = Task::new("Test", Some(5));
        assert!(!task.is_completed());
        assert!(!task.is_overdue());
        assert!(task.due_date.is_some());
    }

    #[test]
    fn test_task_complete() {
        let mut task = Task::new("Test", Some(1));
        assert!(!task.is_completed());

        task.complete();
        assert!(task.is_completed());
        assert!(task.completed.is_some());
    }

    #[test]
    fn test_overdue_task() {
        let task = Task::new("Test", Some(-1));
        assert!(task.is_overdue());
    }

    #[test]
    fn test_completed_task_not_overdue() {
        let mut task = Task::new("Test", Some(-1));
        task.complete();
        // Una tarea completada no se considera vencida
        assert!(!task.is_overdue());
    }

    #[test]
    fn test_task_without_limit() {
        let task = Task::new("Test", None);
        assert!(!task.is_overdue());
        assert!(task.time_remaining().is_none());
    }

    #[test]
    fn test_manager_create_event() {
        let mut manager = EventManager::new();
        let id = manager.create_event("Test", "Desc");

        assert_eq!(manager.amount(), 1);
        assert!(manager.get_event(id).is_some());
    }

    #[test]
    fn test_manager_add_participant() {
        let mut manager = EventManager::new();
        let id = manager.create_event("Test", "Desc");

        assert!(manager.add_participant(id, "User1").is_ok());
        assert!(manager.add_participant(999999, "User1").is_err());
    }

    #[test]
    fn test_manager_remove() {
        let mut manager = EventManager::new();
        let id = manager.create_event("Test", "Desc");

        assert!(manager.remove_event(id));
        assert_eq!(manager.amount(), 0);
        assert!(!manager.remove_event(id));
    }

    #[test]
    fn test_manager_export_import() {
        let mut original = EventManager::new();
        original.create_event("Evento 1", "Desc 1");
        original.create_event("Evento 2", "Desc 2");

        let json = original.export_json();
        let imported = EventManager::import_json(&json).unwrap();

        assert_eq!(original.amount(), imported.amount());
    }
}
