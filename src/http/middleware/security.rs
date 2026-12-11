use laravel::http::{Next, Request, Response, middleware};

/// Headers for every response, error pages included (PHP log 022). The app is private, so search engines are asked to
/// stay out.
#[middleware]
pub async fn security_headers(request: Request, next: Next) -> Response {
    let strict_transport = request.is_secure() && laravel::config().app.env.is_production();

    let response = next
        .run(request)
        .await
        .with_header("x-content-type-options", "nosniff")
        .with_header("x-frame-options", "DENY")
        .with_header("referrer-policy", "same-origin")
        .with_header("x-robots-tag", "noindex, nofollow");

    if strict_transport {
        return response.with_header("strict-transport-security", "max-age=31536000");
    }

    response
}
