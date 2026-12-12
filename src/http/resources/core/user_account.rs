use laravel::time::Timestamp;
use serde::Serialize;
use utoipa::ToSchema;

use crate::enums::core::Role;
use crate::http::resources::described;
use crate::models::User;

/// A user as the users screen shows them (PHP log 017).
#[derive(Serialize, ToSchema)]
pub struct UserAccountResource {
    pub id: u64,
    pub name: String,
    #[schema(required = true)]
    pub username: Option<String>,
    #[schema(required = true)]
    pub email: Option<String>,
    #[schema(required = true)]
    pub role: Option<Role>,
    pub active: bool,
    #[schema(value_type = Option<String>, format = DateTime, required = true)]
    pub created_at: Timestamp,
}

described!(UserAccountResource);

/// With the roles loaded.
impl From<User> for UserAccountResource {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            role: user.primary_role(),
            active: user.is_active(),
            name: user.name,
            username: user.username,
            email: user.email,
            created_at: user.created_at,
        }
    }
}
