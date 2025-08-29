use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use chrono::{DateTime, Utc, Timelike};
use crate::domain::user::{User, Role, Permission};
use crate::domain::policy::{Policy, PolicyEffect, Condition};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthorizationRequest {
    pub user_id: String,
    pub resource: String,
    pub action: String,
    pub context: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthorizationResponse {
    pub allowed: bool,
    pub reason: String,
    pub policies_evaluated: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceAuthorizationRequest {
    pub service_id: String,
    pub target_service: String,
    pub action: String,
    pub context: HashMap<String, serde_json::Value>,
}

pub struct AuthorizationService {
    policies: Vec<Policy>,
}

impl AuthorizationService {
    pub fn new(policies: Vec<Policy>) -> Self {
        Self { policies }
    }

    pub fn authorize_user(
        &self,
        user: &User,
        resource: &str,
        action: &str,
        context: &HashMap<String, serde_json::Value>,
    ) -> AuthorizationResponse {
        // Check RBAC permissions first
        if !self.check_rbac_permissions(user, resource, action) {
            return AuthorizationResponse {
                allowed: false,
                reason: "Insufficient RBAC permissions".to_string(),
                policies_evaluated: vec![],
            };
        }

        // Check ABAC policies
        let mut policies_evaluated = Vec::new();
        for policy in &self.policies {
            if policy.matches(resource, action) {
                policies_evaluated.push(policy.name.clone());
                
                match self.evaluate_policy(policy, user, context) {
                    PolicyEffect::Allow => {
                        return AuthorizationResponse {
                            allowed: true,
                            reason: format!("Allowed by policy: {}", policy.name),
                            policies_evaluated,
                        };
                    }
                    PolicyEffect::Deny => {
                        return AuthorizationResponse {
                            allowed: false,
                            reason: format!("Denied by policy: {}", policy.name),
                            policies_evaluated,
                        };
                    }
                }
            }
        }

        // Default deny if no policies match
        AuthorizationResponse {
            allowed: false,
            reason: "No matching policies found".to_string(),
            policies_evaluated,
        }
    }

    pub fn authorize_service(
        &self,
        service_id: &str,
        target_service: &str,
        action: &str,
        context: &HashMap<String, serde_json::Value>,
    ) -> AuthorizationResponse {
        // Check service-to-service policies
        let mut policies_evaluated = Vec::new();
        for policy in &self.policies {
            if policy.matches_service(service_id, target_service, action) {
                policies_evaluated.push(policy.name.clone());
                
                match self.evaluate_service_policy(policy, service_id, context) {
                    PolicyEffect::Allow => {
                        return AuthorizationResponse {
                            allowed: true,
                            reason: format!("Allowed by service policy: {}", policy.name),
                            policies_evaluated,
                        };
                    }
                    PolicyEffect::Deny => {
                        return AuthorizationResponse {
                            allowed: false,
                            reason: format!("Denied by service policy: {}", policy.name),
                            policies_evaluated,
                        };
                    }
                }
            }
        }

        AuthorizationResponse {
            allowed: false,
            reason: "No matching service policies found".to_string(),
            policies_evaluated,
        }
    }

    fn check_rbac_permissions(&self, user: &User, resource: &str, action: &str) -> bool {
        user.has_permission(resource, action)
    }

    fn evaluate_policy(
        &self,
        policy: &Policy,
        user: &User,
        context: &HashMap<String, serde_json::Value>,
    ) -> PolicyEffect {
        for condition in &policy.conditions {
            if !self.evaluate_condition(condition, user, context) {
                return PolicyEffect::Deny;
            }
        }
        policy.effect.clone()
    }

    fn evaluate_service_policy(
        &self,
        policy: &Policy,
        service_id: &str,
        context: &HashMap<String, serde_json::Value>,
    ) -> PolicyEffect {
        for condition in &policy.conditions {
            if !self.evaluate_service_condition(condition, service_id, context) {
                return PolicyEffect::Deny;
            }
        }
        policy.effect.clone()
    }

    fn evaluate_condition(
        &self,
        condition: &Condition,
        user: &User,
        context: &HashMap<String, serde_json::Value>,
    ) -> bool {
        match condition.attribute.as_str() {
            "time" => self.evaluate_time_condition(condition, context),
            "ip" => self.evaluate_ip_condition(condition, context),
            "department" => self.evaluate_department_condition(condition, user),
            "role" => self.evaluate_role_condition(condition, user),
            _ => self.evaluate_generic_condition(condition, user, context),
        }
    }

    fn evaluate_service_condition(
        &self,
        condition: &Condition,
        service_id: &str,
        context: &HashMap<String, serde_json::Value>,
    ) -> bool {
        match condition.attribute.as_str() {
            "time" => self.evaluate_time_condition(condition, context),
            "ip" => self.evaluate_ip_condition(condition, context),
            "service_environment" => self.evaluate_service_environment_condition(condition, context),
            _ => true, // Default allow for unknown conditions
        }
    }

    fn evaluate_time_condition(
        &self,
        condition: &Condition,
        context: &HashMap<String, serde_json::Value>,
    ) -> bool {
        let now = Utc::now();
        let current_hour = now.hour() as i64;
        
        if let Some(allowed_hours) = condition.value.as_array() {
            allowed_hours.iter().any(|hour| {
                hour.as_i64().map_or(false, |h| h == current_hour)
            })
        } else {
            true
        }
    }

    fn evaluate_ip_condition(
        &self,
        condition: &Condition,
        context: &HashMap<String, serde_json::Value>,
    ) -> bool {
        if let Some(client_ip) = context.get("client_ip").and_then(|v| v.as_str()) {
            if let Some(allowed_ips) = condition.value.as_array() {
                allowed_ips.iter().any(|ip| {
                    ip.as_str().map_or(false, |allowed_ip| allowed_ip == client_ip)
                })
            } else {
                true
            }
        } else {
            true
        }
    }

    fn evaluate_department_condition(
        &self,
        condition: &Condition,
        user: &User,
    ) -> bool {
        if let Some(user_dept) = user.get_attribute("department") {
            if let Some(allowed_depts) = condition.value.as_array() {
                allowed_depts.iter().any(|dept| {
                    dept.as_str().map_or(false, |allowed_dept| allowed_dept == user_dept)
                })
            } else {
                true
            }
        } else {
            false
        }
    }

    fn evaluate_role_condition(
        &self,
        condition: &Condition,
        user: &User,
    ) -> bool {
        if let Some(allowed_roles) = condition.value.as_array() {
            allowed_roles.iter().any(|role| {
                role.as_str().map_or(false, |allowed_role| user.has_role(allowed_role))
            })
        } else {
            true
        }
    }

    fn evaluate_service_environment_condition(
        &self,
        condition: &Condition,
        context: &HashMap<String, serde_json::Value>,
    ) -> bool {
        if let Some(environment) = context.get("environment").and_then(|v| v.as_str()) {
            if let Some(allowed_envs) = condition.value.as_array() {
                allowed_envs.iter().any(|env| {
                    env.as_str().map_or(false, |allowed_env| allowed_env == environment)
                })
            } else {
                true
            }
        } else {
            true
        }
    }

    fn evaluate_generic_condition(
        &self,
        condition: &Condition,
        user: &User,
        context: &HashMap<String, serde_json::Value>,
    ) -> bool {
        // Check user attributes first
        if let Some(user_value) = user.get_attribute(&condition.attribute) {
            return self.compare_values(&serde_json::Value::String(user_value.clone()), &condition.value, &condition.operator);
        }

        // Check context
        if let Some(context_value) = context.get(&condition.attribute) {
            return self.compare_values(context_value, &condition.value, &condition.operator);
        }

        false
    }

    fn compare_values(
        &self,
        actual: &serde_json::Value,
        expected: &serde_json::Value,
        operator: &str,
    ) -> bool {
        match operator {
            "eq" => actual == expected,
            "ne" => actual != expected,
            "in" => {
                if let Some(array) = expected.as_array() {
                    array.contains(actual)
                } else {
                    false
                }
            }
            "contains" => {
                if let (Some(actual_str), Some(expected_str)) = (actual.as_str(), expected.as_str()) {
                    actual_str.contains(expected_str)
                } else {
                    false
                }
            }
            _ => false,
        }
    }
}
