use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Service {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub endpoint: String,
    pub environment: String,
    pub version: String,
    pub allowed_services: Vec<String>,
    pub attributes: HashMap<String, String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceCertificate {
    pub id: Uuid,
    pub service_id: Uuid,
    pub certificate_pem: String,
    pub private_key_pem: String,
    pub expires_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateServiceRequest {
    pub name: String,
    pub description: Option<String>,
    pub endpoint: String,
    pub environment: String,
    pub version: String,
    pub allowed_services: Vec<String>,
    pub attributes: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateServiceRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub endpoint: Option<String>,
    pub environment: Option<String>,
    pub version: Option<String>,
    pub allowed_services: Option<Vec<String>>,
    pub attributes: Option<HashMap<String, String>>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceTrustRequest {
    pub source_service: String,
    pub target_service: String,
    pub action: String,
    pub context: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceTrustResponse {
    pub allowed: bool,
    pub reason: String,
    pub policies_evaluated: Vec<String>,
}

impl Service {
    pub fn new(
        name: String,
        description: Option<String>,
        endpoint: String,
        environment: String,
        version: String,
        allowed_services: Vec<String>,
        attributes: HashMap<String, String>,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            name,
            description,
            endpoint,
            environment,
            version,
            allowed_services,
            attributes,
            is_active: true,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn can_access_service(&self, target_service: &str) -> bool {
        self.allowed_services.contains(&target_service.to_string())
    }

    pub fn get_attribute(&self, key: &str) -> Option<&String> {
        self.attributes.get(key)
    }

    pub fn set_attribute(&mut self, key: String, value: String) {
        self.attributes.insert(key, value);
        self.updated_at = Utc::now();
    }

    pub fn add_allowed_service(&mut self, service_name: String) {
        if !self.allowed_services.contains(&service_name) {
            self.allowed_services.push(service_name);
            self.updated_at = Utc::now();
        }
    }

    pub fn remove_allowed_service(&mut self, service_name: &str) {
        self.allowed_services.retain(|s| s != service_name);
        self.updated_at = Utc::now();
    }
}

impl ServiceCertificate {
    pub fn new(
        service_id: Uuid,
        certificate_pem: String,
        private_key_pem: String,
        expires_at: DateTime<Utc>,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            service_id,
            certificate_pem,
            private_key_pem,
            expires_at,
            created_at: Utc::now(),
        }
    }

    pub fn is_expired(&self) -> bool {
        Utc::now() > self.expires_at
    }

    pub fn days_until_expiry(&self) -> i64 {
        let now = Utc::now();
        let duration = self.expires_at - now;
        duration.num_days()
    }
}
