use laravel::db::{Builder, Condition, Json};
use laravel::model::{BelongsTo, model};
use laravel::routing::RouteModel;
use laravel::time::Timestamp;
use laravel::validation::Rule;
use serde_json::{Number, Value};

use crate::enums::core::{CustomFieldEntity, CustomFieldType};
use crate::models::crm::AssetType;
use crate::support::validation as v;
use crate::support::{serbian_latin, slug};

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

impl CustomField {
    /// The fields of tools.
    pub fn of_assets() -> Condition {
        CustomField::entity.eq(CustomFieldEntity::Asset)
    }

    /// The active fields of a tool of this type, in form order: those without a type apply to every type.
    pub fn for_assets(query: Builder<CustomField>, asset_type_id: Option<u64>) -> Builder<CustomField> {
        let query = query.filter(Self::of_assets() & CustomField::archived_at.is_null());
        let query = match asset_type_id {
            Some(id) => query.filter(CustomField::asset_type_id.is_null() | CustomField::asset_type_id.eq(id)),
            None => query,
        };

        query.order_by(CustomField::position).order_by(CustomField::id)
    }

    /// The keys of the active searchable fields, which are part of a tool's search text.
    pub async fn searchable_keys() -> laravel::Result<Vec<String>> {
        CustomField::query()
            .scope(|query| Self::for_assets(query, None))
            .filter(CustomField::searchable.eq(true))
            .pluck(CustomField::key)
            .await
    }

    /// A key for a new field, made from its label: "Снага (W)" becomes `snaga_w`, with a number added when it's taken.
    pub fn key_for(label: &str, taken: &[String]) -> String {
        let slug: String = slug::slug(&serbian_latin::from_cyrillic(label), '_')
            .chars()
            .take(40)
            .collect();
        let slug = slug.trim_matches('_');
        let base = if slug.starts_with(|char: char| char.is_ascii_lowercase()) {
            slug.to_owned()
        } else {
            format!("field_{slug}").trim_matches('_').to_owned()
        };

        let mut key = base.clone();
        for suffix in 2.. {
            if !taken.contains(&key) {
                break;
            }
            key = format!("{base}_{suffix}");
        }

        key
    }

    /// What a value must be, by the field's type. A select also accepts the value the tool already has, a choice
    /// that may have been removed since (PHP log 017).
    pub fn rules(&self, current: Option<&Value>) -> Vec<Rule> {
        let mut rules = if self.required { vec![v::required()] } else { Vec::new() };

        match self.r#type {
            CustomFieldType::Text => rules.extend([v::string(), v::max_length(255)]),
            CustomFieldType::Number => rules.push(v::numeric()),
            CustomFieldType::Date => rules.push(v::date()),
            CustomFieldType::Checkbox => rules.push(v::boolean()),
            CustomFieldType::Select => {
                let options = self
                    .options
                    .as_ref()
                    .map(|options| options.0.clone())
                    .unwrap_or_default();
                let current = current.and_then(Value::as_str).map(str::to_owned);
                rules.push(v::one_of(options.iter().chain(&current).map(String::as_str)));
            }
        }

        rules
    }

    /// A checked value as it's stored in the JSON column, or `None` for an empty one.
    pub fn cast(&self, value: &Value) -> Option<Value> {
        let text = match value {
            Value::Null => return None,
            Value::String(text) if text.is_empty() => return None,
            Value::String(text) => text.clone(),
            other => other.to_string(),
        };

        Some(match self.r#type {
            CustomFieldType::Number => number(value, &text),
            CustomFieldType::Checkbox => Value::Bool(match value {
                Value::Bool(checked) => *checked,
                _ => matches!(text.trim().to_lowercase().as_str(), "1" | "true" | "on" | "yes"),
            }),
            _ => Value::String(match value {
                Value::Bool(true) => "1".to_owned(),
                Value::Bool(false) => String::new(),
                _ => text,
            }),
        })
    }
}

/// A field of tools, as `/asset-fields/{asset_field}` names it: another entity's field is a 404, as PHP's
/// `abort_unless` made it.
#[derive(Clone)]
pub struct AssetField(pub CustomField);

impl RouteModel for AssetField {
    const PARAMETER: &'static str = "asset_field";
    type Key = u64;

    async fn find(id: u64) -> laravel::Result<Option<Self>> {
        let field = CustomField::query()
            .filter(CustomField::of_assets() & CustomField::id.eq(id))
            .first()
            .await?;

        Ok(field.map(AssetField))
    }
}

/// PHP's `$value + 0`: an integer when the text is one, otherwise a float.
fn number(value: &Value, text: &str) -> Value {
    if value.is_number() {
        return value.clone();
    }

    let text = text.trim();
    match text.parse::<i64>() {
        Ok(integer) => Value::from(integer),
        Err(_) => text
            .parse::<f64>()
            .ok()
            .and_then(Number::from_f64)
            .map_or(Value::Null, Value::Number),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The PHP version's keys for these labels.
    #[test]
    fn makes_keys_as_the_php_version_did() {
        let cases = [
            ("Снага (W)", "snaga_w"),
            ("Напајање", "napajanje"),
            ("Акумулаторска платформа", "akumulatorska_platforma"),
            ("Đurđevdan & Co.", "durdevdan_co"),
            ("  Boja -- kućišta  ", "boja_kucista"),
            ("123 broj", "field_123_broj"),
            ("Ø mjera", "o_mjera"),
            ("Dužina_kabla", "duzina_kabla"),
            ("Šifra @ servisu", "sifra_at_servisu"),
            ("ЉУБИЧАСТА Њива Џеп", "ljubicasta_njiva_dzep"),
            ("Ügen ße", "ugen_sse"),
            ("Prečnik (mm) / težina (kg)", "precnik_mm_tezina_kg"),
            (
                "Veoma dug naziv polja Veoma dug naziv polja Veoma dug naziv polja Veoma dug naziv polja ",
                "veoma_dug_naziv_polja_veoma_dug_naziv_po",
            ),
        ];

        for (label, key) in cases {
            assert_eq!(CustomField::key_for(label, &[]), key, "{label}");
        }
    }

    #[test]
    fn numbers_a_key_that_is_taken() {
        let taken = ["snaga_w".to_owned(), "snaga_w_2".to_owned()];

        assert_eq!(CustomField::key_for("Snaga (W)", &taken), "snaga_w_3");
    }
}
