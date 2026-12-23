# 📝 Task API Project

Bootcamp final project: Complete REST API with PostgreSQL for task management.

## 🎯 Objectives

- Build a functional REST API
- PostgreSQL persistence
- Data validation
- Robust error handling
- Integration tests
- **OpenAPI documentation with Swagger UI**

---

## 📚 API Documentation

The API includes interactive documentation with **Swagger UI**:

- **Swagger UI**: http://localhost:3000/swagger-ui
- **OpenAPI JSON**: http://localhost:3000/api-docs/openapi.json

### Features

- Auto-generated documentation with `utoipa`
- Interactive interface to test endpoints
- Documented request/response schemas
- Examples included for each endpoint

---

## 🏗️ Architecture

```
project-task-api/
├── Cargo.toml
├── src/
│   ├── main.rs        # Entry point + OpenAPI
│   ├── lib.rs         # Module exports
│   ├── db.rs          # PostgreSQL Pool
│   ├── error.rs       # Error types
│   ├── models.rs      # Structs + ToSchema
│   ├── handlers.rs    # Handlers + utoipa::path
│   └── routes.rs      # Route definitions
└── tests/
    └── api_tests.rs   # Integration tests
```

---

## 🛠️ Pasos

`db.rs`, `models.rs`, `main.rs` (con CORS y Swagger), la migración y los tests ya están completos. Completa, en este orden:

1. `into_response` en `src/error.rs`
2. Las rutas de `src/routes.rs`
3. `validate_title` y `create_task` en `src/handlers.rs`
4. `get_task`, `list_tasks`, `update_task` y `delete_task`
5. `get_stats`

Usa siempre parámetros (`$1`, `$2`) en las consultas: nunca construyas SQL con `format!`.

Los tests necesitan PostgreSQL; `docker compose up -d postgres` lo levanta. Mientras faltan rutas, un test que espera 404 puede pasar sin que hayas escrito nada.

---

## 📊 Endpoints

| Method | Route          | Description          |
| ------ | -------------- | -------------------- |
| GET    | /tasks         | List all             |
| POST   | /tasks         | Create new task      |
| GET    | /tasks/{id}     | Get by ID            |
| PUT    | /tasks/{id}     | Update task          |
| DELETE | /tasks/{id}     | Delete task          |
| GET    | /tasks/stats   | Statistics           |
| GET    | /swagger-ui    | 📚 Documentation     |

### 🔍 Filters (Query Parameters)

| Parameter  | Type   | Description             |
| ---------- | ------ | ----------------------- |
| completed  | bool   | Filter by status        |
| limit      | int    | Maximum results         |
| offset     | int    | Skip N results          |

---

## 🚀 Ejecución

### Con Docker Compose

```bash
# Desde la raíz del proyecto
docker compose run --rm -p 3000:3000 rust-dev \
    cargo run -p project-task-api
```

### Local

```bash
cargo run -p project-task-api
```

El servidor iniciará en `http://localhost:3000`.

---

## 📝 Ejemplos de Uso

### Create a task

```bash
curl -X POST http://localhost:3000/tasks \
  -H "Content-Type: application/json" \
  -d '{
    "title": "Learn Rust",
    "description": "Complete the bootcamp"
  }'
```

**Response (201 Created):**
```json
{
  "id": 1,
  "title": "Learn Rust",
  "description": "Complete the bootcamp",
  "completed": false,
  "created_at": "2025-01-15T10:30:00Z",
  "updated_at": "2025-01-15T10:30:00Z"
}
```

### List all tasks

```bash
curl http://localhost:3000/tasks
```

### List only pending

```bash
curl "http://localhost:3000/tasks?completed=false"
```

### List with pagination

```bash
curl "http://localhost:3000/tasks?limit=10&offset=0"
```

### Get task by ID

```bash
curl http://localhost:3000/tasks/1
```

### Update a task

```bash
curl -X PUT http://localhost:3000/tasks/1 \
  -H "Content-Type: application/json" \
  -d '{
    "title": "Learn Advanced Rust",
    "completed": true
  }'
```

### Delete a task

```bash
curl -X DELETE http://localhost:3000/tasks/1
```

### View statistics

