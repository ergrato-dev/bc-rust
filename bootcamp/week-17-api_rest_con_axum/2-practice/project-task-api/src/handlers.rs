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
    // Never trust client-provided sizes: cap them on the server
    let limit = filters.limit.unwrap_or(MAX_LIMIT).clamp(1, MAX_LIMIT);
    let offset = filters.offset.unwrap_or(0).max(0);

    let tasks = match filters.completed {
        Some(completed) => {
            sqlx::query_as::<_, Task>(
                "SELECT id, title, description, completed, created_at, updated_at FROM tasks WHERE completed = $1 ORDER BY id DESC LIMIT $2 OFFSET $3",
            )
            .bind(completed)
            .bind(limit)
            .bind(offset)
            .fetch_all(&pool)
            .await?
        }
        None => {
            sqlx::query_as::<_, Task>(
                "SELECT id, title, description, completed, created_at, updated_at FROM tasks ORDER BY id DESC LIMIT $1 OFFSET $2",
            )
            .bind(limit)
            .bind(offset)
            .fetch_all(&pool)
            .await?
        }
    };

    Ok(Json(tasks))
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
    let task = sqlx::query_as::<_, Task>("SELECT id, title, description, completed, created_at, updated_at FROM tasks WHERE id = $1")
        .bind(id)
        .fetch_optional(&pool)
        .await?
        .ok_or_else(|| ApiError::NotFound(format!("Task {} not found", id)))?;

    Ok(Json(task))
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
    validate_title(&data.title)?;

    let task = sqlx::query_as::<_, Task>(
        "INSERT INTO tasks (title, description) VALUES ($1, $2) RETURNING id, title, description, completed, created_at, updated_at",
    )
    .bind(&data.title)
    .bind(&data.description)
    .fetch_one(&pool)
    .await?;

    Ok((StatusCode::CREATED, Json(task)))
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
    if let Some(title) = &data.title {
        validate_title(title)?;
    }

    // COALESCE keeps the current value of every field that was not sent
    let task = sqlx::query_as::<_, Task>(
        "UPDATE tasks SET title = COALESCE($1, title), description = COALESCE($2, description), completed = COALESCE($3, completed), updated_at = now() WHERE id = $4 RETURNING id, title, description, completed, created_at, updated_at",
    )
    .bind(&data.title)
    .bind(&data.description)
    .bind(data.completed)
    .bind(id)
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| ApiError::NotFound(format!("Task {} not found", id)))?;

    Ok(Json(task))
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
    let result = sqlx::query("DELETE FROM tasks WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(ApiError::NotFound(format!("Task {} not found", id)));
    }

    Ok(StatusCode::NO_CONTENT)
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
    let total: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM tasks")
        .fetch_one(&pool)
        .await?;

    let completed_count: (i64,) =
        sqlx::query_as("SELECT COUNT(*) FROM tasks WHERE completed = TRUE")
            .fetch_one(&pool)
            .await?;

    Ok(Json(TaskStats {
        total: total.0,
        completed: completed_count.0,
        pending: total.0 - completed_count.0,
    }))
}

/// Title rules shared by create and update
fn validate_title(title: &str) -> Result<()> {
    if title.trim().is_empty() {
        return Err(ApiError::Validation("Title is required".into()));
    }

    if title.chars().count() > 200 {
        return Err(ApiError::Validation(
            "Title cannot exceed 200 characters".into(),
        ));
    }

    Ok(())
}
