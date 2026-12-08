use laravel::model::{BelongsToMany, model};
use laravel::time::Timestamp;

use super::Role;
use crate::enums;

/// Spatie's permission table, kept as it was (ideas/006). The permissions themselves are `enums::core::Permission`.
#[model(table = "core.permissions")]
pub struct Permission {
    pub id: u64,
    pub name: enums::core::Permission,
    pub guard_name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many(table = "core.role_has_permissions")]
    pub roles: BelongsToMany<Role>,
}
