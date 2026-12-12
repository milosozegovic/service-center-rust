use laravel::model::update;
use laravel::prelude::*;
use laravel::routing::Bound;
use laravel::validation::{Rules, ValidatesRequest, invalid};
use serde_json::{Value, json};
use utoipa::ToSchema;

use super::work_orders::details;
use crate::actions::work::diagnostic_fee;
use crate::http::openapi::{
    AuthenticationException, AuthorizationException, ModelNotFoundException, ValidationException,
};
use crate::http::resources::Data;
use crate::http::resources::work::{DiagnosticFeeResource, WorkOrderResource};
use crate::models::User;
use crate::models::core::Setting;
use crate::models::work::WorkOrder;
use crate::policies::core::SettingsPolicy;
use crate::policies::work::WorkOrderPolicy;
use crate::support::lang::t;
use crate::support::validation as v;
use crate::support::{decimal, money};

#[laravel::input]
#[derive(ToSchema)]
pub struct DiagnosticFeeRequest {
    /// Whether new work orders get the fee.
    #[schema(value_type = bool, required = true)]
    enabled: Option<bool>,
    /// The fee as typed; required while it's charged.
    #[schema(value_type = Option<f64>)]
    price: Option<Value>,
    /// Whether `price` includes VAT.
    #[schema(value_type = bool, required = false)]
    price_includes_vat: Option<bool>,
}

impl ValidatesRequest for DiagnosticFeeRequest {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(SettingsPolicy::manage, ()).await
    }

    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let mut price = vec![
            v::numeric(),
            v::at_least(0),
            v::at_most("99999999.99"),
            v::decimal_places(2),
        ];
        if self.enabled == Some(true) {
            price.insert(
                0,
                v::required_if_accepted(&v::attribute_in("work.diagnostic_fee", "enabled")),
            );
        }

        let rules = rules.field("enabled", [v::required()]).field("price", price);

        Ok(v::labels_in(
            rules,
            "work.diagnostic_fee",
            &["enabled", "price", "price_includes_vat"],
        ))
    }
}

#[laravel::input]
#[derive(ToSchema)]
pub struct OrderDiagnosticFee {
    /// true or false, or null for automatic.
    #[schema(value_type = Option<bool>, required = true)]
    applies: Option<bool>,
}

impl ValidatesRequest for OrderDiagnosticFee {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        let order: WorkOrder = request.model("work_order").await?;

        request.can(WorkOrderPolicy::update, &order).await
    }

    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        Ok(v::labels(rules.field("applies", [v::present()]), &["applies"]))
    }
}

#[utoipa::path(
    get,
    path = "/settings/diagnostic-fee",
    operation_id = "settings.diagnostic-fee.show",
    tag = "DiagnosticFee",
    summary = "Get the diagnostic fee setting",
    responses(
        (status = 200, description = "`DiagnosticFeeResource`", body = inline(Data<DiagnosticFeeResource>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
    ),
)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Data<DiagnosticFeeResource>>> {
    user.authorize(SettingsPolicy::manage, ()).await?;

    Ok(Json(Data::new(setting().await?)))
}

#[utoipa::path(
    put,
    path = "/settings/diagnostic-fee",
    operation_id = "settings.diagnostic-fee.update",
    tag = "DiagnosticFee",
    summary = "Change the diagnostic fee. Work orders already taken in keep the fee they got (PHP log 019)",
    request_body = DiagnosticFeeRequest,
    responses(
        (status = 200, description = "`DiagnosticFeeResource`", body = inline(Data<DiagnosticFeeResource>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 422, response = ValidationException),
    ),
)]
pub async fn update(Valid(input): Valid<DiagnosticFeeRequest>) -> laravel::Result<Json<Data<DiagnosticFeeResource>>> {
    // the price as typed, as text, as the PHP version stored it
    let price = input
        .price
        .as_ref()
        .and_then(decimal::of)
        .map(|price| price.to_string());
    Setting::write(
        "work_orders.diagnostic_fee",
        json!({
            "enabled": input.enabled.unwrap_or(false),
            "price": price,
            "price_includes_vat": input.price_includes_vat.unwrap_or(false),
        }),
    )
    .await?;

    Ok(Json(Data::new(setting().await?)))
}

#[utoipa::path(
    put,
    path = "/work-orders/{workOrder}/diagnostic-fee",
    operation_id = "work-orders.diagnostic-fee",
    tag = "WorkOrderDiagnosticFee",
    summary = "Charge the diagnostic fee or not, or leave it automatic: charged while the work order has no lines (PHP log 019)",
    params(("workOrder" = i64, Path, description = "The work order ID")),
    request_body = inline(OrderDiagnosticFee),
    responses(
        (status = 200, description = "`WorkOrderResource`", body = inline(Data<WorkOrderResource>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 404, response = ModelNotFoundException),
        (status = 422, response = ValidationException),
    ),
)]
pub async fn choose(
    Bound(mut order): Bound<WorkOrder>,
    Valid(input): Valid<OrderDiagnosticFee>,
) -> laravel::Result<Json<Data<WorkOrderResource>>> {
    // a work order taken in while the fee was off gets today's fee, if there is one
    if input.applies == Some(true) && order.diagnostic_fee_net.is_none() {
        let Some(fee) = diagnostic_fee().await? else {
            invalid!(applies => t("work.errors.no_diagnostic_fee"));
        };
        update!(order {
            diagnostic_fee_net: fee.net,
            diagnostic_fee_gross: fee.gross,
            diagnostic_fee_includes_vat: fee.includes_vat,
            diagnostic_fee_vat_rate: fee.rate,
        })
        .await?;
    }

    update!(order {
        diagnostic_fee_applies: input.applies
    })
    .await?;

    Ok(Json(Data::new(details(order).await?)))
}

async fn setting() -> laravel::Result<DiagnosticFeeResource> {
    let setting = Setting::read("work_orders.diagnostic_fee").await?;

    Ok(DiagnosticFeeResource::new(&setting, &money::vat_rate().await?))
}