```bash
curl http://localhost:3000/tasks/stats
```

**Response:**
```json
{
  "total": 10,
  "completed": 3,
  "pending": 7
}
```

---

## ✅ Tests

### Run all tests

```bash
# With Docker Compose
docker compose run --rm rust-dev \
    cargo test -p project-task-api

# Local
cargo test -p project-task-api
```

### Run specific test

```bash
cargo test -p project-task-api test_create_task_success
```

### Show test output

```bash
cargo test -p project-task-api -- --nocapture
```

---

## 🗄️ Database

The project uses PostgreSQL. The connection comes from the `DATABASE_URL`
variable, already set inside the `rust-dev` container.

```bash
docker compose up -d --wait postgres
docker compose run --rm -p 127.0.0.1:3000:3000 rust-dev cargo run -p project-task-api
docker compose run --rm rust-dev cargo test -p project-task-api
```

- Schema: [`migrations/0001_create_tasks.sql`](migrations/0001_create_tasks.sql),
  applied on startup. Every table and column has its `COMMENT ON`, and a test checks it.
- Tests: `sqlx::test` creates one temporary database per test.
- CORS: allowed origins in `ALLOWED_ORIGINS`, comma separated
  (default `http://localhost:5173`).

---

## 🔧 Dependencies

| Crate               | Version | Purpose                  |
| ------------------- | ------- | ------------------------ |
| axum                | 0.8     | Web framework            |
| tokio               | 1       | Async runtime            |
| sqlx                | 0.9     | PostgreSQL database      |
| serde               | 1       | JSON serialization       |
| tower-http          | 0.6     | Middleware (CORS, trace) |
| tracing             | 0.1     | Logging                  |
| thiserror           | 2       | Typed errors             |
| **utoipa**          | **5**   | **OpenAPI/Swagger**      |
| **utoipa-swagger-ui** | **9** | **Swagger UI**           |

---

## 📁 Code Structure

### `db.rs` - Database Connection

```rust
pub async fn create_pool() -> Result<PgPool, Box<dyn Error>> {
    // Creates connection pool and runs migrations
}
```

### `models.rs` - Data Structures

```rust
pub struct Task { ... }           // Main entity
pub struct CreateTask { ... }      // DTO for creation
pub struct UpdateTask { ... }      // DTO for update
pub struct TaskFilters { ... }     // Query parameters
pub struct TaskStats { ... }       // Stats response
```

### `handlers.rs` - Business Logic

```rust
pub async fn list_tasks(...) -> Result<Json<Vec<Task>>, ApiError>
pub async fn create_task(...) -> Result<(StatusCode, Json<Task>), ApiError>
pub async fn get_task(...) -> Result<Json<Task>, ApiError>
pub async fn update_task(...) -> Result<Json<Task>, ApiError>
pub async fn delete_task(...) -> Result<StatusCode, ApiError>
pub async fn get_stats(...) -> Result<Json<TaskStats>, ApiError>
```

### `error.rs` - Error Handling

```rust
pub enum ApiError {
    NotFound(String),
    Validation(String),
    Database(String),
    Internal(String),
}
```

---

## 🎓 Applied Concepts

| Week | Concept                  | Application                     |
| ---- | ------------------------ | ------------------------------- |
| 2    | Ownership                | Pool shared with Arc            |
| 5    | Error Handling           | Result, thiserror, ApiError     |
| 8    | Traits                   | FromRow, Serialize, Deserialize |
| 9    | Generics                 | Json<T>, State<T>               |
| 11   | Closures                 | Async handlers                  |
| 13   | Concurrency              | Tokio tasks                     |
| 14   | Async/Await              | Entire project                  |
| 15   | Testing                  | Integration tests               |

---

## 📋 Evaluation Rubric

See [RUBRICA_EVALUACION.md](../../RUBRICA_EVALUACION.md) for project evaluation criteria.

---

## 🚀 Suggested Extensions

1. **Authentication**: JWT with headers
2. **Categories**: Many-to-many relationship
3. **Priorities**: Enum with ordering
4. **Deadlines**: Deadline field
5. **Search**: Full-text search
6. **Export**: Generate CSV/JSON

---

**Congratulations on completing the bootcamp! 🦀🎉**
