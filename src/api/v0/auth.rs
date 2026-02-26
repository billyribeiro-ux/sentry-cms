use axum::{extract::State, Json};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::{
    auth::{generate_token, hash_password, verify_password, Scope},
    db::models::user::{CreateUser, User},
    error::{AppError, Result},
    AppState,
};

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub token: String,
    pub user: UserResponse,
}

#[derive(Debug, Serialize)]
pub struct UserResponse {
    pub id: i64,
    pub username: String,
    pub email: String,
    pub is_active: bool,
    pub is_superuser: bool,
}

#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub email: String,
    pub password: String,
}

pub async fn login(
    State(state): State<Arc<AppState>>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<LoginResponse>> {
    // Find user by username
    let user = User::find_by_username(&state.db_pool, &req.username)
        .await?
        .ok_or(AppError::Unauthorized)?;

    // Verify password
    let is_valid = verify_password(&req.password, &user.password_hash)?;
    if !is_valid {
        return Err(AppError::Unauthorized);
    }

    // Check if user is active
    if !user.is_active {
        return Err(AppError::Forbidden);
    }

    // Update last login
    User::update_last_login(&state.db_pool, user.id).await?;

    // Generate JWT token with all scopes for now
    let scopes = vec![
        Scope::OrgRead.as_str().to_string(),
        Scope::OrgWrite.as_str().to_string(),
        Scope::ProjectRead.as_str().to_string(),
        Scope::ProjectWrite.as_str().to_string(),
        Scope::EventRead.as_str().to_string(),
        Scope::EventWrite.as_str().to_string(),
    ];

    let token = generate_token(user.id, scopes, user.is_superuser, &state.config.auth)?;

    Ok(Json(LoginResponse {
        token,
        user: UserResponse {
            id: user.id,
            username: user.username,
            email: user.email,
            is_active: user.is_active,
            is_superuser: user.is_superuser,
        },
    }))
}

pub async fn register(
    State(state): State<Arc<AppState>>,
    Json(req): Json<RegisterRequest>,
) -> Result<Json<UserResponse>> {
    // Check if username already exists
    if User::find_by_username(&state.db_pool, &req.username)
        .await?
        .is_some()
    {
        return Err(AppError::Conflict("Username already exists".to_string()));
    }

    // Check if email already exists
    if User::find_by_email(&state.db_pool, &req.email)
        .await?
        .is_some()
    {
        return Err(AppError::Conflict("Email already exists".to_string()));
    }

    // Hash password
    let password_hash = hash_password(&req.password, &state.config.auth)?;

    // Create user
    let user = User::create(
        &state.db_pool,
        &CreateUser {
            username: req.username,
            email: req.email,
            password: req.password,
        },
        &password_hash,
    )
    .await?;

    Ok(Json(UserResponse {
        id: user.id,
        username: user.username,
        email: user.email,
        is_active: user.is_active,
        is_superuser: user.is_superuser,
    }))
}
