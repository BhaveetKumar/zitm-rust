use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub security: SecurityConfig,
    pub observability: ObservabilityConfig,
    #[serde(default)]
    pub trust_mesh: TrustMeshConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub cors_origins: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    pub url: String,
    pub max_connections: u32,
    pub timeout_seconds: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityConfig {
    pub jwt_secret: String,
    pub jwt_expiration_hours: u64,
    pub refresh_token_expiration_days: u64,
    pub password_hash_cost: u32,
    pub mtu_enabled: bool,
    pub mtu_cert_path: Option<String>,
    pub mtu_key_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObservabilityConfig {
    pub log_level: String,
    pub jaeger_endpoint: Option<String>,
    pub enable_tracing: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrustMeshConfig {
    pub services: HashMap<String, ServiceConfig>,
    pub policies: Vec<PolicyConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceConfig {
    pub name: String,
    pub endpoint: String,
    pub allowed_services: Vec<String>,
    pub attributes: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyConfig {
    pub name: String,
    pub resource: String,
    pub action: String,
    pub conditions: Vec<Condition>,
    pub effect: PolicyEffect,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Condition {
    pub attribute: String,
    pub operator: String,
    pub value: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PolicyEffect {
    Allow,
    Deny,
}

impl Default for TrustMeshConfig {
    fn default() -> Self {
        Self {
            services: HashMap::new(),
            policies: Vec::new(),
        }
    }
}

impl Config {
    pub fn load() -> Result<Self, config::ConfigError> {
        let mut builder = config::Config::builder()
            .set_default("server.host", "127.0.0.1")?
            .set_default("server.port", 8080)?
            .set_default("server.cors_origins", vec!["http://localhost:3000"])?
            .set_default("database.url", "postgres://postgres:password@localhost:5432/zitm")?
            .set_default("database.max_connections", 10)?
            .set_default("database.timeout_seconds", 30)?
            .set_default("security.jwt_secret", "your-super-secret-jwt-key-change-in-production")?
            .set_default("security.jwt_expiration_hours", 24)?
            .set_default("security.refresh_token_expiration_days", 30)?
            .set_default("security.password_hash_cost", 12)?
            .set_default("security.mtu_enabled", false)?
            .set_default("observability.log_level", "info")?
            .set_default("observability.enable_tracing", true)?;

        // Load from environment variables
        builder = builder.add_source(config::Environment::default().separator("__"));

        // Load from config files
        // Try to load config file, but continue if it doesn't exist
        // Skip config file loading for now to avoid compilation issues
        // In production, you would load the config file here

        builder.build()?.try_deserialize()
    }
}
