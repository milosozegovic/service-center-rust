use serde::Serialize;
use utoipa::ToSchema;

use crate::http::resources::described;
use crate::models::inventory::Supplier;

#[derive(Serialize, ToSchema)]
pub struct SupplierResource {
    pub id: u64,
    pub name: String,
    #[schema(required = true)]
    pub phone: Option<String>,
    #[schema(required = true)]
    pub email: Option<String>,
    #[schema(required = true)]
    pub notes: Option<String>,
    pub archived: bool,
}

described!(SupplierResource);

impl From<Supplier> for SupplierResource {
    fn from(supplier: Supplier) -> Self {
        Self {
            id: supplier.id,
            name: supplier.name,
            phone: supplier.phone,
            email: supplier.email,
            notes: supplier.notes,
            archived: supplier.archived_at.is_some(),
        }
    }
}
