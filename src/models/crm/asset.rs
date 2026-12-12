use std::ops::{Deref, DerefMut};

use laravel::db;
use laravel::model::{BelongsTo, Changes, Draft, Faker, HasMany, Hooks, IntoCreate, create, factory, model};
use laravel::time::{Dates, Timestamp, ToSpan};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::{AssetOwnerChange, AssetType, Client};
use crate::enums::core::CustomFieldEntity;
use crate::models::SoftDeletes;
use crate::models::core::CustomField;
use crate::support::{fake, search_text};

/// Something a client brings in to be serviced, e.g. a tool (PHP log 007).
#[model(table = "crm.assets", hooks)]
pub struct Asset {
    pub id: u64,
    pub client_id: u64,
    pub asset_type_id: u64,
    pub brand: Option<String>,
    pub model: Option<String>,
    /// A serial number for tools, a VIN for cars (PHP log 007).
    pub identifier: Option<String>,
    pub notes: Option<String>,
    #[default]
    pub custom_fields: CustomFields,
    /// The type, brand, model, identifier and searchable custom fields, normalized for search.
    #[serde(skip)]
    pub search_text: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub client: BelongsTo<Client>,
    #[belongs_to]
    pub asset_type: BelongsTo<AssetType>,
    #[has_many]
    pub owner_changes: HasMany<AssetOwnerChange>,
}

/// The values of the business's own fields, by key (PHP log 008).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, db::Json)]
#[serde(from = "Stored")]
pub struct CustomFields(pub Map<String, Value>);

/// PHP stored an asset without values as `[]`, the JSON of its empty array.
#[derive(Deserialize)]
#[serde(untagged)]
enum Stored {
    Fields(Map<String, Value>),
    Empty([(); 0]),
}

impl From<Stored> for CustomFields {
    fn from(stored: Stored) -> Self {
        match stored {
            Stored::Fields(fields) => Self(fields),
            Stored::Empty(_) => Self::default(),
        }
    }
}

