use laravel::model::{create, model, update};
use laravel::time::Timestamp;
use serde_json::{Map, Value, json};

/// A business setting, stored as JSON under a key such as "work_orders.numbering".
#[model(table = "core.settings")]
pub struct Setting {
    #[key]
    pub key: String,
    pub value: Value,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Setting {
    /// What's saved, over what the setting is until it's first saved.
    pub async fn read(key: &str) -> laravel::Result<Map<String, Value>> {
        let mut value = match defaults(key) {
            Value::Object(defaults) => defaults,
            _ => Map::new(),
        };

        if let Some(Value::Object(saved)) = Self::find(key.to_owned()).await?.map(|setting| setting.value) {
            value.extend(saved);
        }

        Ok(value)
    }

    pub async fn write(key: &str, value: Value) -> laravel::Result<()> {
        match Self::find(key.to_owned()).await? {
            Some(mut setting) => update!(setting { value: value }).await,
            None => create!(Setting { key: key, value: value }).await.map(|_| ()),
        }
    }
}

fn defaults(key: &str) -> Value {
    match key {
        "business" => json!({
            "name": "",
            "legal_name": null,
            "address": null,
            "postal_code": null,
            "city": null,
            "phone": null,
            "email": null,
            "tax_number": null,
            "vat_number": null,
            "vat_payer": false,
            "vat_rate": 17,
        }),
        // the price as typed (PHP log 019)
        "work_orders.diagnostic_fee" => json!({
            "enabled": false,
            "price": null,
            "price_includes_vat": true,
        }),
        // printed above the signatures (PHP log 021)
        "work_orders.intake_slip" => json!({
            "terms": "",
        }),
        _ => Value::Null,
    }
}
