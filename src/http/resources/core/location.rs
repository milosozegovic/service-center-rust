use serde::Serialize;
use utoipa::ToSchema;

use crate::http::resources::described;
use crate::models::core::Location;

#[derive(Serialize, ToSchema)]
pub struct LocationResource {
    pub id: u64,
    pub name: String,
    #[schema(required = true)]
    pub address: Option<String>,
    #[schema(required = true)]
    pub phone: Option<String>,
    pub archived: bool,
}

described!(LocationResource);

impl From<Location> for LocationResource {
    fn from(location: Location) -> Self {
        Self {
            id: location.id,
            name: location.name,
            address: location.address,
            phone: location.phone,
            archived: location.archived_at.is_some(),
        }
    }
}
