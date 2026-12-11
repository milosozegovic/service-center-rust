use app::enums::core::{Permission, Role};
use app::models::User;
use app::testing::assign_role;
use laravel::model::{create, update};
use laravel::testing::prelude::*;

async fn jovana() -> laravel::Result<User> {
    let user = create!(User::factory() { username: "jovana", email: "jovana@example.com" }).await?;
    assign_role(&user, Role::FrontDesk).await?;

    Ok(user)
}

#[laravel::test]
async fn signs_in_with_a_username_or_an_email_in_any_case(app: Application) -> laravel::Result<()> {
    let user = jovana().await?;

    for login in ["jovana", "JOVANA", "jovana@example.com", "Jovana@Example.com"] {
        app.post("/api/login")
            .json(json!({ "login": login, "password": "password" }))
            .await
            .assert_ok()
            .assert_exact_json(json!({ "two_factor": false }))
            .assert_authenticated_as(&user);
    }

    Ok(())
}

#[laravel::test]
async fn refuses_a_wrong_password(app: Application) -> laravel::Result<()> {
    jovana().await?;

    app.post("/api/login")
        .json(json!({ "login": "jovana", "password": "wrong" }))
        .await
        .assert_unprocessable()
        .assert_exact_json(json!({
            "message": "Подаци не одговарају ни једном налогу.",
            "errors": { "login": ["Подаци не одговарају ни једном налогу."] },
        }))
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn gives_a_deactivated_user_the_same_answer_as_a_wrong_password(app: Application) -> laravel::Result<()> {
    let mut user = jovana().await?;
    update!(user {
        deactivated_at: laravel::now()
    })
    .await?;

    app.post("/api/login")
        .json(json!({ "login": "jovana", "password": "password" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["login"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn names_the_missing_fields_as_the_php_version_did(app: Application) {
    app.post("/api/login").json(json!({})).await.assert_exact_json(json!({
        "message": "Поље Пријавите се је обавезно. (и још 1 грешака)",
        "errors": {
            "login": ["Поље Пријавите се је обавезно."],
            "password": ["Поље лозинка је обавезно."],
        },
    }));
}

#[laravel::test]
async fn stops_guessing_after_five_attempts_a_minute(app: Application) -> laravel::Result<()> {
    jovana().await?;

    for _ in 0..5 {
        app.post("/api/login")
            .json(json!({ "login": "jovana", "password": "wrong" }))
            .await
            .assert_unprocessable();
    }

    app.post("/api/login")
        .json(json!({ "login": "JOVANA", "password": "password" }))
        .await
        .assert_too_many_requests()
        .assert_exact_json(json!({ "message": "Too Many Attempts." }));

    app.post("/api/login")
        .json(json!({ "login": "jovana", "password": "password" }))
        .with_ip([203, 0, 113, 7])
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn keeps_the_api_from_signed_out_requests(app: Application) {
    app.get("/api/user")
        .await
        .assert_unauthorized()
        .assert_exact_json(json!({ "message": "Unauthenticated." }));
    app.post("/api/logout").await.assert_unauthorized();
    app.put("/api/user/password").await.assert_unauthorized();
    app.put("/api/user/language").await.assert_unauthorized();
}

#[laravel::test]
async fn returns_the_signed_in_user_with_roles_and_permissions(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { name: "Марко Марковић", username: "marko" }).await?;
    assign_role(&user, Role::Technician).await?;

    let response = app.get("/api/user").acting_as(&user).await;

    response
        .assert_ok()
        .assert_json_path("data.id", user.id)
        .assert_json_path("data.name", "Марко Марковић")
        .assert_json_path("data.username", "marko")
        .assert_json_path("data.roles", json!(["technician"]))
        .assert_json_path("data.language", "sr-Cyrl")
        .assert_json_path_where("data.permissions", |permissions: Vec<String>| {
            permissions.contains(&"work_orders.update".to_owned())
                && !permissions.contains(&"work_orders.create".to_owned())
        });

    Ok(())
}

#[laravel::test]
async fn lists_permissions_in_the_order_the_php_version_did(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    assign_role(&user, Role::Owner).await?;

    app.get("/api/user")
        .acting_as(&user)
        .await
        .assert_json_path("data.permissions", json!(Permission::ALL));

    Ok(())
}

#[laravel::test]
async fn signs_out(app: Application) -> laravel::Result<()> {
    let user = jovana().await?;

    app.post("/api/logout")
        .acting_as(&user)
        .await
        .assert_no_content()
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn signs_out_a_user_deactivated_while_signed_in(app: Application) -> laravel::Result<()> {
    let user = jovana().await?;
    let signed_in = app
        .post("/api/login")
        .json(json!({ "login": "jovana", "password": "password" }))
        .await;

    let mut deactivated = User::find_or_fail(user.id).await?;
    update!(deactivated {
        deactivated_at: laravel::now()
    })
    .await?;

    app.get("/api/user")
        .with_cookies_from(&signed_in)
        .await
        .assert_unauthorized()
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn a_signed_in_user_is_sent_home_from_the_sign_in_route(app: Application) -> laravel::Result<()> {
    let user = jovana().await?;

    app.post("/api/login")
        .acting_as(&user)
        .json(json!({ "login": "jovana", "password": "password" }))
        .await
        .assert_redirect_to("/");

    Ok(())
}

#[laravel::test]
async fn the_remember_me_cookie_signs_a_user_back_in(app: Application) -> laravel::Result<()> {
    let user = jovana().await?;

    let signed_in = app
        .post("/api/login")
        .json(json!({ "login": "jovana", "password": "password", "remember": true }))
        .await;
    let remember = signed_in.cookie("remember_web").expect("a remember-me cookie");

    app.get("/api/user")
        .cookie("remember_web", &remember)
        .await
        .assert_ok()
        .assert_json_path("data.id", user.id);

    let forgotten = app
        .post("/api/login")
        .json(json!({ "login": "jovana", "password": "password" }))
        .await;
    assert!(forgotten.cookie("remember_web").is_none());

    Ok(())
}

#[laravel::test]
async fn changing_your_password_keeps_your_session_and_ends_the_others(app: Application) -> laravel::Result<()> {
    jovana().await?;
    let sign_in = || {
        app.post("/api/login")
            .json(json!({ "login": "jovana", "password": "password" }))
    };
    let (here, elsewhere) = (sign_in().await, sign_in().await);

    let changed = app
        .put("/api/user/password")
        .with_cookies_from(&here)
        .json(json!({
            "current_password": "password",
            "password": "new-password",
            "password_confirmation": "new-password",
        }))
        .await;
    changed.assert_ok().assert_exact_json(json!(""));

    app.get("/api/user").with_cookies_from(&changed).await.assert_ok();
    app.get("/api/user")
        .with_cookies_from(&elsewhere)
        .await
        .assert_unauthorized();

    app.post("/api/login")
        .json(json!({ "login": "jovana", "password": "new-password" }))
        .with_ip([203, 0, 113, 7])
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_new_password_is_checked_as_the_php_version_did(app: Application) -> laravel::Result<()> {
    let user = jovana().await?;

    app.put("/api/user/password")
        .acting_as(&user)
        .json(json!({ "current_password": "wrong", "password": "short", "password_confirmation": "other" }))
        .await
        .assert_exact_json(json!({
            "message": "Унели сте лозинку која се не поклапа са Вашом лозинком. (и још 2 грешака)",
            "errors": {
                "current_password": ["Унели сте лозинку која се не поклапа са Вашом лозинком."],
                "password": [
                    "Поље лозинка мора садржати најмање 8 карактера.",
                    "Потврда поља лозинка се не поклапа.",
                ],
            },
        }));

    Ok(())
}
