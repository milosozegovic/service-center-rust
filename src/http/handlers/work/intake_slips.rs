use laravel::prelude::*;
use laravel::routing::Bound;
use laravel::validation::{Rules, ValidatesRequest};
use serde_json::json;
use utoipa::ToSchema;

use crate::documents::work::IntakeSlip;
use crate::http::openapi::{AuthenticationException, AuthorizationException, ValidationException};
use crate::http::resources::Data;
use crate::http::resources::work::IntakeSlipSettingsResource;
use crate::models::User;
use crate::models::core::Setting;
use crate::models::work::WorkOrder;
use crate::policies::core::SettingsPolicy;
use crate::policies::work::WorkOrderPolicy;
use crate::support::validation as v;

/// The intake slip as a PDF, for the client (PHP log 021). A session route, not an API one, so a link opened from a
/// bookmark works, and someone signed out is sent to sign in.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    Bound(order): Bound<WorkOrder>,
) -> laravel::Result<Response> {
    user.authorize(WorkOrderPolicy::view, &order).await?;

    IntakeSlip::new(order).pdf().await
}

#[laravel::input]
#[derive(ToSchema)]
pub struct IntakeSlipSettingsRequest {
    /// Printed above the signatures, e.g. how long an unclaimed tool is kept. Empty prints none.
    terms: Option<String>,
}

impl ValidatesRequest for IntakeSlipSettingsRequest {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(SettingsPolicy::manage, ()).await
    }

    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        Ok(v::labels_in(
            rules.field("terms", [v::max_length(2000)]),
            "work.intake_slip",
            &["terms"],
        ))
    }
}

#[utoipa::path(
    get,
    path = "/settings/intake-slip",
    operation_id = "settings.intake-slip.show",
    tag = "IntakeSlipSettings",
    summary = "Get the terms printed on the intake slip",
    responses(
        (status = 200, description = "`IntakeSlipSettingsResource`", body = inline(Data<IntakeSlipSettingsResource>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
    ),
)]
pub async fn settings(
    Authenticated(user): Authenticated<User>,
) -> laravel::Result<Json<Data<IntakeSlipSettingsResource>>> {
    user.authorize(SettingsPolicy::manage, ()).await?;

    let setting = Setting::read("work_orders.intake_slip").await?;

    Ok(Json(Data::new(IntakeSlipSettingsResource::from(&setting))))
}

#[utoipa::path(
    put,
    path = "/settings/intake-slip",
    operation_id = "settings.intake-slip.update",
    tag = "IntakeSlipSettings",
    summary = "Change the terms printed on the intake slip (PHP log 021)",
    request_body = IntakeSlipSettingsRequest,
    responses(
        (status = 200, description = "`IntakeSlipSettingsResource`", body = inline(Data<IntakeSlipSettingsResource>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 422, response = ValidationException),
    ),
)]
pub async fn update_settings(
    Valid(input): Valid<IntakeSlipSettingsRequest>,
) -> laravel::Result<Json<Data<IntakeSlipSettingsResource>>> {
    let terms = input.terms.as_deref().unwrap_or_default().trim();
    Setting::write("work_orders.intake_slip", json!({ "terms": terms })).await?;

    let setting = Setting::read("work_orders.intake_slip").await?;

    Ok(Json(Data::new(IntakeSlipSettingsResource::from(&setting))))
}
