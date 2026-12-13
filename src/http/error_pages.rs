//! The pages a browser shows itself, such as a PDF's 404 or the maintenance page, in the business's language, as
//! laravel-lang gave the PHP version (PHP log 022). The SPA's own calls get JSON, as before.

use laravel::http::{Request, Response};
use laravel::prelude::*;
use laravel::view::Html;

use crate::enums::core::Language;
use crate::support::lang::t_in;

/// A minimal page: the status and its message, as Laravel's `errors::minimal` laid it out.
pub fn page(status: u16, title: &str, message: &str) -> Response {
    let language = Language::installation();
    let html = format!(
        r#"<!DOCTYPE html>
<html lang="{lang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
<style>
body {{ margin: 0; font-family: ui-sans-serif, system-ui, sans-serif; background: #f3f4f6; color: #6b7280; }}
main {{ display: flex; min-height: 100vh; align-items: center; justify-content: center; gap: 1rem; padding: 1rem; }}
.status {{ padding-right: 1rem; border-right: 1px solid #9ca3af; font-size: 1.125rem; letter-spacing: 0.05em; }}
.message {{ font-size: 1.125rem; letter-spacing: 0.05em; }}
</style>
</head>
<body><main><div class="status">{status}</div><div class="message">{message}</div></main></body>
</html>
"#,
        lang = language.code(),
        title = escape(title),
        message = escape(message),
    );

    Html::raw(html)
        .with_status(status)
        .with_header("cache-control", "no-store, private")
}

/// The maintenance page while `bin/deploy` updates the app.
pub fn maintenance() -> Response {
    let language = Language::installation();

    page(
        503,
        &t_in(language, "errors.maintenance.title"),
        &t_in(language, "errors.maintenance.message"),
    )
}

/// The framework's English HTML error pages, in the business's language. The debug page stays, and so does every
/// JSON answer.
pub fn localize(response: Response, request: &Request) -> Response {
    let status = response.status().as_u16();
    let html = response
        .headers()
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.starts_with("text/html"));
    let debug_page = status >= 500 && laravel::config().app.debug;
    if !html || debug_page || request.expects_json() || request.path().starts_with("/api/") {
        return response;
    }

    let message = match status {
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        419 => "Page Expired",
        429 => "Too Many Requests",
        500 => "Server Error",
        503 => "Service Unavailable",
        _ => return response,
    };
    let message = t_in(Language::installation(), message);
    let retry_after = response.headers().get("retry-after").cloned();
    let page = page(status, &message, &message);

    match retry_after {
        Some(value) => page.with_header("retry-after", value.to_str().unwrap_or_default().to_owned()),
        None => page,
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
