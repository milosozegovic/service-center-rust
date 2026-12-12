use laravel::Enum;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// What a custom field belongs to (PHP log 008). Work orders come later.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CustomFieldEntity {
    Asset,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum CustomFieldType {
    Text,
    Number,
    Date,
    Select,
    Checkbox,
}
