use crate::errors::AppError;
use crate::models::{CreateTaskRequest, Task, UpdateTaskRequest};
use crate::storage::Storage;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use std::sync::Arc;

pub async fn list_tasks(State(storage): State<Arc<Storage>>) -> impl IntoResponse {
    let tasks = storage.list();
    Json(tasks)
}

pub async fn get_task(
    State(storage): State<Arc<Storage>>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    match storage.get(&id) {
        Some(task) => Ok(Json(task)),
        None => Err(AppError::NotFound(format!("Task {} not found", id))),
    }
}

pub async fn create_task(
    State(storage): State<Arc<Storage>>,
    Json(req): Json<CreateTaskRequest>,
) -> Result<impl IntoResponse, AppError> {
    if req.title.is_empty() {
        return Err(AppError::BadRequest("Title is required".to_string()));
    }
    let task = Task::new(req.title, req.description.unwrap_or_default());
    storage.create(task.clone());
    Ok((StatusCode::CREATED, Json(task)))
}

pub async fn update_task(
    State(storage): State<Arc<Storage>>,
    Path(id): Path<String>,
    Json(req): Json<UpdateTaskRequest>,
) -> Result<impl IntoResponse, AppError> {
    match storage.update(&id, req.title, req.description, req.status) {
        Some(task) => Ok(Json(task)),
        None => Err(AppError::NotFound(format!("Task {} not found", id))),
    }
}

pub async fn delete_task(
    State(storage): State<Arc<Storage>>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    if storage.delete(&id) {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(AppError::NotFound(format!("Task {} not found", id)))
    }
}
