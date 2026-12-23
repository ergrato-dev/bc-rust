//! Práctica 01: Hello Axum
//!
//! Tu primer servidor HTTP con Axum.
//!
//! # Objetivos
//! - Crear un servidor básico
//! - Definir rutas simples
//! - Usar parámetros de ruta

use axum::{extract::Path, routing::get, Json, Router};
use serde_json::{json, Value};

/// Handler de la ruta raíz
async fn root() -> &'static str {
    todo!("Devuelve un texto de bienvenida que mencione Axum")
}

/// Handler de salud del servicio
async fn health() -> &'static str {
    todo!("Devuelve \"OK\"")
}

/// Handler con parámetro de ruta
///
/// # Ejemplo
/// GET /greet/Ana -> "¡Hola, Ana! 👋"
async fn greet(Path(name): Path<String>) -> String {
    todo!("Usa name: el texto debe empezar por \"¡Hola\"")
}

/// Handler que retorna información del API en JSON
///
/// Json<T> también añade la cabecera `content-type: application/json`
async fn info() -> Json<Value> {
    todo!("Json(json!({{ ... }})) con las claves nombre y version")
}

/// Router con todas las rutas. Está separado de `main` para poder probarlo.
fn create_app() -> Router {
    // TODO: conecta los cuatro handlers con sus rutas:
    //   "/", "/health", "/info" y "/greet/{name}"
    Router::new()
}

#[tokio::main]
async fn main() {
    let app = create_app();

    // Crear el listener TCP
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .expect("No se pudo iniciar el servidor en el puerto 3000");

    println!("🚀 Servidor iniciado en http://localhost:3000");
    println!();
    println!("📝 Endpoints disponibles:");
    println!("   GET /           - Página principal");
    println!("   GET /health     - Estado del servicio");
    println!("   GET /info       - Información del API");
    println!("   GET /greet/{{name}} - Saludo personalizado");
    println!();
    println!("💡 Prueba: curl http://localhost:3000/greet/Rust");

    // Iniciar el servidor
    axum::serve(listener, app)
        .await
        .expect("Error al ejecutar el servidor");
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::Body,
        http::{header, Request, StatusCode},
    };
    use tower::ServiceExt;

    #[tokio::test]
    async fn test_root() {
        let result = root().await;
        assert!(result.contains("Axum"));
    }

    #[tokio::test]
    async fn test_health() {
        let result = health().await;
        assert_eq!(result, "OK");
    }

    #[tokio::test]
    async fn test_greet() {
        let result = greet(Path("Ana".to_string())).await;
        assert!(result.contains("Ana"));
        assert!(result.contains("Hola"));
    }

    /// Pide una ruta al router, sin abrir ningún puerto
    async fn status_of(uri: &str) -> (StatusCode, Option<String>) {
        let request = Request::builder().uri(uri).body(Body::empty()).unwrap();
        let response = create_app().oneshot(request).await.unwrap();
        let content_type = response
            .headers()
            .get(header::CONTENT_TYPE)
            .map(|value| value.to_str().unwrap().to_string());
        (response.status(), content_type)
    }

    #[tokio::test]
    async fn test_routes_exist() {
        for uri in ["/", "/health", "/info", "/greet/Ana"] {
            assert_eq!(status_of(uri).await.0, StatusCode::OK, "ruta {uri}");
        }
    }

    #[tokio::test]
    async fn test_info_is_json() {
        let (_, content_type) = status_of("/info").await;
        assert_eq!(content_type.as_deref(), Some("application/json"));
    }

    #[tokio::test]
    async fn test_unknown_route() {
        assert_eq!(status_of("/nope").await.0, StatusCode::NOT_FOUND);
    }
}
