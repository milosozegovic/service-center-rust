use laravel::http::client;
use laravel::testing::prelude::*;

const INDEX_HTML: &str =
    "<!doctype html><html><head><title>Service Center</title></head><body><app-root></app-root></body></html>";

#[laravel::test]
async fn a_page_gets_angulars_index_html_with_the_config(app: Application) {
    let _http = client::fake().with("*", INDEX_HTML);

    app.get("/work-orders/42")
        .await
        .assert_ok()
        .assert_header("cache-control", "no-store")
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
