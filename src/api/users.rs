use axum::{
    Form,
    extract::{Path, State},
    response::Redirect,
};
use sqlx::SqlitePool;

use crate::{
    api_responses::{
        ApiError::{self, CustomError},
        ApiResponse, ApiResult,
    },
    domain::models::user::CreateUser,
    infrastructure::repos,
};

pub async fn users_list(State(pool): State<SqlitePool>) -> ApiResult<ApiResponse> {
    match repos::users_repo::users_list(&pool).await {
        Ok(users) => Ok(ApiResponse::JsonResponse(serde_json::json!(users))),
        Err(err) => Err(CustomError(err.to_string())),
    }
}

pub async fn create_user_form(
    State(pool): State<SqlitePool>,
    Form(user_dto): Form<CreateUser>,
) -> Result<Redirect, ApiError> {
    match repos::users_repo::create_user(&pool, user_dto).await {
        // Ok(users) => Ok(ApiResponse::JsonResponse(serde_json::json!(users))),
        Ok(_) => Ok(Redirect::to("/users")),
        Err(err) => Err(CustomError(err.to_string())),
    }
}

pub async fn user_by_email(
    State(pool): State<SqlitePool>,
    Path(email): Path<String>,
) -> ApiResult<ApiResponse> {
    match repos::users_repo::find_user_by_email(&pool, email).await {
        Ok(users) => Ok(ApiResponse::JsonResponse(serde_json::json!(users))),
        Err(err) => Err(CustomError(err.to_string())),
    }
}
pub async fn user_by_id(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
) -> ApiResult<ApiResponse> {
    match repos::users_repo::find_user_by_id(&pool, id).await {
        Ok(user) => Ok(ApiResponse::JsonResponse(serde_json::json!(user))),
        Err(err) => Err(ApiError::DataNotFound(err.to_string())),
    }
}

pub async fn delete_user(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
) -> ApiResult<ApiResponse> {
    match repos::users_repo::delete_user(&pool, id).await {
        Ok(user_id) => Ok(ApiResponse::JsonResponse(serde_json::json!(user_id))),
        Err(err) => Err(CustomError(err.to_string())),
    }
}

pub async fn users_list_with_name(
    State(pool): State<SqlitePool>,
    Path(user): Path<String>,
) -> ApiResult<ApiResponse> {
    match repos::users_repo::all_users_with_username(&pool, user).await {
        Ok(users) => Ok(ApiResponse::JsonResponse(serde_json::json!(users))),
        Err(err) => Err(CustomError(err.to_string())),
    }
}
