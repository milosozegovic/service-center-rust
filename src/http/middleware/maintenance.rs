use laravel::http::{Next, Request, Response, middleware};
use laravel::prelude::*;
use serde_json::json;

use crate::http::error_pages;
use crate::support::maintenance;

/// While `down` is in effect (ideas/021): 503 for everything, as JSON under `/api`, where the SPA says the app is
/// being updated, and the maintenance page elsewhere.
#[middleware]
pub async fn while_down(request: Request, next: Next) -> Response {
    if !maintenance::is_down() {
        return next.run(request).await;
    }

    let response = if request.path().starts_with("/api/") || request.expects_json() {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "message": "Service Unavailable" })),
        )
            .into_response()
    } else {
        error_pages::maintenance()
    };

    response.with_header("retry-after", "60")
}
