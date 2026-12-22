//! Integration tests for Task API
//!
//! Each test gets its own temporary database, created by `sqlx::test` from
//! `DATABASE_URL` with the migrations applied.

use axum::{
    body::Body,
    http::{Request, StatusCode},
    Router,
};
use project_task_api::{models::Task, routes};
use serde_json::json;
use sqlx::PgPool;
use tower::ServiceExt;
use tower_http::trace::TraceLayer;

/// Helper to create test application
fn create_app(pool: PgPool) -> Router {
    Router::new()
        .merge(routes::create_routes())
        .layer(TraceLayer::new_for_http())
        .with_state(pool)
}

/// Helper to make requests
async fn request(app: Router, method: &str, uri: &str, body: Option<serde_json::Value>) -> (StatusCode, String) {
    let body = match body {
        Some(json) => Body::from(serde_json::to_string(&json).unwrap()),
        None => Body::empty(),
    };

    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .body(body)
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    let status = response.status();
    let body = axum::body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .unwrap();
    let body = String::from_utf8(body.to_vec()).unwrap();

    (status, body)
}

// ============================================================
// Creation Tests
// ============================================================

#[sqlx::test]
async fn test_create_task_success(pool: PgPool) {
    let app = create_app(pool);

    let (status, body) = request(
        app,
        "POST",
        "/tasks",
        Some(json!({
            "title": "My first task",
            "description": "Test description"
        })),
    )
    .await;

    assert_eq!(status, StatusCode::CREATED);

    let task: Task = serde_json::from_str(&body).unwrap();
    assert_eq!(task.title, "My first task");
    assert_eq!(task.description, Some("Test description".to_string()));
    assert!(!task.completed);
    assert!(task.id > 0);
}

#[sqlx::test]
async fn test_create_task_without_description(pool: PgPool) {
    let app = create_app(pool);

    let (status, body) = request(
        app,
        "POST",
        "/tasks",
        Some(json!({
            "title": "Task without description"
        })),
    )
    .await;

    assert_eq!(status, StatusCode::CREATED);

    let task: Task = serde_json::from_str(&body).unwrap();
    assert_eq!(task.title, "Task without description");
    assert!(task.description.is_none());
}

