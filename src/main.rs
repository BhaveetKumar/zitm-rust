use axum::{
    routing::{get, post},
    Router,
};
use std::net::SocketAddr;
use std::sync::Arc;
use tower_http::cors::{Any, CorsLayer};
use tracing::{info, error};

mod config;
mod domain;
mod infrastructure;
mod adapters;
mod api;
mod utils;

use crate::config::Config;
use crate::infrastructure::Database;
use crate::infrastructure::repositories::{PostgresUserRepository, MockUserRepository, UserRepository};
use crate::domain::auth::AuthService;
use crate::api::rest::auth::{AuthState, login, register, refresh, logout};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load configuration
    let config = Config::load().expect("Failed to load configuration");
    
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(&config.observability.log_level)
        .init();

    info!("Starting ZTIM (Zero-Trust Identity Mesh) backend...");

    // Initialize database (optional for now)
    let database = match Database::new(&config.database).await {
        Ok(db) => {
            info!("Database connected successfully");
            if let Err(e) = db.run_migrations().await {
                info!("Database migration failed (continuing anyway): {}", e);
            }
            Some(db)
        }
        Err(e) => {
            info!("Database connection failed (continuing without database): {}", e);
            None
        }
    };

    // Initialize repositories
    let user_repo: Arc<dyn UserRepository> = if let Some(db) = &database {
        Arc::new(PostgresUserRepository::new(db.pool.clone()))
    } else {
        // Create a mock repository for testing
        Arc::new(MockUserRepository)
    };

    // Initialize services
    let auth_service = AuthService::new(
        config.security.jwt_secret.clone(),
        config.security.jwt_expiration_hours,
        config.security.refresh_token_expiration_days,
    );

    // Create shared state
    let auth_state = AuthState {
        auth_service,
        user_repo,
    };

    // Create router
    let app = Router::new()
        .route("/health", get(health_check))
        .route("/api/auth/login", post(login))
        .route("/api/auth/register", post(register))
        .route("/api/auth/refresh", post(refresh))
        .route("/api/auth/logout", post(logout))
        .with_state(auth_state)
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        );

    // Start server
    let addr = SocketAddr::from(([127, 0, 0, 1], config.server.port));
    info!("Server listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

async fn health_check() -> &'static str {
    "OK"
}
