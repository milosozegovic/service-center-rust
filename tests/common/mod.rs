use app::http::openapi::ApiDoc;
use laravel::testing::TestResponse;
use serde_json::{Value, json};
use utoipa::OpenApi;

/// Checks a successful response against what the API description promises for the operation, so an annotation
/// can't drift from the JSON (ideas/014). The description's success status is Scramble's, which may differ from the
/// response's, as for `clients.store`.
pub fn assert_described(response: &TestResponse, operation_id: &str) {
    let document = serde_json::to_value(ApiDoc::openapi()).expect("the description serializes");
    let operation = document["paths"]
        .as_object()
        .into_iter()
        .flat_map(|paths| paths.values())
        .flat_map(|path| path.as_object().into_iter().flat_map(|methods| methods.values()))
        .find(|operation| operation["operationId"] == operation_id)
        .unwrap_or_else(|| panic!("no operation {operation_id}"));
    let success = operation["responses"]
        .as_object()
        .and_then(|responses| responses.iter().find(|(status, _)| status.starts_with('2')))
        .map(|(_, response)| response)
        .expect("a success response");

    let Some(schema) = success.pointer("/content/application~1json/schema") else {
        return assert_eq!(response.text(), "", "{operation_id} describes no body");
    };
    let mut schema = schema.clone();
    schema["components"] = json!(document["components"]);

    let validator = jsonschema::validator_for(&schema).expect("the description's schemas are valid");
    let body: Value = response.json();
    let errors: Vec<String> = validator.iter_errors(&body).map(|error| error.to_string()).collect();

    assert!(
        errors.is_empty(),
        "{operation_id} doesn't match its description: {errors:#?}\n{body:#}"
    );
}
