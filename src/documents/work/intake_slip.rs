use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde_json::{Value, json};

use crate::documents::{Format, inline, postal_city, render};
use crate::enums::core::{CustomFieldType, Language};
use crate::models::core::{CustomField, Location, Setting};
use crate::models::crm::Asset;
use crate::models::work::{WorkOrder, WorkOrderAccessory};
use crate::support::slug::slug;

/// What the client gets when they leave a tool (PHP log 021): the work order's number, the tool, the fault in their
/// words, and the shop's terms. Internal notes, the technician and prices stay off it.
pub struct IntakeSlip {
    order: WorkOrder,
    format: Format,
}

impl IntakeSlip {
    /// In the business's language, whoever prints it.
    pub fn new(order: WorkOrder) -> Self {
        Self::in_language(order, Language::installation())
    }

    pub fn in_language(order: WorkOrder, language: Language) -> Self {
        Self {
            order,
            format: Format::new(language),
        }
    }

    pub fn filename(&self) -> String {
        self.format
            .t_with("intake_slip.filename", &[("number", &slug(&self.order.number, '-'))])
    }

    pub async fn pdf(self) -> laravel::Result<Response> {
        let filename = self.filename();
        let data = self.data().await?;
        let pdf = render("work/intake-slip.typ", &data)?;

        Ok(inline(pdf, &filename))
    }

    /// Everything the template shows, already in the document's language.
    pub async fn data(mut self) -> laravel::Result<Value> {
        self.order
            .load((
                WorkOrder::location,
                WorkOrder::client,
                WorkOrder::asset.with(Asset::asset_type),
                WorkOrder::creator,
                WorkOrder::accessories.query(|accessories| {
                    accessories
                        .order_by(WorkOrderAccessory::position)
                        .order_by(WorkOrderAccessory::id)
                }),
            ))
            .await?;
        let (order, format) = (&self.order, &self.format);
        let t = |key: &str| format.t(&format!("intake_slip.{key}"));
        fn text(value: &Option<String>) -> Option<&str> {
            value.as_deref().map(str::trim).filter(|text| !text.is_empty())
        }

        // as on the work order's page, the location is only worth naming when there's more than one
        let location = if Location::query().count().await? > 1 {
            let location = &order.location;
            let phone = text(&location.phone).map(|phone| format!("{} {phone}", format.t("phone")));
            let parts: Vec<String> = [
                Some(location.name.clone()),
                text(&location.address).map(str::to_owned),
                phone,
            ]
            .into_iter()
            .flatten()
            .collect();
            Some(json!({ "label": format.t("location"), "text": parts.join(", ") }))
        } else {
            None
        };

        let client = &order.client;
        let client_lines: Vec<String> = [
            text(&client.phone).map(str::to_owned),
            text(&client.email).map(str::to_owned),
            {
                let parts: Vec<String> = [
                    text(&client.address).map(str::to_owned),
                    postal_city(client.postal_code.clone(), client.city.clone()),
                ]
                .into_iter()
                .flatten()
                .collect();
                (!parts.is_empty()).then(|| parts.join(", "))
            },
            text(&client.tax_number).map(|number| format!("{} {number}", format.t("tax_number"))),
            text(&client.vat_number).map(|number| format!("{} {number}", format.t("vat_number"))),
        ]
        .into_iter()
        .flatten()
        .collect();

        let asset = &order.asset;
        let type_name = format.label(&asset.asset_type.name);
        let brand_model = [asset.brand.as_deref(), asset.model.as_deref()]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" ")
            .trim()
            .to_owned();
        let mut tool_lines = Vec::new();
        if !brand_model.is_empty() {
            tool_lines.push(type_name.clone());
        }
        if let Some(identifier) = text(&asset.identifier) {
            tool_lines.push(format!("{}: {identifier}", t("serial_number")));
        }
        tool_lines.extend(self.asset_fields(asset).await?);

        let accessories: Vec<Value> = order
            .accessories
            .iter()
            .map(|accessory| {
                json!({
                    "description": accessory.description,
                    "serial": text(&accessory.serial_number)
                        .map(|serial| format.t_with("intake_slip.accessory_serial", &[("serial", serial)])),
                })
            })
            .collect();
        let terms = Setting::read("work_orders.intake_slip")
            .await?
            .get("terms")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .filter(|terms| !terms.is_empty());
        let shop = match &order.creator.as_ref() {
            Some(creator) => format!("{}: {}", t("shop_signature"), creator.name),
            None => t("shop_signature"),
        };

        Ok(json!({
            "lang": format.lang(),
            "title": format!("{} {}", t("title"), order.number),
            "business": format.business().await?,
            "heading": {
                "title": t("title"),
                "number": format.t_with("intake_slip.number", &[("number", &order.number)]),
                "received": format.t_with(
                    "intake_slip.received",
                    &[("date", &format.date_time(order.created_at))],
                ),
            },
            "location": location,
            "client": { "title": t("client"), "name": client.name, "lines": client_lines },
            "tool": {
                "title": t("tool"),
                "name": if brand_model.is_empty() { type_name } else { brand_model },
                "lines": tool_lines,
            },
            "fault": { "title": t("fault"), "text": order.fault_description },
            "visible_damage": text(&order.visible_damage)
                .map(|damage| json!({ "title": t("visible_damage"), "text": damage })),
            "accessories": { "title": t("accessories"), "items": accessories, "none": t("no_accessories") },
            "under_warranty": order.under_warranty.then(|| t("under_warranty")),
            "diagnostic_fee": self.diagnostic_fee()
                .map(|amount| format.t_with("intake_slip.diagnostic_fee", &[("amount", &amount)])),
            "terms": terms,
            "signatures": { "client": t("client_signature"), "shop": shop },
        }))
    }

    /// The tool's custom fields that have a value, with their labels.
    async fn asset_fields(&self, asset: &Asset) -> laravel::Result<Vec<String>> {
        let format = &self.format;
        let fields = CustomField::query()
            .scope(|query| CustomField::for_assets(query, Some(asset.asset_type_id)))
            .get()
            .await?;

        Ok(fields
            .iter()
            .filter_map(|field| {
                let value = asset.custom_fields.0.get(&field.key)?;
                if value.is_null() || value.as_str() == Some("") {
                    return None;
                }
                let shown = match field.r#type {
                    CustomFieldType::Checkbox => format.t(if value.as_bool() == Some(true) { "yes" } else { "no" }),
                    CustomFieldType::Date => value
                        .as_str()
                        .and_then(|date| date.get(..10)?.parse::<Date>().ok())
                        .map_or_else(|| value.to_string(), |date| format.date(date)),
                    CustomFieldType::Number => format.number(value),
                    CustomFieldType::Select => format.label(value.as_str().unwrap_or_default()),
                    CustomFieldType::Text => value.as_str().map_or_else(|| value.to_string(), str::to_owned),
                };

                Some(format!("{}: {shown}", format.label(&field.label)))
            })
            .collect())
    }

    /// The fee the client pays if the tool isn't repaired, unless the shop has already said it won't charge it.
    fn diagnostic_fee(&self) -> Option<String> {
        let order = &self.order;
        let gross = order.diagnostic_fee_gross.as_ref()?;
        if order.diagnostic_fee_applies == Some(false) {
            return None;
        }
        let amount = self.format.money(gross);
        let with_vat = order
            .diagnostic_fee_vat_rate
            .as_ref()
            .is_some_and(|rate| rate > &Decimal::from(0));

        Some(if with_vat {
            self.format.t_with("with_vat", &[("amount", &amount)])
        } else {
            amount
        })
    }
}
