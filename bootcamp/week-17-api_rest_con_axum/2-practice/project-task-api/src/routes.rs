//! API Routes Definition

use axum::{routing::get, Router};
use sqlx::PgPool;

use crate::handlers;

/// Create API router
pub fn create_routes() -> Router<PgPool> {
    // TODO: connect the six handlers:
    //   /tasks        GET list_tasks, POST create_task
    //   /tasks/stats  GET get_stats
    //   /tasks/{id}   GET get_task, PUT update_task, DELETE delete_task
    Router::new()
}
