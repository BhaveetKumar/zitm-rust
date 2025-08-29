use async_trait::async_trait;
use crate::domain::user::User;

#[async_trait]
pub trait IdentityProvider: Send + Sync {
    async fn authenticate(&self, username: &str, password: &str) -> Result<Option<User>, Box<dyn std::error::Error>>;
    async fn get_user_by_id(&self, id: &str) -> Result<Option<User>, Box<dyn std::error::Error>>;
}

pub struct LocalIdentityProvider;

#[async_trait]
impl IdentityProvider for LocalIdentityProvider {
    async fn authenticate(&self, _username: &str, _password: &str) -> Result<Option<User>, Box<dyn std::error::Error>> {
        // TODO: Implement local authentication
        todo!("Local authentication not implemented yet")
    }

    async fn get_user_by_id(&self, _id: &str) -> Result<Option<User>, Box<dyn std::error::Error>> {
        // TODO: Implement user retrieval
        todo!("User retrieval not implemented yet")
    }
}
