//! Práctica 03: Validación de Requests
//!
//! Implementar validación de datos de entrada con errores descriptivos.

use axum::{
    extract::rejection::JsonRejection,
    http::StatusCode,
    response::{IntoResponse, Response, Json},
    routing::post,
    Router,
};
use serde::{Deserialize, Serialize};

// =============================================================================
// MODELS
// =============================================================================

/// User registration data
#[derive(Debug, Deserialize)]
pub struct UserRegistration {
    pub name: String,
    pub email: String,
    pub age: u8,
    pub password: String,
}

/// Registered user (without password)
#[derive(Debug, Serialize)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub age: u8,
}

/// Structured error response
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: String,
    pub code: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<Vec<String>>,
}

// =============================================================================
// CUSTOM ERROR
// =============================================================================

/// API errors
pub enum ApiError {
    /// Validation error with details
    Validation(Vec<String>),
    /// Malformed JSON
    InvalidJson(String),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        todo!("Elige status, error y details según la variante; responde (status, Json(ErrorResponse {{ .. }}))")
    }
}

// =============================================================================
// VALIDATION
// =============================================================================

/// Validate registration data
fn validate_registration(data: &UserRegistration) -> Result<(), Vec<String>> {
    let errors: Vec<String> = Vec::new();

    // TODO: acumula un mensaje por cada regla que no se cumpla.
    // No salgas en el primer error: el cliente debe verlos todos.
    //
    // - name: requerido; entre 2 y 100 caracteres (caracteres, no bytes)
    // - email: requerido; contiene '@' y '.'
    // - age: entre 18 y 120
    // - password: 8 caracteres o más, con una mayúscula y un número

    todo!("Ok(()) si errors está vacío; Err(errors) si no: {errors:?}")
}

// =============================================================================
// HANDLERS
// =============================================================================

/// POST /register - Register new user with validation
async fn register(
    payload: Result<Json<UserRegistration>, JsonRejection>,
) -> Result<(StatusCode, Json<User>), ApiError> {
    todo!("Convierte JsonRejection en ApiError::InvalidJson, valida y responde 201 sin la contraseña")
}

/// POST /contact - Simple contact form
async fn contact(
    payload: Result<Json<ContactForm>, JsonRejection>,
) -> Result<Json<ContactResponse>, ApiError> {
    todo!("name requerido; message requerido, de 10 caracteres o más")
}

#[derive(Debug, Deserialize)]
pub struct ContactForm {
    pub name: String,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct ContactResponse {
    pub message: String,
    pub ticket_id: String,
}

// =============================================================================
// ROUTER AND MAIN
// =============================================================================

pub fn create_app() -> Router {
    Router::new()
        .route("/register", post(register))
        .route("/contact", post(contact))
}

#[tokio::main]
async fn main() {
    let app = create_app();

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .expect("Could not start server");

    println!("🚀 API with Validation");
    println!("   http://localhost:3000");
    println!();
    println!("📝 Endpoints:");
    println!("   POST /register - Register user (full validation)");
    println!("   POST /contact  - Contact form");
    println!();
    println!("💡 Try sending invalid data to see errors");

    axum::serve(listener, app).await.unwrap();
}

// =============================================================================
// TESTS
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validation_success() {
        let data = UserRegistration {
            name: "Ana García".to_string(),
            email: "ana@ejemplo.com".to_string(),
            age: 25,
            password: "MiPassword123".to_string(),
        };
        assert!(validate_registration(&data).is_ok());
    }

    #[test]
    fn test_empty_name() {
        let data = UserRegistration {
            name: "".to_string(),
            email: "ana@ejemplo.com".to_string(),
            age: 25,
            password: "MiPassword123".to_string(),
        };
        let result = validate_registration(&data);
        assert!(result.is_err());
        assert!(result.unwrap_err().iter().any(|e| e.contains("nombre")));
    }

    #[test]
    fn test_invalid_email() {
        let data = UserRegistration {
            name: "Ana".to_string(),
            email: "email-sin-arroba".to_string(),
            age: 25,
            password: "MiPassword123".to_string(),
        };
        let result = validate_registration(&data);
        assert!(result.is_err());
        assert!(result.unwrap_err().iter().any(|e| e.contains("email")));
    }

    #[test]
    fn test_underage() {
        let data = UserRegistration {
            name: "Ana".to_string(),
            email: "ana@ejemplo.com".to_string(),
            age: 15,
            password: "MiPassword123".to_string(),
        };
        let result = validate_registration(&data);
        assert!(result.is_err());
        assert!(result.unwrap_err().iter().any(|e| e.contains("18")));
    }

    #[test]
    fn test_weak_password() {
        let data = UserRegistration {
            name: "Ana".to_string(),
            email: "ana@ejemplo.com".to_string(),
            age: 25,
            password: "abc".to_string(),
        };
        let result = validate_registration(&data);
        assert!(result.is_err());
        let errors = result.unwrap_err();
        assert!(errors.len() >= 2); // At least 2 password errors
    }

    #[test]
    fn test_multiple_errors() {
        let data = UserRegistration {
            name: "".to_string(),
            email: "invalido".to_string(),
            age: 10,
            password: "123".to_string(),
        };
        let result = validate_registration(&data);
        assert!(result.is_err());
        let errors = result.unwrap_err();
        assert!(errors.len() >= 4);
    }

    #[test]
    fn test_name_counts_characters_not_bytes() {
        // "é" ocupa 2 bytes, pero es un solo carácter
        let data = UserRegistration {
            name: "é".to_string(),
            email: "e@ejemplo.com".to_string(),
            age: 30,
            password: "MiPassword123".to_string(),
        };
        assert_eq!(validate_registration(&data).unwrap_err().len(), 1);
    }

    #[test]
    fn test_validation_error_is_bad_request() {
        let response = ApiError::Validation(vec!["x".to_string()]).into_response();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn test_register_ok() {
        let data = UserRegistration {
            name: "Ana".to_string(),
            email: "ana@ejemplo.com".to_string(),
            age: 25,
            password: "MiPassword123".to_string(),
        };
        let (status, Json(user)) = register(Ok(Json(data))).await.ok().unwrap();
        assert_eq!(status, StatusCode::CREATED);
        assert_eq!(user.name, "Ana");
    }

    #[tokio::test]
    async fn test_contact_rejects_short_message() {
        let form = ContactForm {
            name: "Ana".to_string(),
            message: "Hola".to_string(),
        };
        assert!(matches!(
            contact(Ok(Json(form))).await,
            Err(ApiError::Validation(errors)) if errors.len() == 1
        ));
    }
}
