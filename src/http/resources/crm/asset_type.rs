use serde::Serialize;
use utoipa::ToSchema;

use crate::http::resources::described;
use crate::models::crm::AssetType;

#[derive(Serialize, ToSchema)]
pub struct AssetTypeResource {
    pub id: u64,
    pub name: String,
    pub archived: bool,
}

described!(AssetTypeResource);

impl From<AssetType> for AssetTypeResource {
    fn from(asset_type: AssetType) -> Self {
        Self {
            id: asset_type.id,
            name: asset_type.name,
            archived: asset_type.archived_at.is_some(),
        }
    }
}
