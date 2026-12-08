use std::path::Path;

use laravel::config::Section;
use laravel::http::client;
use laravel::prelude::*;
use laravel::view::Html;
use serde_json::{Value, json};
use tokio::sync::OnceCell;

use crate::config::spa::Spa;

/// Signed-out browsers are sent here, so it's a route of its own: a fallback has no URL to redirect to.
#[laravel::auth::page(login)]
pub async fn login(spa: Section<Spa>) -> laravel::Result<Response> {
    shell(&spa).await
}

/// Every other page URL. A path that looks like a file gets a 404 instead, such as a script an update replaced.
pub async fn fallback(spa: Section<Spa>, request: Request) -> laravel::Result<Response> {
    let last_segment = request.path().rsplit('/').next().unwrap_or_default();
    if Path::new(last_segment).extension().is_some() {
        return Err(laravel::abort(404));
    }

    shell(&spa).await
}

/// Angular's index.html with the page config before `</head>`, never cached.
async fn shell(spa: &Spa) -> laravel::Result<Response> {
    let tag = format!(
        r#"<script id="app-config" type="application/json">{}</script>"#,
        script_safe(&page_config(spa))
    );
    let html = index_html(spa).await?.replacen("</head>", &format!("{tag}</head>"), 1);

    Ok(Html::raw(html).with_header("cache-control", "no-store"))
}

fn page_config(spa: &Spa) -> Value {
    let app = &laravel::config().app;

    json!({
        "app": {
            "name": app.name,
            "env": app.env.as_str(),
            "version": "dev",
        },
        // read from core.settings once the settings are ported
        "business": {
            "name": null,
            "vat_payer": false,
            "vat_rate": 17,
        },
        "locale": spa.locale,
        "languages": spa.languages,
        "user": null,
        "primeuiLicense": spa.primeui_license.as_deref().filter(|key| !key.is_empty()),
    })
}

/// JSON that can't close the script tag it sits in, like PHP's JSON_HEX_TAG.
fn script_safe(value: &Value) -> String {
    value
        .to_string()
        .replace('<', "\\u003c")
        .replace('>', "\\u003e")
        .replace('&', "\\u0026")
}

async fn index_html(spa: &Spa) -> laravel::Result<String> {
    if let Some(dev_server) = spa.dev_server.as_deref().filter(|url| !url.is_empty()) {
        let response = client::get(dev_server).accept("text/html").ensure_successful().await?;
        return Ok(response.text().into_owned());
    }

    // read once: a deploy restarts the process, so it can't go stale
    static INDEX_HTML: OnceCell<String> = OnceCell::const_new();
    let html = INDEX_HTML
        .get_or_try_init(|| async {
            let path = laravel::config().app.resource_path("spa/index.html");
            tokio::fs::read_to_string(path).await
        })
        .await?;

    Ok(html.clone())
}
