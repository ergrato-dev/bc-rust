# 📖 Proyecto Completo: API REST con PostgreSQL

## Arquitectura del Proyecto

Un proyecto API REST profesional tiene una estructura modular:

```
project-task-api/
├── Cargo.toml
├── src/
│   ├── main.rs              # Punto de entrada
│   ├── lib.rs               # Exportaciones públicas
│   ├── config.rs            # Configuración
│   ├── db.rs                # Conexión a PostgreSQL
│   ├── error.rs             # Manejo de errores
│   ├── routes/
│   │   ├── mod.rs
│   │   └── tareas.rs        # Rutas de tareas
│   ├── handlers/
│   │   ├── mod.rs
│   │   └── tareas.rs        # Lógica de handlers
│   └── models/
│       ├── mod.rs
│       └── tarea.rs         # Modelo Tarea
├── migrations/
│   └── 001_create_tareas.sql
├── tests/
│   └── api_tests.rs
└── README.md
```

---

## 🎯 Diagrama Visual

![Proyecto Completo](../0-assets/05-proyecto-completo.svg)

---

## Dependencias con PostgreSQL

```toml
[package]
name = "project-task-api"
version = "0.1.0"
edition = "2024"

[dependencies]
# Framework web
axum = "0.8"
tokio = { version = "1", features = ["full"] }

# Serialización
serde = { version = "1", features = ["derive"] }
serde_json = "1"

# Base de datos PostgreSQL
sqlx = { version = "0.9.0", features = ["runtime-tokio", "postgres", "migrate", "time"] }

# Middleware y utilidades
tower-http = { version = "0.6", features = ["trace", "cors"] }
tracing = "0.1"
tracing-subscriber = "0.3"

# Manejo de errores
thiserror = "2"
```

---

## Configuración de Base de Datos

### db.rs - Conexión PostgreSQL

```rust
use sqlx::{postgres::PgPoolOptions, PgPool};
use std::env;

pub type DbPool = PgPool;

pub async fn crear_pool() -> Result<DbPool, Box<dyn std::error::Error>> {
    // Sin valor por defecto: las credenciales nunca van en el código
    let database_url = env::var("DATABASE_URL")?;

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;

    // Ejecutar migraciones
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await?;
    
    Ok(pool)
}
```

### Migración SQL

```sql
-- migrations/001_create_tareas.sql
CREATE TABLE tareas (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    titulo TEXT NOT NULL,
    descripcion TEXT,
    completada BOOLEAN NOT NULL DEFAULT FALSE,
    creada_en TIMESTAMPTZ NOT NULL DEFAULT now(),
    actualizada_en TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- La descripción vive en la propia base de datos
COMMENT ON TABLE  tareas                IS 'Tareas gestionadas por la API';
COMMENT ON COLUMN tareas.id             IS 'Identificador único, generado por la base de datos';
COMMENT ON COLUMN tareas.titulo         IS 'Título obligatorio de la tarea';
COMMENT ON COLUMN tareas.descripcion    IS 'Descripción libre; NULL si no se indicó';
COMMENT ON COLUMN tareas.completada     IS 'true si está completada, false si está pendiente';
COMMENT ON COLUMN tareas.creada_en      IS 'Fecha y hora de creación, con zona horaria';
COMMENT ON COLUMN tareas.actualizada_en IS 'Fecha y hora de la última modificación';

-- Índice para búsquedas por estado
CREATE INDEX IF NOT EXISTS idx_tareas_completada ON tareas(completada);
```

---

## Modelo con SQLx

### models/tarea.rs

```rust
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/// Tarea almacenada en la base de datos
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Tarea {
    pub id: i64,
    pub titulo: String,
    pub descripcion: Option<String>,
    pub completada: bool,
    pub creada_en: String,
    pub actualizada_en: String,
}

/// DTO para crear una tarea
#[derive(Debug, Deserialize)]
pub struct CrearTarea {
    pub titulo: String,
    pub descripcion: Option<String>,
}

/// DTO para actualizar una tarea
#[derive(Debug, Deserialize)]
pub struct ActualizarTarea {
    pub titulo: Option<String>,
    pub descripcion: Option<String>,
    pub completada: Option<bool>,
}

/// Filtros de consulta
#[derive(Debug, Deserialize)]
pub struct FiltroTareas {
    pub completada: Option<bool>,
    pub limite: Option<i64>,
    pub offset: Option<i64>,
}
```

---

## Repositorio de Datos

### handlers/tareas.rs - Operaciones CRUD

