use std::collections::HashMap;

use utoipa::openapi::OpenApi as Document;
use utoipa::openapi::{RefOr, Required};
use utoipa::{Modify, OpenApi, ToResponse};

use crate::http::handlers::core::{
    business_profile, current_user, locations, sessions, user_languages, user_passwords, users,
};
use crate::http::handlers::crm::{asset_fields, asset_types, assets, clients};
use crate::http::handlers::inventory::{item_movements, items, receipts, stock_adjustments, suppliers, units};
use crate::http::handlers::work::{
    assignees, diagnostic_fees, intake_slips, lines, status_changes, summary, work_order_numbering,
    work_order_statuses, work_orders,
};

/// The API as the SPA's generated types know it, with the PHP version's operation ids and schema names (ideas/005).
#[derive(OpenApi)]
#[openapi(
    servers((url = "/api")),
    paths(
        current_user::show,
        sessions::store,
        sessions::destroy,
        user_passwords::update,
        user_languages::update,
        clients::index,
        clients::store,
        clients::show,
        clients::update,
        clients::destroy,
        assets::index,
        assets::store,
        assets::show,
        assets::update,
        assets::destroy,
        asset_types::index,
        asset_types::store,
        asset_types::update,
        asset_types::order,
        asset_fields::index,
        asset_fields::store,
        asset_fields::update,
        asset_fields::order,
        work_orders::index,
        work_orders::store,
        work_orders::show,
        work_orders::update,
        status_changes::store,
        assignees::index,
        summary::show,
        work_order_statuses::index,
        work_order_statuses::store,
        work_order_statuses::update,
        work_order_statuses::order,
        work_order_numbering::show,
        work_order_numbering::update,
        business_profile::show,
        business_profile::update,
        locations::index,
        locations::store,
        locations::update,
        locations::order,
        users::index,
        users::store,
        users::update,
        units::index,
        units::categories,
        items::index,
        items::store,
        items::show,
        items::update,
        items::destroy,
        item_movements::index,
        stock_adjustments::store,
        receipts::index,
        receipts::store,
        receipts::show,
        suppliers::index,
        suppliers::store,
        suppliers::update,
        lines::store,
        lines::update,
        lines::destroy,
        diagnostic_fees::choose,
        diagnostic_fees::show,
        diagnostic_fees::update,
        intake_slips::settings,
        intake_slips::update_settings,
    ),
    components(responses(
        ValidationException,
        AuthenticationException,
        AuthorizationException,
        ModelNotFoundException,
    )),
    modifiers(&AsScrambleHadIt)
)]
pub struct ApiDoc;

struct AsScrambleHadIt;

impl Modify for AsScrambleHadIt {
    fn modify(&self, document: &mut Document) {
        // `GET /user` was a closure route without a name, so the SPA's types have it under its path, without an id
        if let Some(operation) = document.paths.paths.get_mut("/user").and_then(|path| path.get.as_mut()) {
            operation.operation_id = None;
        }

        // a body whose fields are all optional was optional itself
        if let Some(RefOr::T(body)) = document
            .paths
            .paths
            .get_mut("/settings/intake-slip")
            .and_then(|path| path.put.as_mut())
            .and_then(|operation| operation.request_body.as_mut())
        {
            body.required = Some(Required::False);
        }
    }
}

/// The error responses, as Scramble named them.
#[derive(ToResponse)]
#[response(description = "Validation error")]
#[allow(dead_code)]
pub struct ValidationException {
    /// Errors overview.
    message: String,
    /// A detailed description of each field that failed validation.
    errors: HashMap<String, Vec<String>>,
}

#[derive(ToResponse)]
#[response(description = "Unauthenticated")]
#[allow(dead_code)]
pub struct AuthenticationException {
    /// Error overview.
    message: String,
}

#[derive(ToResponse)]
#[response(description = "Authorization error")]
#[allow(dead_code)]
pub struct AuthorizationException {
    /// Error overview.
    message: String,
}

#[derive(ToResponse)]
#[response(description = "Not found")]
#[allow(dead_code)]
pub struct ModelNotFoundException {
    /// Error overview.
    message: String,
}
