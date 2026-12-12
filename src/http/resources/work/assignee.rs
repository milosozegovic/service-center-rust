use serde::Serialize;
use utoipa::ToSchema;

use crate::http::resources::described;
use crate::models::User;

/// A user a work order can be assigned to.
#[derive(Serialize, ToSchema)]
pub struct AssigneeResource {
    pub id: u64,
    pub name: String,
}

described!(AssigneeResource);

impl From<User> for AssigneeResource {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            name: user.name,
        }
    }
}
