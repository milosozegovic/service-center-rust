use laravel::db;
use laravel::prelude::*;
use laravel::validation::{Rules, ValidatesRequest};
use serde_json::{Map, Value};
use utoipa::ToSchema;

use crate::actions::inventory::reprice_items;
use crate::http::openapi::{AuthenticationException, AuthorizationException, ValidationException};
use crate::http::resources::Data;
use crate::http::resources::core::BusinessProfileResource;
use crate::models::User;
use crate::models::core::Setting;
use crate::policies::core::SettingsPolicy;
use crate::support::money;
use crate::support::validation as v;

#[laravel::input]
#[derive(ToSchema)]
pub struct BusinessProfileRequest {
    /// Shown in the header, e.g. "Сервис алата Петровић".
    #[schema(value_type = String, required = true)]
    name: Option<String>,
    /// The registered name, for documents.
    legal_name: Option<String>,
    address: Option<String>,
    postal_code: Option<String>,
    city: Option<String>,
    phone: Option<String>,
    email: Option<String>,
    /// JIB, 13 digits.
    tax_number: Option<String>,
    /// PDV number, 12 digits.
    vat_number: Option<String>,
    /// In the VAT system; outside it, prices carry 0% (PHP log 006).
    #[schema(value_type = bool, required = true)]
    vat_payer: Option<bool>,
    /// A percentage, e.g. 17.
    #[schema(value_type = f64, required = true)]
    vat_rate: Option<Value>,
}

impl ValidatesRequest for BusinessProfileRequest {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(SettingsPolicy::manage, ()).await
    }

    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let rules = rules
            .field("name", [v::required(), v::max_length(100)])
            .field("legal_name", [v::max_length(255)])
            .field("address", [v::max_length(255)])
            .field("postal_code", [v::max_length(20)])
            .field("city", [v::max_length(100)])
            .field("phone", [v::max_length(50)])
            .field("email", [v::email(), v::max_length(255)])
            .field("tax_number", [v::digits(13)])
            .field("vat_number", [v::digits(12)])
            .field("vat_payer", [v::required()])
            .field(
                "vat_rate",
                [
                    v::required(),
                    v::numeric(),
                    v::at_least(0),
                    v::at_most(100),
                    v::decimal_places(2),
                ],
            );

        Ok(v::labels_in(rules, "core.business", &FIELDS))
    }
}

const FIELDS: [&str; 11] = [
    "name",
    "legal_name",
    "address",
    "postal_code",
    "city",
    "phone",
    "email",
    "tax_number",
    "vat_number",
    "vat_payer",
    "vat_rate",
];

impl BusinessProfileRequest {
    /// The setting as the PHP version stored it: the rate as a JSON number.
    fn profile(self) -> Map<String, Value> {
        let rate = self.vat_rate.unwrap_or(Value::from(0));
        let text = match &rate {
            Value::String(text) => text.trim().to_owned(),
            other => other.to_string(),
        };
        let rate = text
            .parse::<i64>()
            .map(Value::from)
            .or_else(|_| text.parse::<f64>().map(Value::from))
            .unwrap_or(rate);

        Map::from_iter([
            ("name".to_owned(), Value::from(self.name)),
            ("legal_name".to_owned(), Value::from(self.legal_name)),
            ("address".to_owned(), Value::from(self.address)),
            ("postal_code".to_owned(), Value::from(self.postal_code)),
            ("city".to_owned(), Value::from(self.city)),
            ("phone".to_owned(), Value::from(self.phone)),
            ("email".to_owned(), Value::from(self.email)),
            ("tax_number".to_owned(), Value::from(self.tax_number)),
            ("vat_number".to_owned(), Value::from(self.vat_number)),
            ("vat_payer".to_owned(), Value::from(self.vat_payer.unwrap_or(false))),
            ("vat_rate".to_owned(), rate),
        ])
    }
}

#[utoipa::path(
    get,
    path = "/settings/business",
    operation_id = "settings.business.show",
    tag = "BusinessProfile",
    summary = "Get the business's name, contact details and VAT setting",
    responses(
        (status = 200, description = "`BusinessProfileResource`", body = inline(Data<BusinessProfileResource>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
    ),
)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Data<BusinessProfileResource>>> {
    user.authorize(SettingsPolicy::manage, ()).await?;

    Ok(Json(Data::new(Setting::read("business").await?.into())))
}

#[utoipa::path(
    put,
    path = "/settings/business",
    operation_id = "settings.business.update",
    tag = "BusinessProfile",
    summary = "Update the business's name, contact details and VAT setting. A new VAT rate, or joining or leaving the VAT system, recalculates the items' prices from the typed amounts",
    request_body = BusinessProfileRequest,
    responses(
        (status = 200, description = "`BusinessProfileResource`", body = inline(Data<BusinessProfileResource>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 422, response = ValidationException),
    ),
)]
pub async fn update(
    Valid(input): Valid<BusinessProfileRequest>,
) -> laravel::Result<Json<Data<BusinessProfileResource>>> {
    db::transaction(async |_| {
        let rate = money::vat_rate().await?;
        Setting::write("business", Value::Object(input.profile())).await?;

        let new_rate = money::vat_rate().await?;
        if new_rate != rate {
            reprice_items(&new_rate).await?;
        }

        Ok(())
    })
    .await?;

    Ok(Json(Data::new(Setting::read("business").await?.into())))
}
