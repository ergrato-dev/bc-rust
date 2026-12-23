//! Práctica 02: CRUD de Usuarios
//!
//! API REST completa con operaciones CRUD usando estado en memoria.

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
    routing::get,
    Router,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    sync::Arc,
};
use tokio::sync::RwLock;

// =============================================================================
// MODELS
// =============================================================================

/// System user
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub active: bool,
}

/// DTO to create user (without ID)
#[derive(Debug, Deserialize)]
pub struct CreateUser {
    pub name: String,
    pub email: String,
}

/// DTO to update user (optional fields)
#[derive(Debug, Deserialize)]
pub struct UpdateUser {
    pub name: Option<String>,
    pub email: Option<String>,
    pub active: Option<bool>,
}

// =============================================================================
// STATE
// =============================================================================

/// Application shared state
#[derive(Clone)]
pub struct AppState {
    pub users: Arc<RwLock<HashMap<u64, User>>>,
    pub counter: Arc<RwLock<u64>>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            users: Arc::new(RwLock::new(HashMap::new())),
            counter: Arc::new(RwLock::new(0)),
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

// =============================================================================
// HANDLERS
// =============================================================================

/// GET /users - List all users
async fn list_users(
    State(state): State<AppState>,
) -> Json<Vec<User>> {
    todo!("Pide un préstamo de lectura y clona los usuarios")
}

/// GET /users/{id} - Get a user by ID
async fn get_user(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<Json<User>, StatusCode> {
    todo!("404 si el ID no existe")
}

/// POST /users - Create new user
async fn create_user(
    State(state): State<AppState>,
    Json(data): Json<CreateUser>,
) -> (StatusCode, Json<User>) {
    todo!("Incrementa counter para obtener el ID; active empieza en true; responde 201")
}

/// PUT /users/{id} - Update existing user
async fn update_user(
    State(state): State<AppState>,
    Path(id): Path<u64>,
    Json(data): Json<UpdateUser>,
) -> Result<Json<User>, StatusCode> {
    todo!("get_mut; cambia solo los campos que llegaron con Some")
}

/// DELETE /users/{id} - Delete user
async fn delete_user(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> StatusCode {
    todo!("204 si se eliminó, 404 si no existía")
}

// =============================================================================
// ROUTER
// =============================================================================

/// Create application router
pub fn create_app(state: AppState) -> Router {
    // TODO: conecta los handlers. Una misma ruta admite varios métodos:
    //   get(...).post(...)
    Router::new().with_state(state)
}

// =============================================================================
// MAIN
// =============================================================================

#[tokio::main]
async fn main() {
    let state = AppState::new();
    let app = create_app(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .expect("Could not start server");

    println!("🚀 User CRUD API");
    println!("   http://localhost:3000");
    println!();
    println!("📝 Endpoints:");
    println!("   GET    /users      - List all");
    println!("   POST   /users      - Create user");
    println!("   GET    /users/{{id}}  - Get one");
    println!("   PUT    /users/{{id}}  - Update");
    println!("   DELETE /users/{{id}}  - Delete");

    axum::serve(listener, app).await.unwrap();
}

// =============================================================================
// TESTS
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::Body,
        http::{Request, StatusCode},
    };
    use tower::ServiceExt;

    fn create_test_app() -> Router {
        create_app(AppState::new())
    }

    #[tokio::test]
    async fn test_list_empty() {
        let app = create_test_app();
        
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/users")
                    .body(Body::empty())
                    .unwrap()
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_create_user() {
        let app = create_test_app();
        
        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/users")
                    .header("Content-Type", "application/json")
                    .body(Body::from(r#"{"name":"Ana","email":"ana@test.com"}"#))
                    .unwrap()
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::CREATED);
    }

    #[tokio::test]
    async fn test_user_not_found() {
        let app = create_test_app();
        
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/users/999")
                    .body(Body::empty())
                    .unwrap()
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    /// Envía un request a una app cuyo estado se conserva entre llamadas
    async fn send(state: &AppState, method: &str, uri: &str, body: &str) -> (StatusCode, serde_json::Value) {
        let response = create_app(state.clone())
            .oneshot(
                Request::builder()
                    .method(method)
                    .uri(uri)
                    .header("Content-Type", "application/json")
                    .body(Body::from(body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), 10_000).await.unwrap();
        (status, serde_json::from_slice(&bytes).unwrap_or_default())
    }

    const ANA: &str = r#"{"name":"Ana","email":"ana@test.com"}"#;

    #[tokio::test]
    async fn test_state_persists_between_requests() {
        let state = AppState::new();
        let (_, created) = send(&state, "POST", "/users", ANA).await;
        let (status, found) = send(&state, "GET", &format!("/users/{}", created["id"]), "").await;

        assert_eq!(status, StatusCode::OK);
        assert_eq!(found, created);
        assert_eq!(found["active"], true);
    }

    #[tokio::test]
    async fn test_update_keeps_missing_fields() {
        let state = AppState::new();
        send(&state, "POST", "/users", ANA).await;
        let (status, updated) = send(&state, "PUT", "/users/1", r#"{"active":false}"#).await;

        assert_eq!(status, StatusCode::OK);
        assert_eq!(updated["active"], false);
        assert_eq!(updated["name"], "Ana");
    }

    #[tokio::test]
    async fn test_delete_twice() {
        let state = AppState::new();
        send(&state, "POST", "/users", ANA).await;

        assert_eq!(send(&state, "DELETE", "/users/1", "").await.0, StatusCode::NO_CONTENT);
        assert_eq!(send(&state, "DELETE", "/users/1", "").await.0, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_ids_are_not_reused() {
        let state = AppState::new();
        send(&state, "POST", "/users", ANA).await;
        send(&state, "DELETE", "/users/1", "").await;
        let (_, second) = send(&state, "POST", "/users", ANA).await;

        assert_eq!(second["id"], 2);
    }
}
