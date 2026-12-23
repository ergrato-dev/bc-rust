# 📖 Proyecto Completo: API REST con PostgreSQL

## Arquitectura del Proyecto

Esta sección construye una API de **notas** de principio a fin. En el proyecto de la semana aplicarás la misma estructura a una API de **tareas**, con reglas distintas: úsala como referencia, no para copiarla.

Un proyecto API REST profesional tiene una estructura modular:

```text
api-notas/
├── Cargo.toml
├── src/
│   ├── main.rs              # Punto de entrada
│   ├── lib.rs               # Exportaciones públicas
│   ├── db.rs                # Conexión a PostgreSQL
│   ├── error.rs             # Manejo de errores
│   ├── routes/
│   │   ├── mod.rs
│   │   └── notas.rs        # Rutas de notas
│   ├── handlers/
│   │   ├── mod.rs
│   │   └── notas.rs        # Lógica de handlers
│   └── models/
│       ├── mod.rs
│       └── nota.rs         # Modelo Nota
├── migrations/
│   └── 001_create_notas.sql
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
name = "api-notas"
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

# Fechas: TIMESTAMPTZ se lee como OffsetDateTime
time = { version = "0.3", features = ["serde", "formatting", "parsing"] }

[dev-dependencies]
tower = { version = "0.5", features = ["util"] }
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
-- migrations/001_create_notas.sql
CREATE TABLE notas (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    titulo TEXT NOT NULL,
    descripcion TEXT,
    archivada BOOLEAN NOT NULL DEFAULT FALSE,
    creada_en TIMESTAMPTZ NOT NULL DEFAULT now(),
    actualizada_en TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- La descripción vive en la propia base de datos
COMMENT ON TABLE  notas                IS 'Notas gestionadas por la API';
COMMENT ON COLUMN notas.id             IS 'Identificador único, generado por la base de datos';
COMMENT ON COLUMN notas.titulo         IS 'Título obligatorio de la nota';
COMMENT ON COLUMN notas.descripcion    IS 'Descripción libre; NULL si no se indicó';
COMMENT ON COLUMN notas.archivada     IS 'true si está archivada, false si está activa';
COMMENT ON COLUMN notas.creada_en      IS 'Fecha y hora de creación, con zona horaria';
COMMENT ON COLUMN notas.actualizada_en IS 'Fecha y hora de la última modificación';

-- Índice para búsquedas por estado
CREATE INDEX IF NOT EXISTS idx_notas_archivada ON notas(archivada);
```

---

## Modelo con SQLx

### models/nota.rs

```rust
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use time::OffsetDateTime;

/// Nota almacenada en la base de datos
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Nota {
    pub id: i64,
    pub titulo: String,
    pub descripcion: Option<String>,
    pub archivada: bool,
    #[serde(with = "time::serde::rfc3339")]
    pub creada_en: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub actualizada_en: OffsetDateTime,
}

/// DTO para crear una nota
#[derive(Debug, Deserialize)]
pub struct CrearNota {
    pub titulo: String,
    pub descripcion: Option<String>,
}

/// DTO para actualizar una nota
#[derive(Debug, Deserialize)]
pub struct ActualizarNota {
    pub titulo: Option<String>,
    pub descripcion: Option<String>,
    pub archivada: Option<bool>,
}

/// Filtros de consulta
#[derive(Debug, Deserialize)]
pub struct FiltroNotas {
    pub archivada: Option<bool>,
    pub limite: Option<i64>,
    pub offset: Option<i64>,
}
```

---

## Repositorio de Datos

### handlers/notas.rs - Operaciones CRUD

```rust,ignore
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
};
use sqlx::PgPool;

use crate::models::nota::{ActualizarNota, CrearNota, FiltroNotas, Nota};
use crate::error::ApiError;

type Result<T> = std::result::Result<T, ApiError>;

/// GET /notas - Listar todas las notas
pub async fn listar(
    State(pool): State<PgPool>,
    Query(filtro): Query<FiltroNotas>,
) -> Result<Json<Vec<Nota>>> {
    let limite = filtro.limite.unwrap_or(100).clamp(1, 100);
    let offset = filtro.offset.unwrap_or(0).max(0);
    
    let notas = match filtro.archivada {
        Some(archivada) => {
            sqlx::query_as::<_, Nota>(
                "SELECT * FROM notas WHERE archivada = $1 ORDER BY id DESC LIMIT $2 OFFSET $3"
            )
            .bind(archivada)
            .bind(limite)
            .bind(offset)
            .fetch_all(&pool)
            .await?
        }
        None => {
            sqlx::query_as::<_, Nota>(
                "SELECT * FROM notas ORDER BY id DESC LIMIT $1 OFFSET $2"
            )
            .bind(limite)
            .bind(offset)
            .fetch_all(&pool)
            .await?
        }
    };
    
    Ok(Json(notas))
}

/// GET /notas/{id} - Obtener una nota
pub async fn obtener(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<Json<Nota>> {
    let nota = sqlx::query_as::<_, Nota>(
        "SELECT * FROM notas WHERE id = $1"
    )
    .bind(id)
    .fetch_optional(&pool)
    .await?
    .ok_or(ApiError::NotFound(format!("Nota {} no encontrada", id)))?;
    
    Ok(Json(nota))
}

/// POST /notas - Crear nueva nota
pub async fn crear(
    State(pool): State<PgPool>,
    Json(datos): Json<CrearNota>,
) -> Result<(StatusCode, Json<Nota>)> {
    // Validación
    if datos.titulo.trim().is_empty() {
        return Err(ApiError::Validacion("Título es requerido".into()));
    }
    
    // RETURNING devuelve la fila creada sin una segunda consulta
    let nota = sqlx::query_as::<_, Nota>(
        "INSERT INTO notas (titulo, descripcion) VALUES ($1, $2) RETURNING *"
    )
    .bind(&datos.titulo)
    .bind(&datos.descripcion)
    .fetch_one(&pool)
    .await?;

    Ok((StatusCode::CREATED, Json(nota)))
}

/// PUT /notas/{id} - Actualizar nota
pub async fn actualizar(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    Json(datos): Json<ActualizarNota>,
) -> Result<Json<Nota>> {
    // COALESCE conserva el valor actual de los campos no enviados
    let nota = sqlx::query_as::<_, Nota>(
        "UPDATE notas SET titulo = COALESCE($1, titulo), descripcion = COALESCE($2, descripcion), archivada = COALESCE($3, archivada), actualizada_en = now() WHERE id = $4 RETURNING *"
    )
    .bind(&datos.titulo)
    .bind(&datos.descripcion)
    .bind(datos.archivada)
    .bind(id)
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| ApiError::NotFound(format!("Nota {} no encontrada", id)))?;

    Ok(Json(nota))
}

/// DELETE /notas/{id} - Eliminar nota
pub async fn eliminar(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<StatusCode> {
    let resultado = sqlx::query("DELETE FROM notas WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await?;
    
    if resultado.rows_affected() == 0 {
        return Err(ApiError::NotFound(format!("Nota {} no encontrada", id)));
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

### routes/notas.rs

```rust,ignore
use axum::{
    routing::get,
    Router,
};
use sqlx::PgPool;

