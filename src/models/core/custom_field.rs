use laravel::db::Json;
use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::enums::core::{CustomFieldEntity, CustomFieldType};
use crate::models::crm::AssetType;

/// A field the business added to an entity (PHP log 008). Values are stored in the entity's `custom_fields` jsonb
/// column, under `key`.
#[model(table = "core.custom_fields")]
pub struct CustomField {
    pub id: u64,
    pub entity: CustomFieldEntity,
    /// Unset: the field applies to every type.
    pub asset_type_id: Option<u64>,
    pub key: String,
    pub label: String,
    pub r#type: CustomFieldType,
    /// A select's choices.
    pub options: Option<Json<Vec<String>>>,
    #[default]
    pub required: bool,
    #[default]
    pub searchable: bool,
    #[default]
    pub position: i32,
    pub archived_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub asset_type: BelongsTo<Option<AssetType>>,
}
