use laravel::console::{Console, command};
use utoipa::OpenApi;

use crate::http::openapi::ApiDoc;

/// Write the API's OpenAPI document, which `make api-diff` turns into TypeScript types (ideas/005).
#[command("api:export")]
pub async fn api_export(
    /// Where to write it.
    path: String,
    console: &mut Console,
) -> laravel::Result<()> {
    tokio::fs::write(&path, ApiDoc::openapi().to_pretty_json()?).await?;
    console.success(format!("Wrote {path}."));

    Ok(())
}
