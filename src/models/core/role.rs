use laravel::model::{BelongsToMany, MorphKey, MorphedByMany, join_row, model, morph};
use laravel::time::Timestamp;

use super::Permission;
use crate::enums;
use crate::models::User;

/// Spatie's role table, kept as it was (ideas/006). The roles themselves are `enums::core::Role`.
#[model(table = "core.roles")]
pub struct Role {
    pub id: u64,
    pub name: enums::core::Role,
    pub guard_name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many(table = "core.role_has_permissions")]
    pub permissions: BelongsToMany<Permission>,
    #[morphed_by_many(ModelRole::model)]
    pub users: MorphedByMany<User>,
}

/// What can hold a role: spatie's tables allow any model, the app only users.
#[morph]
pub enum RoleHolder {
    User(User),
}

#[join_row(table = "core.model_has_roles")]
pub struct ModelRole {
    pub model: MorphKey<RoleHolder>,
}
