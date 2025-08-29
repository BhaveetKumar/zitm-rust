use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Policy {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub resource: String,
    pub action: String,
    pub conditions: Vec<Condition>,
    pub effect: PolicyEffect,
    pub priority: i32,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatePolicyRequest {
    pub name: String,
    pub description: Option<String>,
    pub resource: String,
    pub action: String,
    pub conditions: Vec<Condition>,
    pub effect: PolicyEffect,
    pub priority: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdatePolicyRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub resource: Option<String>,
    pub action: Option<String>,
    pub conditions: Option<Vec<Condition>>,
    pub effect: Option<PolicyEffect>,
    pub priority: Option<i32>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServicePolicy {
    pub id: Uuid,
    pub name: String,
    pub source_service: String,
    pub target_service: String,
    pub action: String,
    pub conditions: Vec<Condition>,
    pub effect: PolicyEffect,
    pub priority: i32,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

impl Policy {
    pub fn new(
        name: String,
        description: Option<String>,
        resource: String,
        action: String,
        conditions: Vec<Condition>,
        effect: PolicyEffect,
        priority: i32,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            name,
            description,
            resource,
            action,
            conditions,
            effect,
            priority,
            is_active: true,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn matches(&self, resource: &str, action: &str) -> bool {
        self.is_active && self.resource == resource && self.action == action
    }

    pub fn matches_service(&self, source_service: &str, target_service: &str, action: &str) -> bool {
        self.is_active && 
        self.resource == format!("service:{}", target_service) && 
        self.action == action
    }

    pub fn evaluate_conditions(&self, context: &HashMap<String, serde_json::Value>) -> bool {
        self.conditions.iter().all(|condition| {
            self.evaluate_condition(condition, context)
        })
    }

    fn evaluate_condition(&self, condition: &Condition, context: &HashMap<String, serde_json::Value>) -> bool {
        if let Some(actual_value) = context.get(&condition.attribute) {
            self.compare_values(actual_value, &condition.value, &condition.operator)
        } else {
            false
        }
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
            "gt" => {
                if let (Some(actual_num), Some(expected_num)) = (actual.as_f64(), expected.as_f64()) {
                    actual_num > expected_num
                } else {
                    false
                }
            }
            "gte" => {
                if let (Some(actual_num), Some(expected_num)) = (actual.as_f64(), expected.as_f64()) {
                    actual_num >= expected_num
                } else {
                    false
                }
            }
            "lt" => {
                if let (Some(actual_num), Some(expected_num)) = (actual.as_f64(), expected.as_f64()) {
                    actual_num < expected_num
                } else {
                    false
                }
            }
            "lte" => {
                if let (Some(actual_num), Some(expected_num)) = (actual.as_f64(), expected.as_f64()) {
                    actual_num <= expected_num
                } else {
                    false
                }
            }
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
            "starts_with" => {
                if let (Some(actual_str), Some(expected_str)) = (actual.as_str(), expected.as_str()) {
                    actual_str.starts_with(expected_str)
                } else {
                    false
                }
            }
            "ends_with" => {
                if let (Some(actual_str), Some(expected_str)) = (actual.as_str(), expected.as_str()) {
                    actual_str.ends_with(expected_str)
                } else {
                    false
                }
            }
            "regex" => {
                if let (Some(actual_str), Some(expected_str)) = (actual.as_str(), expected.as_str()) {
                    regex::Regex::new(expected_str)
                        .map(|re| re.is_match(actual_str))
                        .unwrap_or(false)
                } else {
                    false
                }
            }
            _ => false,
        }
    }
}

impl ServicePolicy {
    pub fn new(
        name: String,
        source_service: String,
        target_service: String,
        action: String,
        conditions: Vec<Condition>,
        effect: PolicyEffect,
        priority: i32,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            name,
            source_service,
            target_service,
            action,
            conditions,
            effect,
            priority,
            is_active: true,
            created_at: now,
        }
    }

    pub fn matches(&self, source_service: &str, target_service: &str, action: &str) -> bool {
        self.is_active && 
        self.source_service == source_service && 
        self.target_service == target_service && 
        self.action == action
    }
}
