use axum::{
    extract::{Json, State},
    http::StatusCode,
    response::IntoResponse,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use uuid::Uuid;
use crate::{
    domain::auth::{AuthService, LoginRequest, LoginResponse, RefreshRequest, UserInfo},
    domain::user::User,
    infrastructure::repositories::UserRepository,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterRequest {
    pub email: String,
    pub username: String,
    pub password: String,
    pub first_name: String,
    pub last_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterResponse {
    pub user_id: String,
    pub message: String,
}

#[derive(Clone)]
pub struct AuthState {
    pub auth_service: AuthService,
    pub user_repo: Arc<dyn UserRepository>,
}

pub async fn login(
    State(state): State<AuthState>,
    Json(request): Json<LoginRequest>,
) -> Result<impl IntoResponse, StatusCode> {
    // Find user by username
    let user = state
        .user_repo
        .get_user_by_username(&request.username)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::UNAUTHORIZED)?;

    // Verify password
    let password_valid = state
        .auth_service
        .verify_password(&request.password, &user.password_hash)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if !password_valid {
        return Err(StatusCode::UNAUTHORIZED);
    }

    // Check if user is active
    if !user.is_active {
        return Err(StatusCode::FORBIDDEN);
    }

    // Generate tokens
    let access_token = state
        .auth_service
        .generate_access_token(
            &user.id,
            &user.email,
            &user.username,
            &user.roles.iter().map(|r| r.name.clone()).collect::<Vec<_>>(),
        )
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let refresh_token = state.auth_service.generate_refresh_token(&user.id);

    // Update last login
    // Note: In a real implementation, you'd update the user's last_login field

    let user_info = UserInfo {
        id: user.id.to_string(),
        email: user.email,
        username: user.username,
        first_name: user.first_name,
        last_name: user.last_name,
        roles: user.roles.iter().map(|r| r.name.clone()).collect(),
    };

    let response = LoginResponse {
        access_token,
        refresh_token: refresh_token.token,
        token_type: "Bearer".to_string(),
        expires_in: (state.auth_service.get_jwt_expiration_hours() * 3600) as i64,
        user: user_info,
    };

    Ok((StatusCode::OK, Json(response)))
}

pub async fn register(
    State(state): State<AuthState>,
    Json(request): Json<RegisterRequest>,
) -> Result<impl IntoResponse, StatusCode> {
    // Check if user already exists
    if let Some(_) = state
        .user_repo
        .get_user_by_email(&request.email)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    {
        return Err(StatusCode::CONFLICT);
    }

    if let Some(_) = state
        .user_repo
        .get_user_by_username(&request.username)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    {
        return Err(StatusCode::CONFLICT);
    }

    // Hash password
    let password_hash = state
        .auth_service
        .hash_password(&request.password)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // Create user
    let user = User::new(
        request.email,
        request.username,
        password_hash,
        request.first_name,
        request.last_name,
    );

    let created_user = state
        .user_repo
        .create_user(&user)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let response = RegisterResponse {
        user_id: created_user.id.to_string(),
        message: "User registered successfully".to_string(),
    };

    Ok((StatusCode::CREATED, Json(response)))
}

pub async fn refresh(
    State(state): State<AuthState>,
    Json(request): Json<RefreshRequest>,
) -> Result<impl IntoResponse, StatusCode> {
    // In a real implementation, you would:
    // 1. Validate the refresh token
    // 2. Check if it's not expired
    // 3. Check if it's not revoked
    // 4. Generate new access token
    // 5. Optionally rotate refresh token

    // For now, return an error
    Err::<(), StatusCode>(StatusCode::NOT_IMPLEMENTED)
}

pub async fn logout() -> Result<impl IntoResponse, StatusCode> {
    // In a real implementation, you would:
    // 1. Revoke the refresh token
    // 2. Add to blacklist if using JWT blacklisting
    // 3. Clear any session data

    Ok(StatusCode::OK)
}
