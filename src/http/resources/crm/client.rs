use laravel::time::Timestamp;
use serde::Serialize;
use utoipa::ToSchema;

use crate::enums::crm::ClientType;
use crate::models::crm::Client;

#[derive(Serialize, ToSchema)]
pub struct ClientResource {
    pub id: u64,
    pub r#type: ClientType,
    pub name: String,
    #[schema(required = true)]
    pub phone: Option<String>,
    #[schema(required = true)]
    pub email: Option<String>,
    #[schema(required = true)]
    pub address: Option<String>,
    #[schema(required = true)]
    pub postal_code: Option<String>,
    #[schema(required = true)]
    pub city: Option<String>,
    #[schema(required = true)]
    pub tax_number: Option<String>,
    #[schema(required = true)]
    pub vat_number: Option<String>,
    #[schema(required = true)]
    pub notes: Option<String>,
    #[schema(value_type = Option<String>, format = DateTime, required = true)]
    pub created_at: Timestamp,
    #[schema(value_type = Option<String>, format = DateTime, required = true)]
    pub updated_at: Timestamp,
}

crate::http::resources::described!(ClientResource);

impl From<Client> for ClientResource {
    fn from(client: Client) -> Self {
        Self {
            id: client.id,
            r#type: client.r#type,
            name: client.name,
            phone: client.phone,
            email: client.email,
            address: client.address,
            postal_code: client.postal_code,
            city: client.city,
            tax_number: client.tax_number,
            vat_number: client.vat_number,
            notes: client.notes,
            created_at: client.created_at,
            updated_at: client.updated_at,
        }
    }
}