use crate::handlers::notas;

pub fn rutas() -> Router<PgPool> {
    Router::new()
        .route("/", get(notas::listar).post(notas::crear))
        .route("/{id}", 
            get(notas::obtener)
                .put(notas::actualizar)
                .delete(notas::eliminar)
        )
}
```

### routes/mod.rs

```rust,ignore
use axum::Router;
use sqlx::PgPool;

mod notas;

pub fn crear_rutas() -> Router<PgPool> {
    Router::new()
        .nest("/notas", notas::rutas())
}
```

---

## Main con PostgreSQL

### main.rs

```rust,ignore
use axum::{
    http::{header, HeaderValue, Method},
    Router,
};
use tower_http::{
    cors::CorsLayer,
    trace::TraceLayer,
};

// Los módulos están en lib.rs para que tests/ también los use
use api_notas::{db, routes};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Inicializar logging
    tracing_subscriber::fmt()
        .with_target(false)
        .compact()
        .init();
    
    tracing::info!("🚀 Iniciando API de Notas...");
    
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
    tracing::info!("   GET    /notas");
    tracing::info!("   POST   /notas");
    tracing::info!("   GET    /notas/{{id}}");
    tracing::info!("   PUT    /notas/{{id}}");
    tracing::info!("   DELETE /notas/{{id}}");
    
    axum::serve(listener, app).await?;
    
    Ok(())
}
```

---

## Tests de Integración

### tests/api_tests.rs

```rust,ignore
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use serde_json::json;
use sqlx::PgPool;
use tower::ServiceExt;

fn crear_app_test(pool: PgPool) -> axum::Router {
    axum::Router::new()
        .merge(api_notas::routes::crear_rutas())
        .with_state(pool)
}

// sqlx::test crea una base de datos temporal por test y aplica las migraciones
#[sqlx::test]
async fn test_crear_nota(pool: PgPool) {
    let app = crear_app_test(pool);
    
    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/notas")
                .header("Content-Type", "application/json")
                .body(Body::from(
                    json!({
                        "titulo": "Test nota",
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
async fn test_listar_notas(pool: PgPool) {
    let app = crear_app_test(pool);
    
    let response = app
        .oneshot(
            Request::builder()
                .uri("/notas")
                .body(Body::empty())
                .unwrap()
        )
        .await
        .unwrap();
    
    assert_eq!(response.status(), StatusCode::OK);
}

#[sqlx::test]
async fn test_nota_no_encontrada(pool: PgPool) {
    let app = crear_app_test(pool);
    
    let response = app
        .oneshot(
            Request::builder()
                .uri("/notas/999")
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
docker compose run --rm -p 127.0.0.1:3000:3000 rust-dev cargo run -p api-notas

# Ejecutar tests
docker compose run --rm rust-dev cargo test -p api-notas

# Ver la base de datos
docker compose exec postgres psql -U bootcamp -d tasks -c "\\d+ tasks"
docker compose exec postgres psql -U bootcamp -d tasks -c "SELECT * FROM tasks"
```

---

## Probar con curl

```bash
# Crear nota
curl -X POST http://localhost:3000/notas \
  -H "Content-Type: application/json" \
  -d '{"titulo": "Aprender Rust", "descripcion": "Completar bootcamp"}'

# Listar notas
curl http://localhost:3000/notas

# Listar solo archivadas
curl "http://localhost:3000/notas?archivada=true"

# Obtener nota
curl http://localhost:3000/notas/1

# Actualizar nota
curl -X PUT http://localhost:3000/notas/1 \
  -H "Content-Type: application/json" \
  -d '{"archivada": true}'

# Eliminar nota
curl -X DELETE http://localhost:3000/notas/1
```

---

## Resumen del Proyecto

| Componente | Archivo | Descripción |
|------------|---------|-------------|
| **Entrada** | main.rs | Inicialización y servidor |
| **Base de datos** | db.rs | Pool PostgreSQL con sqlx |
| **Modelos** | models/nota.rs | Structs y DTOs |
| **Handlers** | handlers/notas.rs | Lógica CRUD |
| **Rutas** | routes/notas.rs | Definición endpoints |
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
