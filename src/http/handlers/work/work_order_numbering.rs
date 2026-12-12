use laravel::db;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::{Rules, ValidatesRequest};
use serde_json::Value;
use utoipa::ToSchema;

use crate::actions::work::Numbering;
use crate::http::openapi::{AuthenticationException, AuthorizationException, ValidationException};
use crate::http::resources::Data;
use crate::http::resources::work::WorkOrderNumberingResource;
use crate::models::User;
use crate::models::core::Setting;
use crate::policies::core::SettingsPolicy;
use crate::support::validation as v;

#[laravel::input]
#[derive(ToSchema)]
pub struct WorkOrderNumberingRequest {
    /// Put before every number, e.g. "RN-". Letters, digits and - / . _
    prefix: Option<String>,
    /// "{prefix}{year}-{0001}", restarting at 1 each year, instead of a plain counter.
    #[schema(value_type = bool, required = true)]
    yearly: Option<bool>,
    /// The next work order's number; numbers already taken are skipped.
    #[schema(value_type = i64, required = true)]
    next: Option<Value>,
}

impl ValidatesRequest for WorkOrderNumberingRequest {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(SettingsPolicy::manage, ()).await
    }

    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let rules = rules
            .field("prefix", [v::max_length(10), v::regex(r"^[\pL\pN\-/._]*$")])
            .field("yearly", [v::required()])
            .field(
                "next",
                [v::required(), v::integer(), v::at_least(1), v::at_most(9_999_999)],
            );

        Ok(v::labels_in(rules, "work.numbering", &["prefix", "yearly", "next"]))
    }
}

#[utoipa::path(
    get,
    path = "/settings/work-order-numbering",
    operation_id = "settings.work-order-numbering.show",
    tag = "WorkOrderNumbering",
    summary = "Get how work orders are numbered, with the next number",
    responses(
        (status = 200, description = "`WorkOrderNumberingResource`", body = inline(Data<WorkOrderNumberingResource>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
    ),
)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Data<WorkOrderNumberingResource>>> {
    user.authorize(SettingsPolicy::manage, ()).await?;

    let numbering = serde_json::from_value(Value::Object(Setting::read("work_orders.numbering").await?))?;

    Ok(Json(Data::new(WorkOrderNumberingResource::of(numbering).await?)))
}

#[utoipa::path(
    put,
    path = "/settings/work-order-numbering",
    operation_id = "settings.work-order-numbering.update",
    tag = "WorkOrderNumbering",
    summary = "Change how work orders are numbered. Existing work orders keep their numbers",
    request_body = WorkOrderNumberingRequest,
    responses(
        (status = 200, description = "`WorkOrderNumberingResource`", body = inline(Data<WorkOrderNumberingResource>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 422, response = ValidationException),
    ),
)]
pub async fn update(
    Valid(input): Valid<WorkOrderNumberingRequest>,
) -> laravel::Result<Json<Data<WorkOrderNumberingResource>>> {
    let numbering = Numbering {
        prefix: input.prefix.unwrap_or_default(),
        yearly: input.yearly.unwrap_or(false),
        next: input.next.as_ref().and_then(number).unwrap_or(1),
        // a yearly number continues from the next number entered, this year
        year: i32::from(laravel::now().year()),
    };

    db::transaction(async |_| {
        // the same lock intake takes, so a number being given out isn't overwritten
        let mut setting = Setting::query()
            .filter(Setting::key.eq("work_orders.numbering"))
            .lock_for_update()
            .first()
            .await?
            .ok_or_else(|| laravel::Error::msg("the work_orders.numbering setting is missing"))?;
        update!(setting {
            value: serde_json::to_value(&numbering)?
        })
        .await?;

        Ok(())
    })
    .await?;

    Ok(Json(Data::new(WorkOrderNumberingResource::of(numbering).await?)))
}

fn number(value: &Value) -> Option<u64> {
    match value {
        Value::String(text) => text.trim().parse().ok(),
        other => other.as_u64(),
    }
}
