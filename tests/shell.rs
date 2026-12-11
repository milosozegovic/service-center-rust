use app::enums::core::{Language, Role};
use app::models::User;
use app::models::core::Setting;
use app::testing::assign_role;
use laravel::http::client;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::Value;

const INDEX_HTML: &str =
    "<!doctype html><html><head><title>Service Center</title></head><body><app-root></app-root></body></html>";

#[laravel::test]
async fn a_page_gets_angulars_index_html_with_the_config(app: Application) {
    let _http = client::fake().with("*", INDEX_HTML);

    app.get("/work-orders/42")
        .await
        .assert_ok()
        .assert_header("cache-control", "no-store, private")
        .assert_see_html(r#"<script id="app-config" type="application/json">{"app":{"name":"#)
        .assert_see_html(r#""languages":["sr-Cyrl","sr-Latn","en"]"#)
        .assert_see_html("</script></head>")
        .assert_cookie_present("XSRF-TOKEN");
}

#[laravel::test]
async fn the_login_page_is_a_route_of_its_own(app: Application) {
    let _http = client::fake().with("*", INDEX_HTML);

    app.get("/login")
        .await
        .assert_ok()
        .assert_see_html(r#"<script id="app-config""#);
}

fn app_named_like_a_script() -> Application {
    app::testing::configure()
        .with_env("APP_NAME", "</script><script>alert(1)</script>")
        .create()
}

#[laravel::test(app = app_named_like_a_script)]
async fn the_config_cannot_close_its_script_tag(app: Application) {
    let _http = client::fake().with("*", INDEX_HTML);

    app.get("/")
        .await
        .assert_ok()
        .assert_see_html("\"name\":\"\\u003c/script\\u003e\\u003cscript\\u003ealert(1)\\u003c/script\\u003e\"")
        .assert_dont_see_html("<script>alert(1)");
}

#[laravel::test]
async fn a_missing_file_is_a_404_rather_than_the_shell(app: Application) {
    let http = client::fake().with("*", INDEX_HTML);

    app.get("/chunk-OLD123.js").await.assert_not_found();

    http.assert_sent_count(0);
}

#[laravel::test]
async fn unknown_api_paths_are_json_404s(app: Application) {
    app.get("/api/nothing-here")
        .await
        .assert_not_found()
        .assert_json(json!({ "message": "Not Found" }));
}

#[laravel::test]
async fn the_csrf_cookie_route_sets_a_fresh_token(app: Application) {
    app.get("/api/csrf-cookie")
        .await
        .assert_no_content()
        .assert_cookie_present("XSRF-TOKEN");
}

/// The config block the shell injects for Angular.
fn page_config(response: &TestResponse) -> Value {
    let html = response.text();
    let json = html
        .split_once(r#"<script id="app-config" type="application/json">"#)
        .and_then(|(_, rest)| rest.split_once("</script>"))
        .map(|(json, _)| json)
        .expect("the config block");

    serde_json::from_str(json).expect("JSON")
}

#[laravel::test]
async fn serves_the_shell_to_a_signed_out_visitor_in_the_default_language(app: Application) {
    let _http = client::fake().with("*", INDEX_HTML);

    let response = app.get("/login").await;
    let config = page_config(&response);

    assert_eq!(config["user"], Value::Null);
    assert_eq!(config["app"]["version"], "dev");
    assert_eq!(config["locale"], "sr-Cyrl");
    assert_eq!(config["languages"], json!(["sr-Cyrl", "sr-Latn", "en"]));
    assert_eq!(
        config["business"],
        json!({ "name": null, "vat_payer": false, "vat_rate": 17 })
    );
}

#[laravel::test]
async fn serves_the_shell_in_the_signed_in_users_language_with_the_user(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("*", INDEX_HTML);
    let user = create!(User::factory() { name: "Марко", language: Language::SerbianLatin }).await?;
    assign_role(&user, Role::Technician).await?;

    let response = app.get("/work-orders/1").acting_as(&user).await;
    let config = page_config(&response);

    assert_eq!(config["locale"], "sr-Latn");
    assert_eq!(config["user"]["name"], "Марко");
    assert_eq!(config["user"]["roles"], json!(["technician"]));

    Ok(())
}

#[laravel::test]
async fn keeps_a_business_name_from_closing_the_config_script(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("*", INDEX_HTML);
    let name = "Сервис </script><script>alert(1)</script>";
    create!(Setting {
        key: "business",
        value: json!({ "name": name, "vat_payer": true, "vat_rate": 17 })
    })
    .await?;

    let response = app.get("/login").await;

    response.assert_dont_see_html("<script>alert(1)");
    assert_eq!(
        page_config(&response)["business"],
        json!({ "name": name, "vat_payer": true, "vat_rate": 17 })
    );

    Ok(())
}

#[laravel::test]
async fn every_response_gets_the_security_headers(app: Application) {
    let _http = client::fake().with("*", INDEX_HTML);

    for response in [
        app.get("/login").await,
        app.get("/api/nothing-here").await,
        app.get("/api/user").await,
    ] {
        response
            .assert_header("x-content-type-options", "nosniff")
            .assert_header("x-frame-options", "DENY")
            .assert_header("referrer-policy", "same-origin")
            .assert_header("x-robots-tag", "noindex, nofollow")
            .assert_header_missing("strict-transport-security");
    }
}
