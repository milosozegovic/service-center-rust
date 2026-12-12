use serde::Serialize;
use utoipa::ToSchema;

use crate::enums::core::CustomFieldType;
use crate::http::resources::described;
use crate::models::core::CustomField;

#[derive(Serialize, ToSchema)]
pub struct CustomFieldResource {
    pub id: u64,
    /// Null when the field applies to every asset type.
    #[schema(required = true)]
    pub asset_type_id: Option<u64>,
    pub key: String,
    pub label: String,
    pub r#type: CustomFieldType,
    #[schema(required = true)]
    pub options: Option<Vec<String>>,
    pub required: bool,
    /// Part of the tools' search text.
    pub searchable: bool,
    pub archived: bool,
}

described!(CustomFieldResource);

impl From<CustomField> for CustomFieldResource {
    fn from(field: CustomField) -> Self {
        Self {
            id: field.id,
            asset_type_id: field.asset_type_id,
            key: field.key,
            label: field.label,
            r#type: field.r#type,
            options: field.options.map(|options| options.0),
            required: field.required,
            searchable: field.searchable,
            archived: field.archived_at.is_some(),
        }
    }
}
