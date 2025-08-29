use async_trait::async_trait;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExternalServiceConfig {
    pub name: String,
    pub endpoint: String,
    pub api_key: Option<String>,
}

#[async_trait]
pub trait ExternalServiceAdapter: Send + Sync {
    async fn call_service(&self, config: &ExternalServiceConfig, payload: &str) -> Result<String, Box<dyn std::error::Error>>;
}

pub struct HttpExternalServiceAdapter;

#[async_trait]
impl ExternalServiceAdapter for HttpExternalServiceAdapter {
    async fn call_service(&self, _config: &ExternalServiceConfig, _payload: &str) -> Result<String, Box<dyn std::error::Error>> {
        // TODO: Implement HTTP service calls
        todo!("HTTP service calls not implemented yet")
    }
}