#[sqlx::test]
async fn test_create_task_empty_title(pool: PgPool) {
    let app = create_app(pool);

    let (status, _body) = request(
        app,
        "POST",
        "/tasks",
        Some(json!({
            "title": ""
        })),
    )
    .await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[sqlx::test]
async fn test_create_task_whitespace_only_title(pool: PgPool) {
    let app = create_app(pool);

    let (status, _body) = request(
        app,
        "POST",
        "/tasks",
        Some(json!({
            "title": "   "
        })),
    )
    .await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
}

// ============================================================
// Read Tests
// ============================================================

#[sqlx::test]
async fn test_list_tasks_empty(pool: PgPool) {
    let app = create_app(pool);

    let (status, body) = request(app, "GET", "/tasks", None).await;

    assert_eq!(status, StatusCode::OK);

    let tasks: Vec<Task> = serde_json::from_str(&body).unwrap();
    assert!(tasks.is_empty());
}

#[sqlx::test]
async fn test_create_and_get_task(pool: PgPool) {
    let app = create_app(pool);

    // Create task
    let (status, body) = request(
        app.clone(),
        "POST",
        "/tasks",
        Some(json!({
            "title": "Task to get"
        })),
    )
    .await;

    assert_eq!(status, StatusCode::CREATED);
    let task: Task = serde_json::from_str(&body).unwrap();
    let id = task.id;

    // Get task
    let (status, body) = request(app, "GET", &format!("/tasks/{}", id), None).await;

    assert_eq!(status, StatusCode::OK);
    let retrieved_task: Task = serde_json::from_str(&body).unwrap();
    assert_eq!(retrieved_task.id, id);
    assert_eq!(retrieved_task.title, "Task to get");
}

#[sqlx::test]
async fn test_get_task_not_found(pool: PgPool) {
    let app = create_app(pool);

    let (status, _body) = request(app, "GET", "/tasks/999999", None).await;

    assert_eq!(status, StatusCode::NOT_FOUND);
}

// ============================================================
// Update Tests
// ============================================================

#[sqlx::test]
async fn test_update_task_title(pool: PgPool) {
    let app = create_app(pool);

    // Create task
    let (_, body) = request(
        app.clone(),
        "POST",
        "/tasks",
        Some(json!({
            "title": "Original title"
        })),
    )
    .await;

    let task: Task = serde_json::from_str(&body).unwrap();
    let id = task.id;

    // Update title
    let (status, body) = request(
        app,
        "PUT",
        &format!("/tasks/{}", id),
        Some(json!({
            "title": "Updated title"
        })),
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    let updated_task: Task = serde_json::from_str(&body).unwrap();
    assert_eq!(updated_task.title, "Updated title");
}

#[sqlx::test]
async fn test_update_task_complete(pool: PgPool) {
    let app = create_app(pool);

    // Create task
    let (_, body) = request(
        app.clone(),
        "POST",
        "/tasks",
        Some(json!({
            "title": "Task to complete"
        })),
    )
    .await;

    let task: Task = serde_json::from_str(&body).unwrap();
    let id = task.id;
    assert!(!task.completed);

    // Mark as completed
    let (status, body) = request(
        app,
        "PUT",
        &format!("/tasks/{}", id),
        Some(json!({
            "completed": true
        })),
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    let updated_task: Task = serde_json::from_str(&body).unwrap();
    assert!(updated_task.completed);
}

#[sqlx::test]
async fn test_update_task_not_found(pool: PgPool) {
    let app = create_app(pool);

    let (status, _body) = request(
        app,
        "PUT",
        "/tasks/999999",
        Some(json!({
            "title": "New title"
        })),
    )
    .await;

    assert_eq!(status, StatusCode::NOT_FOUND);
}

// ============================================================
// Delete Tests
// ============================================================

#[sqlx::test]
async fn test_delete_task(pool: PgPool) {
    let app = create_app(pool);

    // Create task
    let (_, body) = request(
        app.clone(),
        "POST",
        "/tasks",
        Some(json!({
            "title": "Task to delete"
        })),
    )
    .await;

    let task: Task = serde_json::from_str(&body).unwrap();
    let id = task.id;

    // Delete task
    let (status, _body) = request(app.clone(), "DELETE", &format!("/tasks/{}", id), None).await;

    assert_eq!(status, StatusCode::NO_CONTENT);

    // Verify it no longer exists
    let (status, _body) = request(app, "GET", &format!("/tasks/{}", id), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn test_delete_task_not_found(pool: PgPool) {
    let app = create_app(pool);

    let (status, _body) = request(app, "DELETE", "/tasks/999999", None).await;

    assert_eq!(status, StatusCode::NOT_FOUND);
}

// ============================================================
// Filter Tests
// ============================================================

#[sqlx::test]
async fn test_filter_completed_tasks(pool: PgPool) {
    let app = create_app(pool);

    // Create task
    let (_, body) = request(
        app.clone(),
        "POST",
        "/tasks",
        Some(json!({
            "title": "Completed task for filter"
        })),
    )
    .await;

    let task: Task = serde_json::from_str(&body).unwrap();
    let id = task.id;

    // Mark as completed
    let _ = request(
        app.clone(),
        "PUT",
        &format!("/tasks/{}", id),
        Some(json!({
            "completed": true
        })),
    )
    .await;

    // Filter completed
    let (status, body) = request(app, "GET", "/tasks?completed=true", None).await;

    assert_eq!(status, StatusCode::OK);
    let tasks: Vec<Task> = serde_json::from_str(&body).unwrap();

    // All must be completed
    for task in &tasks {
        assert!(task.completed);
    }
}

#[sqlx::test]
async fn test_filter_tasks_limit(pool: PgPool) {
    let app = create_app(pool);

    // Create several tasks
    for i in 0..5 {
        let _ = request(
            app.clone(),
            "POST",
            "/tasks",
            Some(json!({
                "title": format!("Limit task {}", i)
            })),
        )
        .await;
    }

    // Filter with limit
    let (status, body) = request(app, "GET", "/tasks?limit=3", None).await;

    assert_eq!(status, StatusCode::OK);
    let tasks: Vec<Task> = serde_json::from_str(&body).unwrap();

    assert!(tasks.len() <= 3);
}

// ============================================================
// Statistics Tests
// ============================================================

#[sqlx::test]
async fn test_statistics(pool: PgPool) {
    let app = create_app(pool);

    let (status, body) = request(app, "GET", "/tasks/stats", None).await;

    assert_eq!(status, StatusCode::OK);

    let stats: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert!(stats.get("total").is_some());
    assert!(stats.get("completed").is_some());
    assert!(stats.get("pending").is_some());
}

#[sqlx::test]
async fn test_limit_is_capped(pool: PgPool) {
    sqlx::query("INSERT INTO tasks (title) SELECT 'Task ' || n FROM generate_series(1, 150) AS n")
        .execute(&pool)
        .await
        .unwrap();

    for uri in ["/tasks?limit=100000", "/tasks?limit=-1&offset=-5"] {
        let (status, body) = request(create_app(pool.clone()), "GET", uri, None).await;
        let tasks: Vec<Task> = serde_json::from_str(&body).unwrap();

        assert_eq!(status, StatusCode::OK);
        assert!((1..=100).contains(&tasks.len()));
    }
}

// ============================================================
// Schema Tests
// ============================================================

/// Every table and column must be documented inside the database itself
#[sqlx::test]
async fn test_schema_is_documented(pool: PgPool) {
    let missing: Vec<String> = sqlx::query_scalar(
        "SELECT c.relname || COALESCE('.' || a.attname, '')
         FROM pg_class c
         JOIN pg_namespace n ON n.oid = c.relnamespace AND n.nspname = 'public'
         LEFT JOIN LATERAL (
             SELECT 0::int2 AS attnum, NULL::name AS attname
             UNION ALL
             SELECT attnum, attname FROM pg_attribute
             WHERE attrelid = c.oid AND attnum > 0 AND NOT attisdropped
         ) a ON TRUE
         WHERE c.relkind = 'r'
           AND c.relname <> '_sqlx_migrations'
           AND NOT EXISTS (
               SELECT 1 FROM pg_description d
               WHERE d.objoid = c.oid AND d.classoid = 'pg_class'::regclass AND d.objsubid = a.attnum
           )",
    )
    .fetch_all(&pool)
    .await
    .unwrap();

    assert!(missing.is_empty(), "Missing COMMENT ON: {missing:?}");
}
