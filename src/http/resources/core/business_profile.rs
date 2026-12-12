use serde::Serialize;
use serde_json::{Map, Value};
use utoipa::ToSchema;

use crate::http::resources::described;

/// The "business" setting (PHP log 017).
#[derive(Serialize, ToSchema)]
pub struct BusinessProfileResource {
    pub name: String,
    #[schema(required = true)]
    pub legal_name: Option<String>,
    #[schema(required = true)]
    pub address: Option<String>,
    #[schema(required = true)]
    pub postal_code: Option<String>,
    #[schema(required = true)]
    pub city: Option<String>,
    #[schema(required = true)]
    pub phone: Option<String>,
    #[schema(required = true)]
    pub email: Option<String>,
    #[schema(required = true)]
    pub tax_number: Option<String>,
    #[schema(required = true)]
    pub vat_number: Option<String>,
    pub vat_payer: bool,
    #[schema(value_type = f64)]
    pub vat_rate: Value,
}

described!(BusinessProfileResource);

impl From<Map<String, Value>> for BusinessProfileResource {
    fn from(profile: Map<String, Value>) -> Self {
        let text = |key: &str| profile.get(key).and_then(Value::as_str).map(str::to_owned);

        Self {
            name: text("name").unwrap_or_default(),
            legal_name: text("legal_name"),
            address: text("address"),
            postal_code: text("postal_code"),
            city: text("city"),
            phone: text("phone"),
            email: text("email"),
            tax_number: text("tax_number"),
            vat_number: text("vat_number"),
            vat_payer: profile.get("vat_payer").and_then(Value::as_bool).unwrap_or(false),
            vat_rate: profile.get("vat_rate").cloned().unwrap_or(Value::from(0)),
        }
    }
}
