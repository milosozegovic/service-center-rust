use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::{Map, Value};
use utoipa::ToSchema;
use utoipa::openapi::schema::{ObjectBuilder, SchemaType, Type};

use super::AssetTypeResource;
use crate::http::resources::{described, with_relations};
use crate::models::crm::{Asset, AssetOwnerChange, Client};

#[derive(Serialize, ToSchema)]
pub struct AssetResource {
    pub id: u64,
    pub client_id: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Named, inline, required = false)]
    pub client: Option<Named>,
    pub asset_type_id: u64,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    #[schema(value_type = AssetTypeResource, required = false)]
    pub asset_type: Option<AssetTypeResource>,
    #[schema(required = true)]
    pub brand: Option<String>,
    #[schema(required = true)]
    pub model: Option<String>,
    #[schema(required = true)]
    pub identifier: Option<String>,
    #[schema(required = true)]
    pub notes: Option<String>,
    #[schema(schema_with = stored_values)]
    pub custom_fields: Map<String, Value>,
    /// Newest first; only on a single asset.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Vec<OwnerChange>, inline, required = false)]
    pub owner_changes: Option<Vec<OwnerChange>>,
    #[schema(value_type = Option<String>, format = DateTime, required = true)]
    pub created_at: Timestamp,
    #[schema(value_type = Option<String>, format = DateTime, required = true)]
    pub updated_at: Timestamp,
}

described!(AssetResource, with_relations);

/// A client by id and name.
#[derive(Serialize, ToSchema)]
pub struct Named {
    pub id: u64,
    pub name: String,
}

#[derive(Serialize, ToSchema)]
pub struct OwnerChange {
    #[schema(inline)]
    pub from: Named,
    #[schema(inline)]
    pub to: Named,
    #[schema(required = true)]
    pub user: Option<String>,
    #[schema(value_type = String, format = DateTime)]
    pub created_at: Timestamp,
}

/// With its owner and type loaded, and its owner history when that's loaded too.
impl From<Asset> for AssetResource {
    fn from(asset: Asset) -> Self {
        let client = asset.client.try_loaded().map(Named::from);
        let asset_type = asset.asset_type.try_loaded().cloned().map(AssetTypeResource::from);
        let owner_changes = asset
            .owner_changes
            .try_loaded()
            .map(|changes| changes.iter().map(OwnerChange::from).collect());

        Self {
            id: asset.id,
            client_id: asset.client_id,
            client,
            asset_type_id: asset.asset_type_id,
            asset_type,
            brand: asset.brand,
            model: asset.model,
            identifier: asset.identifier,
            notes: asset.notes,
            custom_fields: asset.custom_fields.0,
            owner_changes,
            created_at: asset.created_at,
            updated_at: asset.updated_at,
        }
    }
}

impl From<&Client> for Named {
    fn from(client: &Client) -> Self {
        Self {
            id: client.id,
            name: client.name.clone(),
        }
    }
}

impl From<&AssetOwnerChange> for OwnerChange {
    fn from(change: &AssetOwnerChange) -> Self {
        Self {
            from: Named::from(&*change.from),
            to: Named::from(&*change.to),
            user: change.user.as_ref().map(|user| user.name.clone()),
            created_at: change.created_at,
        }
    }
}

/// The values of the business's own fields, by key.
fn stored_values() -> ObjectBuilder {
    ObjectBuilder::new().additional_properties(Some(ObjectBuilder::new().schema_type(SchemaType::from_iter([
        Type::String,
        Type::Number,
        Type::Boolean,
    ]))))
}
