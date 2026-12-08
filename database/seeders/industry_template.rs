use laravel::db::{self, Json, seeder};
use laravel::model::create;
use serde::Deserialize;

use crate::enums::core::{CustomFieldEntity, CustomFieldType};
use crate::enums::work::{StatusColor, WorkStage};
use crate::models::core::CustomField;
use crate::models::crm::AssetType;
use crate::models::work::WorkOrderStatus;

/// The "Power tool service" industry template (PHP log 008, 015): applied once when an installation is set up, after
/// which the business owns its copy. Labels are Serbian Cyrillic, converted for `sr-Latn`, and English.
const TEMPLATE: &str = include_str!("../templates/power-tool-service.json");

#[derive(Deserialize)]
struct Template {
    asset_types: Vec<Labels>,
    asset_fields: Vec<Field>,
    work_order_statuses: Vec<Status>,
}

#[derive(Deserialize)]
struct Labels {
    sr: String,
    en: String,
}

#[derive(Deserialize)]
struct Field {
    key: String,
    label: Labels,
    r#type: CustomFieldType,
    #[serde(default)]
    options: Option<Vec<Labels>>,
    #[serde(default)]
    searchable: bool,
}

#[derive(Deserialize)]
struct Status {
    name: Labels,
    stage: WorkStage,
    color: StatusColor,
}

impl Labels {
    fn text(&self) -> String {
        super::label(&self.sr, &self.en)
    }
}

/// Applies the template in the installation's language (PHP log 015, 016). Each part only while its table is empty:
/// an installation keeps what it already has, and gets parts added to the template later.
#[seeder]
pub async fn industry_template() -> laravel::Result<()> {
    let template: Template = serde_json::from_str(TEMPLATE).expect("the template is valid");

    db::transaction(async |_| {
        if !AssetType::query().exists().await? {
            for (position, labels) in (0..).zip(&template.asset_types) {
                create!(AssetType {
                    name: labels.text(),
                    position
                })
                .await?;
            }

            for (position, field) in (0..).zip(&template.asset_fields) {
                let options = field
                    .options
                    .as_ref()
                    .map(|options| Json(options.iter().map(Labels::text).collect()));

                create!(CustomField {
                    entity: CustomFieldEntity::Asset,
                    key: &field.key,
                    label: field.label.text(),
                    r#type: field.r#type,
                    options,
                    searchable: field.searchable,
                    position,
                })
                .await?;
            }
        }

        if !WorkOrderStatus::query().exists().await? {
            for (position, status) in (0..).zip(&template.work_order_statuses) {
                create!(WorkOrderStatus {
                    name: status.name.text(),
                    stage: status.stage,
                    color: status.color,
                    position,
                })
                .await?;
            }
        }

        Ok(())
    })
    .await
}