```rust
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
};
use sqlx::PgPool;

use crate::models::tarea::{ActualizarTarea, CrearTarea, FiltroTareas, Tarea};
use crate::error::ApiError;

type Result<T> = std::result::Result<T, ApiError>;

/// GET /tareas - Listar todas las tareas
pub async fn listar(
    State(pool): State<PgPool>,
    Query(filtro): Query<FiltroTareas>,
) -> Result<Json<Vec<Tarea>>> {
    let limite = filtro.limite.unwrap_or(100).clamp(1, 100);
    let offset = filtro.offset.unwrap_or(0);
    
    let tareas = match filtro.completada {
        Some(completada) => {
            sqlx::query_as::<_, Tarea>(
                "SELECT * FROM tareas WHERE completada = $1 ORDER BY id DESC LIMIT $2 OFFSET $3"
            )
            .bind(completada)
            .bind(limite)
            .bind(offset)
            .fetch_all(&pool)
            .await?
        }
        None => {
            sqlx::query_as::<_, Tarea>(
                "SELECT * FROM tareas ORDER BY id DESC LIMIT $1 OFFSET $2"
            )
            .bind(limite)
            .bind(offset)
            .fetch_all(&pool)
            .await?
        }
    };
    
    Ok(Json(tareas))
}

/// GET /tareas/:id - Obtener una tarea
pub async fn obtener(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<Json<Tarea>> {
    let tarea = sqlx::query_as::<_, Tarea>(
        "SELECT * FROM tareas WHERE id = $1"
    )
    .bind(id)
    .fetch_optional(&pool)
    .await?
    .ok_or(ApiError::NotFound(format!("Tarea {} no encontrada", id)))?;
    
    Ok(Json(tarea))
}

/// POST /tareas - Crear nueva tarea
pub async fn crear(
    State(pool): State<PgPool>,
    Json(datos): Json<CrearTarea>,
) -> Result<(StatusCode, Json<Tarea>)> {
    // Validación
    if datos.titulo.trim().is_empty() {
        return Err(ApiError::Validacion("Título es requerido".into()));
    }
    
    // RETURNING devuelve la fila creada sin una segunda consulta
    let tarea = sqlx::query_as::<_, Tarea>(
        "INSERT INTO tareas (titulo, descripcion) VALUES ($1, $2) RETURNING *"
    )
    .bind(&datos.titulo)
    .bind(&datos.descripcion)
    .fetch_one(&pool)
    .await?;

    Ok((StatusCode::CREATED, Json(tarea)))
}

/// PUT /tareas/:id - Actualizar tarea
pub async fn actualizar(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    Json(datos): Json<ActualizarTarea>,
) -> Result<Json<Tarea>> {
    // COALESCE conserva el valor actual de los campos no enviados
    let tarea = sqlx::query_as::<_, Tarea>(
        "UPDATE tareas SET titulo = COALESCE($1, titulo), descripcion = COALESCE($2, descripcion), completada = COALESCE($3, completada), actualizada_en = now() WHERE id = $4 RETURNING *"
    )
    .bind(&datos.titulo)
    .bind(&datos.descripcion)
    .bind(datos.completada)
    .bind(id)
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| ApiError::NotFound(format!("Tarea {} no encontrada", id)))?;

    Ok(Json(tarea))
}

/// DELETE /tareas/:id - Eliminar tarea
pub async fn eliminar(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<StatusCode> {
    let resultado = sqlx::query("DELETE FROM tareas WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await?;
    
    if resultado.rows_affected() == 0 {
        return Err(ApiError::NotFound(format!("Tarea {} no encontrada", id)));
    }
    
    Ok(StatusCode::NO_CONTENT)
}
```

---

## Manejo de Errores

### error.rs

```rust
use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ApiError {
    #[error("No encontrado: {0}")]
    NotFound(String),
    
    #[error("Error de validación: {0}")]
    Validacion(String),
    
    #[error("Error de base de datos: {0}")]
    Database(#[from] sqlx::Error),
    
    #[error("Error interno: {0}")]
    Interno(String),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, mensaje) = match &self {
            ApiError::NotFound(msg) => (StatusCode::NOT_FOUND, msg.clone()),
            ApiError::Validacion(msg) => (StatusCode::BAD_REQUEST, msg.clone()),
            ApiError::Database(e) => {
                tracing::error!("Error DB: {:?}", e);
                (StatusCode::INTERNAL_SERVER_ERROR, "Error de base de datos".into())
            }
            ApiError::Interno(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg.clone()),
        };
        
        let body = json!({
            "error": mensaje,
            "codigo": status.as_u16()
        });
        
        (status, Json(body)).into_response()
    }
}
```

---

## Rutas

### routes/tareas.rs

```rust
use axum::{
    routing::{get, post, put, delete},
    Router,
};
use sqlx::PgPool;

use crate::handlers::tareas;

pub fn rutas() -> Router<PgPool> {
    Router::new()
        .route("/", get(tareas::listar).post(tareas::crear))
        .route("/:id", 
            get(tareas::obtener)
                .put(tareas::actualizar)
                .delete(tareas::eliminar)
        )
}
```

### routes/mod.rs

```rust
use axum::Router;
use sqlx::PgPool;

mod tareas;

pub fn crear_rutas() -> Router<PgPool> {
    Router::new()
        .nest("/tareas", tareas::rutas())
}
```

---

## Main con PostgreSQL

### main.rs

