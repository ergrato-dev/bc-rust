//! Task API Handlers

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
};
use sqlx::PgPool;

use crate::error::{ApiError, Result};
use crate::models::{CreateTask, Task, TaskFilters, TaskStats, UpdateTask};

/// Maximum number of tasks returned by a single request
const MAX_LIMIT: i64 = 100;

/// List all tasks
///
/// Gets a list of tasks with support for filters and pagination.
#[utoipa::path(
    get,
    path = "/tasks",
    params(
        ("completed" = Option<bool>, Query, description = "Filter by completion status"),
        ("limit" = Option<i64>, Query, description = "Result limit, from 1 to 100 (default: 100)"),
        ("offset" = Option<i64>, Query, description = "Offset for pagination (default: 0)")
    ),
    responses(
        (status = 200, description = "List of tasks", body = Vec<Task>),
        (status = 500, description = "Internal error", body = crate::models::ErrorResponse)
    ),
    tag = "Tasks"
)]
pub async fn list_tasks(
    State(pool): State<PgPool>,
    Query(filters): Query<TaskFilters>,
) -> Result<Json<Vec<Task>>> {
    todo!("Cap limit to 1..=MAX_LIMIT and offset to 0 or more; newest first")
}

/// Get a task by ID
///
/// Returns details of a specific task.
#[utoipa::path(
    get,
    path = "/tasks/{id}",
    params(
        ("id" = i64, Path, description = "Task ID")
    ),
    responses(
        (status = 200, description = "Task found", body = Task),
        (status = 404, description = "Task not found", body = crate::models::ErrorResponse)
    ),
    tag = "Tasks"
)]
pub async fn get_task(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<Json<Task>> {
    todo!("fetch_optional, and NotFound if there is no row")
}

/// Create a new task
///
/// Creates a task with the provided title.
#[utoipa::path(
    post,
    path = "/tasks",
    request_body = CreateTask,
    responses(
        (status = 201, description = "Task created successfully", body = Task),
        (status = 400, description = "Validation error", body = crate::models::ErrorResponse)
    ),
    tag = "Tasks"
)]
pub async fn create_task(
    State(pool): State<PgPool>,
    Json(data): Json<CreateTask>,
) -> Result<(StatusCode, Json<Task>)> {
    todo!("Validate the title, then INSERT ... RETURNING with bind parameters; 201")
}

/// Update an existing task
///
/// Updates one or more fields of a task.
#[utoipa::path(
    put,
    path = "/tasks/{id}",
    params(
        ("id" = i64, Path, description = "ID of the task to update")
    ),
    request_body = UpdateTask,
    responses(
        (status = 200, description = "Task updated", body = Task),
        (status = 400, description = "Validation error", body = crate::models::ErrorResponse),
        (status = 404, description = "Task not found", body = crate::models::ErrorResponse)
    ),
    tag = "Tasks"
)]
pub async fn update_task(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    Json(data): Json<UpdateTask>,
) -> Result<Json<Task>> {
    todo!("COALESCE keeps the fields that were not sent; also set updated_at")
}

/// Delete a task
///
/// Permanently removes a task from the database.
#[utoipa::path(
    delete,
    path = "/tasks/{id}",
    params(
        ("id" = i64, Path, description = "ID of the task to delete")
    ),
    responses(
        (status = 204, description = "Task deleted successfully"),
        (status = 404, description = "Task not found", body = crate::models::ErrorResponse)
    ),
    tag = "Tasks"
)]
pub async fn delete_task(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<StatusCode> {
    todo!("204, or NotFound if rows_affected() is 0")
}

/// Get task statistics
///
/// Returns total count, completed and pending tasks.
#[utoipa::path(
    get,
    path = "/tasks/stats",
    responses(
        (status = 200, description = "Task statistics", body = TaskStats)
    ),
    tag = "Statistics"
)]
pub async fn get_stats(State(pool): State<PgPool>) -> Result<Json<TaskStats>> {
    todo!("Total, completed and pending tasks")
}

/// Title rules shared by create and update
fn validate_title(title: &str) -> Result<()> {
    todo!("Required (not only spaces) and 200 characters at most")
}