impl Deref for CustomFields {
    type Target = Map<String, Value>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for CustomFields {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl SoftDeletes for Asset {
    fn deleted_at(&self) -> Option<&Timestamp> {
        self.deleted_at.as_ref()
    }
}

impl Hooks for Asset {
    async fn creating(asset: &mut Draft<Self>) -> laravel::Result<()> {
        let text = |column| asset.get(column).cloned().flatten();
        let (brand, model, identifier) = (text(Asset::brand), text(Asset::model), text(Asset::identifier));
        let type_id = asset.get(Asset::asset_type_id).copied();
        let custom_fields = asset.get(Asset::custom_fields).cloned().unwrap_or_default();

        let search_text = search_text_of(type_id, [brand, model, identifier], &custom_fields).await?;
        asset.set(Asset::search_text, search_text);

        Ok(())
    }

    async fn updating(&mut self, _changes: &Changes<Self>) -> laravel::Result<()> {
        let texts = [self.brand.clone(), self.model.clone(), self.identifier.clone()];
        self.search_text = search_text_of(Some(self.asset_type_id), texts, &self.custom_fields).await?;

        Ok(())
    }
}

async fn search_text_of(
    type_id: Option<u64>,
    [brand, model, identifier]: [Option<String>; 3],
    custom_fields: &Map<String, Value>,
) -> laravel::Result<String> {
    let type_name = match type_id {
        Some(id) => {
            AssetType::query()
                .filter(AssetType::id.eq(id))
                .value(AssetType::name)
                .await?
        }
        None => None,
    };
    let searchable = CustomField::searchable_keys().await?;

    Ok(Asset::compose_search_text(
        type_name.as_deref(),
        [brand.as_deref(), model.as_deref(), identifier.as_deref()],
        custom_fields,
        &searchable,
    ))
}

impl Asset {
    /// The type, brand, model, identifier and searchable custom fields, normalized for search.
    pub fn compose_search_text(
        type_name: Option<&str>,
        [brand, model, identifier]: [Option<&str>; 3],
        custom_fields: &Map<String, Value>,
        searchable: &[String],
    ) -> String {
        let values: Vec<String> = searchable
            .iter()
            .map(|key| php_string(custom_fields.get(key)))
            .collect();

        search_text::normalize(
            [type_name, brand, model, identifier]
                .into_iter()
                .chain(values.iter().map(|value| Some(value.as_str()))),
        )
    }
}

/// A JSON value as PHP's `(string)` cast writes it.
fn php_string(value: Option<&Value>) -> String {
    match value {
        None | Some(Value::Null) | Some(Value::Bool(false)) => String::new(),
        Some(Value::Bool(true)) => "1".to_owned(),
        Some(Value::String(text)) => text.clone(),
        Some(Value::Number(number)) => match number.as_f64() {
            Some(float) if number.is_f64() && float.fract() == 0.0 => format!("{float:.0}"),
            _ => number.to_string(),
        },
        Some(other) => other.to_string(),
    }
}

#[factory(Asset)]
pub struct AssetFactory;

/// Brand, model, the type's position in the template, battery-powered, watts.
const CATALOG: [(&str, &str, usize, bool, Option<u32>); 20] = [
    ("Bosch", "GSB 13 RE", 0, false, Some(600)),
    ("Makita", "HP1631", 0, false, Some(710)),
    ("Makita", "DHP482", 1, true, None),
    ("Bosch", "GSR 18V-55", 1, true, None),
    ("DeWalt", "DCD796", 1, true, None),
    ("Makita", "HR2470", 2, false, Some(780)),
    ("Bosch", "GBH 2-26", 2, false, Some(830)),
    ("Hilti", "TE 30-A36", 2, true, None),
    ("Makita", "GA9020", 3, false, Some(2200)),
    ("Bosch", "GWS 7-125", 3, false, Some(720)),
    ("Metabo", "W 18 LTX 125", 3, true, None),
    ("Makita", "HS7601", 4, false, Some(1200)),
    ("Bosch", "PKS 55", 4, false, Some(1200)),
    ("Bosch", "PST 700 E", 5, false, Some(500)),
    ("Hilti", "SFC 22-A", 1, true, None),
    ("Stihl", "MS 180", 6, false, None),
    ("Husqvarna", "135 Mark II", 6, false, None),
    ("Einhell", "TC-IW 150", 7, false, Some(4000)),
    ("Stihl", "RMA 339", 8, true, None),
    ("Stihl", "FS 55", 9, false, None),
];

impl AssetFactory {
    /// A tool without a type: `from_template` gives it one.
    fn definition(fake: &mut Faker) -> impl IntoCreate<Asset> {
        create!(Asset {
            client: Client::factory(),
            identifier: fake.boolean(80).then(|| fake::bothify(fake, "#######??##")),
            ..
        })
    }

    /// Tools from the catalog, with the Power tool service template's types and fields, which the installation's seed
    /// adds. PHP's factory looked them up while creating; a Laravel Rust factory can't wait for the database there.
    pub async fn from_template(self) -> laravel::Result<Self> {
        let types = AssetType::query()
            .order_by(AssetType::position)
            .order_by(AssetType::id)
            .pluck(AssetType::id)
            .await?;
        let power_sources = CustomField::query()
            .filter(CustomField::entity.eq(CustomFieldEntity::Asset))
            .filter(CustomField::archived_at.is_null() & CustomField::key.eq("power_source"))
            .value(CustomField::options)
            .await?
            .flatten()
            .map(|options| options.0)
            .unwrap_or_default();
        let today = laravel::time::today();

        Ok(self.state(move |asset, fake| {
            let (brand, model, position, battery, watts) = *fake.pick(&CATALOG);
            let petrol = watts.is_none() && !battery;

            let mut fields = Map::new();
            if let Some(source) = power_sources.get(if battery {
                1
            } else if petrol {
                2
            } else {
                0
            }) {
                fields.insert("power_source".into(), source.as_str().into());
            }
            if battery {
                fields.insert("battery_platform".into(), format!("{brand} 18V").into());
            }
            if let Some(watts) = watts {
                fields.insert("power_watts".into(), watts.into());
            }
            if fake.boolean(50) {
                let purchased = fake.date_between(today.minus(6.years()), today.minus(1.month()));
                fields.insert("purchase_date".into(), purchased.to_string().into());
            }

            let asset = asset.brand(brand).model(model).custom_fields(CustomFields(fields));
            match types.get(position).or(types.first()) {
                Some(&type_id) => asset.asset_type_id(type_id),
                None => asset,
            }
        }))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::CustomFields;

    #[test]
    fn custom_fields_read_php_empty_list_as_no_values() {
        let empty: CustomFields = serde_json::from_value(json!([])).unwrap();
        let fields: CustomFields = serde_json::from_value(json!({ "power_watts": 600 })).unwrap();

        assert!(empty.is_empty());
        assert_eq!(fields.get("power_watts"), Some(&json!(600)));
        assert_eq!(serde_json::to_value(&empty).unwrap(), json!({}));
        assert!(serde_json::from_value::<CustomFields>(json!([1])).is_err());
    }
}
