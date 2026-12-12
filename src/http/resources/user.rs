use laravel::model::Relation;
use serde::Serialize;
use utoipa::ToSchema;

use crate::enums::core::{Language, Permission, Role};
use crate::models::User;
use crate::models::core::{Permission as PermissionModel, Role as RoleModel};

/// The signed-in user, with what the SPA needs to decide what to offer (ideas/006).
#[derive(Serialize, ToSchema)]
#[schema(title = "UserResource")]
pub struct UserResource {
    pub id: u64,
    pub name: String,
    #[schema(required = true)]
    pub username: Option<String>,
    #[schema(required = true)]
    pub email: Option<String>,
    /// The language the UI is in for this user (ideas/006).
    pub language: Language,
    pub roles: Vec<Role>,
    /// Through the roles, by id, as spatie's `getAllPermissions` listed them.
    pub permissions: Vec<Permission>,
}

impl UserResource {
    pub async fn load(mut user: User) -> laravel::Result<Self> {
        user.load(
            User::roles
                .query(|roles| roles.order_by(RoleModel::id.asc()))
                .with(RoleModel::permissions),
        )
        .await?;

        let mut permissions: Vec<&PermissionModel> =
            user.roles.iter().flat_map(|role| role.permissions.iter()).collect();
        permissions.sort_by_key(|permission| permission.id);

        Ok(Self {
            id: user.id,
            language: user.current_language(),
            roles: user.roles.iter().map(|role| role.name).collect(),
            permissions: permissions.into_iter().map(|permission| permission.name).collect(),
            name: user.name,
            username: user.username,
            email: user.email,
        })
    }
}
