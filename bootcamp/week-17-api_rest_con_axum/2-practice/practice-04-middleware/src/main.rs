//! Práctica 04: Middleware
//!
//! Implementar middleware de logging y autenticación.

use axum::{
    extract::{Request, State},
    http::{header, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Json, Response},
    routing::get,
    Router,
};
use serde::Serialize;
use std::{sync::Arc, time::Instant};
use tower_http::trace::TraceLayer;

// =============================================================================
// MIDDLEWARE DE LOGGING
// =============================================================================

/// Middleware que registra cada request con tiempo de respuesta
async fn logging_middleware(request: Request, next: Next) -> Response {
    // Guarda method y uri antes de llamar a next: después, request ya no existe
    todo!("Mide el tiempo de next.run(request).await y regístralo con tracing::info!")
}

// =============================================================================
// MIDDLEWARE DE AUTENTICACIÓN
// =============================================================================

/// Middleware que verifica el header Authorization
async fn auth_middleware(
    State(expected_token): State<Arc<str>>,
    request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    // Nunca registres el token: los logs también se filtran
    todo!("Lee Authorization, quita el prefijo \"Bearer \" y compara; si falla, 401")
}

// =============================================================================
// MIDDLEWARE DE REQUEST ID
// =============================================================================

/// Middleware que añade un ID único a cada request
async fn request_id_middleware(mut request: Request, next: Next) -> Response {
    todo!("Añade X-Request-Id al request y a la response, con el mismo valor")
}

/// Generar ID simple (en producción usar UUID)
fn rand_id() -> u32 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .subsec_nanos()
}

// =============================================================================
// HANDLERS
// =============================================================================

#[derive(Serialize)]
struct InfoResponse {
    message: String,
    version: String,
}

/// Public endpoint (no auth)
async fn public_handler() -> impl IntoResponse {
    Json(InfoResponse {
        message: "Este endpoint es público".to_string(),
        version: "1.0.0".to_string(),
    })
}

/// Endpoint that requires authentication
async fn private_handler() -> impl IntoResponse {
    Json(InfoResponse {
        message: "¡Acceso autorizado al área privada!".to_string(),
        version: "1.0.0".to_string(),
    })
}

/// Admin endpoint
async fn admin_handler() -> impl IntoResponse {
    Json(InfoResponse {
        message: "Panel de administración".to_string(),
        version: "1.0.0".to_string(),
    })
}

/// Health check
async fn health() -> &'static str {
    "OK"
}

// =============================================================================
// ROUTER
// =============================================================================

pub fn create_app(api_token: &str) -> Router {
    // Rutas públicas
    let public_routes = Router::new()
        .route("/", get(public_handler))
        .route("/health", get(health));

    // TODO: crea protected_routes con "/private" y "/admin", y aplícale
    // auth_middleware con middleware::from_fn_with_state
    //
    // TODO: aplica al router combinado request_id_middleware, logging_middleware
    // y TraceLayer. La última capa añadida es la primera que se ejecuta.
    Router::new().merge(public_routes)
}

// =============================================================================
// MAIN
// =============================================================================

#[tokio::main]
async fn main() {
    // Initialize tracing/logging
    tracing_subscriber::fmt()
        .with_target(false)
        .compact()
        .init();

    let api_token = std::env::var("API_TOKEN").expect("Define la variable API_TOKEN");
    let app = create_app(&api_token);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .expect("Could not start server");

    tracing::info!("🚀 API with Middleware");
    tracing::info!("   http://localhost:3000");
    tracing::info!("");
    tracing::info!("📝 Public endpoints:");
    tracing::info!("   GET /        - Public info");
    tracing::info!("   GET /health  - Health check");
    tracing::info!("");
    tracing::info!("🔒 Protected endpoints (require Authorization):");
    tracing::info!("   GET /private - Private area");
    tracing::info!("   GET /admin   - Administration");
    tracing::info!("");
    tracing::info!("💡 Send: Authorization: Bearer <API_TOKEN>");

    axum::serve(listener, app).await.unwrap();
}

// =============================================================================
// TESTS
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::Body, http::Request};
    use tower::ServiceExt;

    const TEST_TOKEN: &str = "token-solo-para-tests";

    #[tokio::test]
    async fn test_public_route() {
        let app = create_app(TEST_TOKEN);

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/")
                    .body(Body::empty())
                    .unwrap()
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_protected_route_without_token() {
        let app = create_app(TEST_TOKEN);

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/private")
                    .body(Body::empty())
                    .unwrap()
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_protected_route_with_token() {
        let app = create_app(TEST_TOKEN);

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/private")
                    .header("Authorization", format!("Bearer {TEST_TOKEN}"))
                    .body(Body::empty())
                    .unwrap()
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_invalid_token() {
        let app = create_app(TEST_TOKEN);

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/private")
                    .header("Authorization", "Bearer token-incorrecto")
                    .body(Body::empty())
                    .unwrap()
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_token_without_bearer_prefix() {
        let app = create_app(TEST_TOKEN);

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/private")
                    .header("Authorization", TEST_TOKEN)
                    .body(Body::empty())
                    .unwrap()
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_every_response_has_request_id() {
        // También los rechazados por el middleware de autenticación
        for uri in ["/health", "/private"] {
            let request = Request::builder().uri(uri).body(Body::empty()).unwrap();
            let response = create_app(TEST_TOKEN).oneshot(request).await.unwrap();
            assert!(response.headers().contains_key("X-Request-Id"), "ruta {uri}");
        }
    }
}
