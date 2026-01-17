use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use crate::errors::ApiError;
use crate::models::{AppState, CreateUser, UpdateUser, User};
use crate::utils::parse_uuid;
use validator::Validate;

pub async fn create_user(
    State(state): State<AppState>,
    Json(payload): Json<CreateUser>,
) -> Result<impl IntoResponse, ApiError> {
    // Valid payload
    payload
        .validate()
        .map_err(|e| ApiError::ValidationError(e.to_string()))?;

    let user = User {
        id: uuid::Uuid::new_v4(),
        name: payload.name,
        email: payload.email,
        age: payload.age,
    };

    // Insert user
    state.repo.create_user(user.clone()).await?;

    // 201 (CREATED) and user
    Ok((StatusCode::CREATED, Json(user)))
}

pub async fn get_user(
    State(state): State<AppState>,
    Path(user_id_str): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    let user_id = parse_uuid(&user_id_str)?;
    let user = state.repo.get_user(user_id).await?;
    Ok((StatusCode::OK, Json(user)))
}

pub async fn update_user(
    State(state): State<AppState>,
    Path(user_id_str): Path<String>,
    Json(payload): Json<UpdateUser>,
) -> Result<impl IntoResponse, ApiError> {
    let user_id = parse_uuid(&user_id_str)?;

    // Valid payload
    payload
        .validate()
        .map_err(|e| ApiError::ValidationError(e.to_string()))?;

    let updated_user = state.repo.update_user(user_id, payload).await?;
    Ok((StatusCode::OK, Json(updated_user)))
}

pub async fn delete_user(
    State(state): State<AppState>,
    Path(user_id_str): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    let user_id = parse_uuid(&user_id_str)?;
    state.repo.delete_user(user_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn list_users(
    State(state): State<AppState>,
) -> Result<impl IntoResponse, ApiError> {
    let users = state.repo.list_users().await?;
    Ok((StatusCode::OK, Json(users)))
}
