mod common;

use app::enums::core::{Language, Role};
use app::models::User;
use app::testing::assign_role;
use common::assert_described;
use laravel::hash;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::Value;

async fn user(role: Role, username: Option<&str>) -> laravel::Result<User> {
    let user = match username {
        Some(username) => create!(User::factory() { username: username }).await?,
        None => create!(User::factory() {}).await?,
    };
    assign_role(&user, role).await?;

    Ok(user)
}

async fn signed_in(language: Language) -> laravel::Result<User> {
    let user = create!(User::factory() { language: language }).await?;
    assign_role(&user, Role::Owner).await?;

    Ok(user)
}

fn account(changes: Value) -> Value {
    let mut account = json!({
        "name": "Јована Јовић",
        "username": "jovana",
        "role": "front_desk",
        "password": "lozinka123",
    });
    if let (Some(account), Some(changes)) = (account.as_object_mut(), changes.as_object()) {
        account.extend(changes.clone());
    }

    account
}

fn errors(response: &TestResponse) -> Vec<String> {
    response.json()["errors"]
        .as_object()
        .map(|errors| errors.keys().cloned().collect())
        .unwrap_or_default()
}

#[laravel::test]
async fn adds_a_user_who_can_then_sign_in(app: Application) -> laravel::Result<()> {
    let owner = signed_in(Language::SerbianCyrillic).await?;

    let added = app.post("/api/users").acting_as(&owner).json(account(json!({}))).await;
    added
        .assert_created()
        .assert_json_path("data.role", "front_desk")
        .assert_json_path("data.username", "jovana")
        .assert_json_path("data.active", true);
    assert_described(&added, "users.store");

    app.post("/api/login")
        .json(json!({ "login": "jovana", "password": "lozinka123" }))
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn needs_a_username_or_an_email_unique_in_any_case(app: Application) -> laravel::Result<()> {
    let owner = signed_in(Language::SerbianCyrillic).await?;
    let post = |data: Value| app.post("/api/users").acting_as(&owner).json(data);

    let neither = post(account(json!({ "username": null, "email": null }))).await;
    assert_eq!(errors(&neither), ["username", "email"]);

    post(account(json!({}))).await.assert_created();

    let taken = post(account(json!({ "username": "JOVANA" }))).await;
    assert_eq!(errors(&taken), ["username"]);
    let symbols = post(account(json!({ "username": "jo vana!" }))).await;
    assert_eq!(errors(&symbols), ["username"]);

    post(account(json!({ "username": null, "email": "Jovana@Example.com" })))
        .await
        .assert_created()
        .assert_json_path("data.email", "jovana@example.com");

    Ok(())
}

#[laravel::test]
async fn gives_a_user_a_new_password_which_ends_their_sessions(app: Application) -> laravel::Result<()> {
    let owner = signed_in(Language::SerbianCyrillic).await?;
    let marko = user(Role::Technician, Some("marko")).await?;
    let elsewhere = app
        .post("/api/login")
        .json(json!({ "login": "marko", "password": "password" }))
        .await;
    app.get("/api/user").with_cookies_from(&elsewhere).await.assert_ok();

    let updated = app
        .put(format!("/api/users/{}", marko.id))
        .acting_as(&owner)
        .json(json!({ "name": marko.name, "username": "marko", "role": "technician", "password": "nova-lozinka" }))
        .await;
    updated.assert_ok();
    assert_described(&updated, "users.update");

    let marko = User::find_or_fail(marko.id).await?;
    assert!(hash::check("nova-lozinka", &marko.password).await);
    app.get("/api/user")
        .with_cookies_from(&elsewhere)
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn deactivates_and_reactivates_a_user(app: Application) -> laravel::Result<()> {
    let owner = signed_in(Language::SerbianCyrillic).await?;
    let technician = user(Role::Technician, None).await?;
    let update = |active: bool| {
        app.put(format!("/api/users/{}", technician.id))
            .acting_as(&owner)
            .json(json!({
                "name": technician.name,
                "email": technician.email,
                "role": "technician",
                "active": active,
            }))
    };

    update(false).await.assert_ok().assert_json_path("data.active", false);
    assert!(!User::find_or_fail(technician.id).await?.is_active());

    update(true).await.assert_ok().assert_json_path("data.active", true);
    let users = app.get("/api/users").acting_as(&owner).await;
    assert_described(&users, "users.index");
    let ids: Vec<u64> = users.json()["data"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|user| user["id"].as_u64())
        .collect();
    assert!(ids.contains(&technician.id));

    Ok(())
}

#[laravel::test]
async fn wont_let_you_deactivate_yourself_or_set_your_own_password_here(app: Application) -> laravel::Result<()> {
    let owner = signed_in(Language::SerbianCyrillic).await?;
    let me = |changes: Value| {
        let mut me = json!({ "name": owner.name, "email": owner.email, "role": "owner" });
        if let (Some(me), Some(changes)) = (me.as_object_mut(), changes.as_object()) {
            me.extend(changes.clone());
        }

        app.put(format!("/api/users/{}", owner.id)).acting_as(&owner).json(me)
    };

    me(json!({ "active": false }))
        .await
        .assert_unprocessable()
        .assert_exact_json(json!({
            "message": "Не можете деактивирати свој налог.",
            "errors": { "active": ["Не можете деактивирати свој налог."] },
        }));
    me(json!({ "password": "nova-lozinka" }))
        .await
        .assert_unprocessable()
        .assert_exact_json(json!({
            "message": "Своју лозинку мијењате у менију корисника.",
            "errors": { "password": ["Своју лозинку мијењате у менију корисника."] },
        }));

    Ok(())
}

#[laravel::test]
async fn keeps_at_least_one_active_owner(app: Application) -> laravel::Result<()> {
    let owner = signed_in(Language::SerbianCyrillic).await?;
    let admin = User::first_where(User::username.eq("admin"))
        .await?
        .expect("the seeded owner");
    let me = |role: &str| {
        app.put(format!("/api/users/{}", owner.id))
            .acting_as(&owner)
            .json(json!({ "name": owner.name, "email": owner.email, "role": role }))
    };

    // you remain, so the seeded owner can go
    app.put(format!("/api/users/{}", admin.id))
        .acting_as(&owner)
        .json(json!({ "name": admin.name, "username": "admin", "role": "owner", "active": false }))
        .await
        .assert_ok();

    me("manager").await.assert_unprocessable().assert_exact_json(json!({
        "message": "Мора остати бар један активан власник.",
        "errors": { "role": ["Мора остати бар један активан власник."] },
    }));

    user(Role::Owner, None).await?;

    me("manager").await.assert_ok().assert_json_path("data.role", "manager");

    Ok(())
}

#[laravel::test]
async fn lists_the_users_by_name_in_the_alphabet(app: Application) -> laravel::Result<()> {
    let owner = signed_in(Language::SerbianCyrillic).await?;
    for name in ["Чедомир", "Ђорђе", "Цвијета", "Дејан"] {
        create!(User::factory() { name: name }).await?;
    }

    let users = app.get("/api/users").acting_as(&owner).await;
    let names: Vec<String> = users.json()["data"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|user| user["name"].as_str().map(str::to_owned))
        .filter(|name| ["Чедомир", "Ђорђе", "Цвијета", "Дејан"].contains(&name.as_str()))
        .collect();

    assert_eq!(names, ["Дејан", "Ђорђе", "Цвијета", "Чедомир"]);

    Ok(())
}

#[laravel::test]
async fn words_the_errors_as_the_php_version_did(app: Application) -> laravel::Result<()> {
    let owner = signed_in(Language::SerbianCyrillic).await?;
    let post = |data: Value| app.post("/api/users").acting_as(&owner).json(data);

    post(json!({})).await.assert_unprocessable().assert_exact_json(json!({
        "message": "Поље име и презиме је обавезно. (и још 4 грешака)",
        "errors": {
            "name": ["Поље име и презиме је обавезно."],
            "username": ["Поље корисничко име је потребно када поље е-пошта није присутан."],
            "email": ["Поље е-пошта је потребно када поље корисничко име није присутан."],
            "role": ["Поље улога је обавезно."],
            "password": ["Поље лозинка је обавезно."],
        },
    }));
    post(json!({ "name": "Јована", "username": "jo vana!", "email": "x", "role": "boss", "password": "short" }))
        .await
        .assert_unprocessable()
        .assert_exact_json(json!({
            "message": "Поље корисничко име може садржати само слова, бројеве и повлаке. (и још 3 грешака)",
            "errors": {
                "username": ["Поље корисничко име може садржати само слова, бројеве и повлаке."],
                "email": ["Формат поља е-пошта није валидан."],
                "role": ["Вредност поља улога није у листи дозвољених вредности."],
                "password": ["Поље лозинка мора садржати најмање 8 карактера."],
            },
        }));
    post(json!({ "name": "Јована", "username": "admin", "role": "owner", "password": "lozinka123" }))
        .await
        .assert_unprocessable()
        .assert_exact_json(json!({
            "message": "Поље корисничко име већ постоји.",
            "errors": { "username": ["Поље корисничко име већ постоји."] },
        }));
    post(json!({ "name": "Јована", "username": "јована", "role": "owner", "password": "lozinka123" }))
        .await
        .assert_unprocessable()
        .assert_exact_json(json!({
            "message": "Поље корисничко име може садржати само слова, бројеве и повлаке.",
            "errors": { "username": ["Поље корисничко име може садржати само слова, бројеве и повлаке."] },
        }));

    let english = signed_in(Language::English).await?;
    app.post("/api/users")
        .acting_as(&english)
        .json(json!({}))
        .await
        .assert_unprocessable()
        .assert_exact_json(json!({
            "message": "The full name field is required. (and 4 more errors)",
            "errors": {
                "name": ["The full name field is required."],
                "username": ["The username field is required when email is not present."],
                "email": ["The email field is required when username is not present."],
                "role": ["The role field is required."],
                "password": ["The password field is required."],
            },
        }));

    // Latin's summary is derived from Cyrillic's (ideas/013)
    let latin = signed_in(Language::SerbianLatin).await?;
    app.post("/api/users")
        .acting_as(&latin)
        .json(json!({}))
        .await
        .assert_unprocessable()
        .assert_exact_json(json!({
            "message": "Polje ime i prezime je obavezno. (i još 4 grešaka)",
            "errors": {
                "name": ["Polje ime i prezime je obavezno."],
                "username": ["Polje korisničko ime je obavezno kada e-pošta nije prisutno."],
                "email": ["Polje e-pošta je obavezno kada korisničko ime nije prisutno."],
                "role": ["Polje uloga je obavezno."],
                "password": ["Polje lozinka je obavezno."],
            },
        }));

    Ok(())
}
