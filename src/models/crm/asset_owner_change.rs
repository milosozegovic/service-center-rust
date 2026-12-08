use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use super::Client;
use crate::models::User;

#[model(table = "crm.asset_owner_changes")]
pub struct AssetOwnerChange {
    pub id: u64,
    pub asset_id: u64,
    pub from_client_id: u64,
    pub to_client_id: u64,
    pub user_id: Option<u64>,
    pub created_at: Timestamp,

    #[belongs_to(foreign_key = "from_client_id")]
    pub from: BelongsTo<Client>,
    #[belongs_to(foreign_key = "to_client_id")]
    pub to: BelongsTo<Client>,
    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
}