```rust
use axum::Router;
use tower_http::{
    cors::CorsLayer,
    trace::TraceLayer,
};
use tracing_subscriber;

mod config;
mod db;
mod error;
mod handlers;
mod models;
mod routes;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Inicializar logging
    tracing_subscriber::fmt()
        .with_target(false)
        .compact()
        .init();
    
    tracing::info!("🚀 Iniciando API de Tareas...");
    
    // Crear pool de conexiones PostgreSQL
    let pool = db::crear_pool().await?;
    tracing::info!("✅ Conexión a PostgreSQL establecida");
    
    // Construir aplicación
    let app = Router::new()
        .merge(routes::crear_rutas())
        .layer(
            // Solo orígenes conocidos; permissive() acepta cualquier web
            CorsLayer::new()
                .allow_origin("http://localhost:5173".parse::<HeaderValue>()?)
                .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
                .allow_headers([header::CONTENT_TYPE]),
        )
        .layer(TraceLayer::new_for_http())
        .with_state(pool);
    
    // Iniciar servidor
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    tracing::info!("🌐 Servidor escuchando en http://localhost:3000");
    tracing::info!("📝 Endpoints:");
    tracing::info!("   GET    /tareas");
    tracing::info!("   POST   /tareas");
    tracing::info!("   GET    /tareas/:id");
    tracing::info!("   PUT    /tareas/:id");
    tracing::info!("   DELETE /tareas/:id");
    
    axum::serve(listener, app).await?;
    
    Ok(())
}
```

---

## Tests de Integración

### tests/api_tests.rs

```rust
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;

fn crear_app_test(pool: PgPool) -> axum::Router {
    axum::Router::new()
        .merge(proyecto_api_tareas::routes::crear_rutas())
        .with_state(pool)
}

// sqlx::test crea una base de datos temporal por test y aplica las migraciones
#[sqlx::test]
async fn test_crear_tarea(pool: PgPool) {
    let app = crear_app_test(pool);
    
    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/tareas")
                .header("Content-Type", "application/json")
                .body(Body::from(
                    json!({
                        "titulo": "Test tarea",
                        "descripcion": "Descripción de prueba"
                    }).to_string()
                ))
                .unwrap()
        )
        .await
        .unwrap();
    
    assert_eq!(response.status(), StatusCode::CREATED);
}

#[sqlx::test]
async fn test_listar_tareas(pool: PgPool) {
    let app = crear_app_test(pool);
    
    let response = app
        .oneshot(
            Request::builder()
                .uri("/tareas")
                .body(Body::empty())
                .unwrap()
        )
        .await
        .unwrap();
    
    assert_eq!(response.status(), StatusCode::OK);
}

#[sqlx::test]
async fn test_tarea_no_encontrada(pool: PgPool) {
    let app = crear_app_test(pool);
    
    let response = app
        .oneshot(
            Request::builder()
                .uri("/tareas/999")
                .body(Body::empty())
                .unwrap()
        )
        .await
        .unwrap();
    
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}
```

---

## Comandos Docker

```bash
# Ejecutar servidor con PostgreSQL
docker compose up -d --wait postgres
docker compose run --rm -p 127.0.0.1:3000:3000 rust-dev cargo run -p project-task-api

# Ejecutar tests
docker compose run --rm rust-dev cargo test -p project-task-api

# Ver la base de datos
docker compose exec postgres psql -U bootcamp -d tasks -c "\\d+ tasks"
docker compose exec postgres psql -U bootcamp -d tasks -c "SELECT * FROM tasks"
```

---

## Probar con curl

```bash
# Crear tarea
curl -X POST http://localhost:3000/tareas \
  -H "Content-Type: application/json" \
  -d '{"titulo": "Aprender Rust", "descripcion": "Completar bootcamp"}'

# Listar tareas
curl http://localhost:3000/tareas

# Listar solo completadas
curl "http://localhost:3000/tareas?completada=true"

# Obtener tarea
curl http://localhost:3000/tareas/1

# Actualizar tarea
curl -X PUT http://localhost:3000/tareas/1 \
  -H "Content-Type: application/json" \
  -d '{"completada": true}'

# Eliminar tarea
curl -X DELETE http://localhost:3000/tareas/1
```

---

## Resumen del Proyecto

| Componente | Archivo | Descripción |
|------------|---------|-------------|
| **Entrada** | main.rs | Inicialización y servidor |
| **Base de datos** | db.rs | Pool PostgreSQL con sqlx |
| **Modelos** | models/tarea.rs | Structs y DTOs |
| **Handlers** | handlers/tareas.rs | Lógica CRUD |
| **Rutas** | routes/tareas.rs | Definición endpoints |
| **Errores** | error.rs | Manejo centralizado |
| **Tests** | tests/api_tests.rs | Integración |

---

## 🎓 Conclusión de la Ruta Base

¡Felicitaciones! Has completado la **ruta base** (semanas 1-17) del bootcamp.

En 17 semanas has dominado:

- ✅ Fundamentos de Rust y Ownership
- ✅ Structs, Enums y Pattern Matching  
- ✅ Error Handling profesional
- ✅ Traits, Generics y Lifetimes
- ✅ Closures e Iteradores
- ✅ Smart Pointers y Concurrencia
- ✅ Async/Await con Tokio
- ✅ Testing y Documentación
- ✅ **APIs REST con Axum y PostgreSQL**

**¡Ahora eres un Rustacean profesional!** 🦀🎉
