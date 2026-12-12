mod common;

use app::enums::core::{Language, Role};
use app::models::User;
use app::models::crm::Client;
use app::testing::assign_role;
use common::assert_described;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

async fn signed_in(role: Role, language: Option<Language>) -> laravel::Result<User> {
    let user = create!(User::factory() { language: language }).await?;
    assign_role(&user, role).await?;

    Ok(user)
}

#[laravel::test]
async fn adds_a_person(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk, None).await?;

    let response = app
        .post("/api/clients")
        .acting_as(&user)
        .json(json!({ "type": "person", "name": "Ђорђе Петровић", "phone": "065/123-456" }))
        .await;

    response
        .assert_created()
        .assert_json_path("data.name", "Ђорђе Петровић")
        .assert_json_path("data.phone", "065/123-456")
        .assert_json_path("data.email", Value::Null);
    assert_described(&response, "clients.store");

    Ok(())
}

#[laravel::test]
async fn adds_a_company_with_its_jib_and_pdv_number(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk, None).await?;

    app.post("/api/clients")
        .acting_as(&user)
        .json(json!({
            "type": "company",
            "name": "Електро Градња д.о.о.",
            "tax_number": "4400000000001",
            "vat_number": "400000000001",
        }))
        .await
        .assert_created()
        .assert_json_path("data.tax_number", "4400000000001")
        .assert_json_path("data.vat_number", "400000000001");

    Ok(())
}

#[laravel::test]
async fn checks_the_length_of_a_jib_and_pdv_number(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk, None).await?;

    app.post("/api/clients")
        .acting_as(&user)
        .json(json!({ "type": "company", "name": "Firma", "tax_number": "123", "vat_number": "1234567890123" }))
        .await
        .assert_unprocessable()
        .assert_exact_json(json!({
            "message": "Поље ЈИБ мора садржати 13 цифара. (и још 1 грешака)",
            "errors": {
                "tax_number": ["Поље ЈИБ мора садржати 13 цифара."],
                "vat_number": ["Поље ПДВ број мора садржати 12 цифара."],
            },
        }));

    Ok(())
}

/// The PHP version's bodies, word for word, except Latin's summary (ideas/013).
#[laravel::test]
async fn names_the_fields_as_the_php_version_did(app: Application) -> laravel::Result<()> {
    let cases = [
        (
            Language::SerbianCyrillic,
            json!({ "type": "firm", "name": "a".repeat(256), "email": "not-an-email", "notes": "n".repeat(5001) }),
            json!({
                "message": "Вредност поља врста клијента није у листи дозвољених вредности. (и још 3 грешака)",
                "errors": {
                    "type": ["Вредност поља врста клијента није у листи дозвољених вредности."],
                    "name": ["Поље име или назив мора садржати мање од 255 карактера."],
                    "email": ["Формат поља е-пошта није валидан."],
                    "notes": ["Поље напомена мора садржати мање од 5000 карактера."],
                },
            }),
        ),
        (
            Language::SerbianLatin,
            json!({}),
            json!({
                "message": "Polje vrsta klijenta je obavezno. (i još 1 grešaka)",
                "errors": {
                    "type": ["Polje vrsta klijenta je obavezno."],
                    "name": ["Polje ime ili naziv je obavezno."],
                },
            }),
        ),
        (
            Language::English,
            json!({}),
            json!({
                "message": "The client type field is required. (and 1 more error)",
                "errors": {
                    "type": ["The client type field is required."],
                    "name": ["The name field is required."],
                },
            }),
        ),
    ];

    for (language, input, answer) in cases {
        let user = signed_in(Role::FrontDesk, Some(language)).await?;

        app.post("/api/clients")
            .acting_as(&user)
            .json(input)
            .await
            .assert_unprocessable()
            .assert_exact_json(answer);
    }

    Ok(())
}

#[laravel::test]
async fn keeps_a_jib_off_a_person(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk, None).await?;

    let response = app
        .post("/api/clients")
        .acting_as(&user)
        .json(json!({ "type": "person", "name": "Марко", "tax_number": "123" }))
        .await;
    response.assert_created();

    let id: u64 = serde_json::from_value(response.json()["data"]["id"].clone())?;
    assert_eq!(Client::find_or_fail(id).await?.tax_number, None);

    Ok(())
}

#[laravel::test]
async fn finds_clients_whatever_script_and_spelling_the_search_uses(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk, None).await?;
    // every field the search covers is set, since the factory fills the rest at random
    for (name, phone, city) in [
        ("Ђорђе Петровић", Some("065/123-456"), "Бијељина"),
        ("Đorđe Čolić", None, "Tuzla"),
        ("Марко Марковић", Some("066 987 654"), "Бања Лука"),
    ] {
        create!(Client::factory() { name: name, phone: phone, email: None::<String>, city: city }).await?;
    }

    let cases: [(&str, &[&str]); 6] = [
        ("djordje", &["Đorđe Čolić", "Ђорђе Петровић"]),
        ("петровић", &["Ђорђе Петровић"]),
        ("colic", &["Đorđe Čolić"]),
        ("065123", &["Ђорђе Петровић"]),
        ("banja luka", &["Марко Марковић"]),
        ("марко бања", &["Марко Марковић"]),
    ];

    for (search, names) in cases {
        let response = app
            .get(format!("/api/clients?search={}", encoded(search)))
            .acting_as(&user)
            .await;
        response.assert_ok();

        let mut found: Vec<String> = response.json()["data"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|client| client["name"].as_str().map(str::to_owned))
            .collect();
        found.sort();
        assert_eq!(found, names, "searching for {search}");
    }

    Ok(())
}

#[laravel::test]
async fn sorts_names_in_the_order_of_the_users_alphabet(app: Application) -> laravel::Result<()> {
    let cases: [(Language, &[&str]); 2] = [
        (
            Language::SerbianLatin,
            &[
                "Cvijeta", "Čedomir", "Ćiro", "Dragan", "Đuro", "Šimun", "Zoran", "Žarko",
            ],
        ),
        (
            Language::SerbianCyrillic,
            &[
                "Драган",
                "Ђуро",
                "Жарко",
                "Љубица",
                "Ћиро",
                "Цвијета",
                "Чедомир",
                "Џон",
                "Шимун",
            ],
        ),
    ];

    for (language, names) in cases {
        let user = signed_in(Role::FrontDesk, Some(language)).await?;
        for name in names.iter().rev() {
            create!(Client::factory() { name: *name }).await?;
        }

        let response = app.get("/api/clients?sort=name&per_page=100").acting_as(&user).await;
        let sorted: Vec<String> = response.json()["data"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|client| client["name"].as_str())
            .filter(|name| names.contains(name))
            .map(str::to_owned)
            .collect();

        assert_eq!(sorted, names);
    }

    Ok(())
}

#[laravel::test]
async fn archives_a_client(app: Application) -> laravel::Result<()> {
    let owner = signed_in(Role::Owner, None).await?;
    let client = Client::factory().create().await?;
    let url = format!("/api/clients/{}", client.id);

    app.delete(&url).acting_as(&owner).await.assert_no_content();

    assert!(Client::find_or_fail(client.id).await?.deleted_at.is_some());
    app.get(&url).acting_as(&owner).await.assert_not_found();
    app.put(&url)
        .acting_as(&owner)
        .json(json!({ "type": "person", "name": "Нови" }))
        .await
        .assert_not_found();
    app.delete(&url).acting_as(&owner).await.assert_not_found();
    app.get("/api/clients")
        .acting_as(&owner)
        .await
        .assert_json_path("meta.total", 0);

    Ok(())
}

#[laravel::test]
async fn updates_a_client_and_clears_a_persons_numbers(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk, None).await?;
    let client = Client::factory().company().create().await?;

    let response = app
        .put(format!("/api/clients/{}", client.id))
        .acting_as(&user)
        .json(json!({ "type": "person", "name": "Јована Јовић", "tax_number": "4400000000001" }))
        .await;

    response
        .assert_ok()
        .assert_json_path("data.type", "person")
        .assert_json_path("data.name", "Јована Јовић")
        .assert_json_path("data.tax_number", Value::Null)
        .assert_json_path("data.vat_number", Value::Null);
    assert_described(&response, "clients.update");

    let shown = app.get(format!("/api/clients/{}", client.id)).acting_as(&user).await;
    shown.assert_ok().assert_json_path("data.name", "Јована Јовић");
    assert_described(&shown, "clients.show");

    Ok(())
}

#[laravel::test]
async fn pages_the_list_as_laravel_did(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk, Some(Language::SerbianLatin)).await?;
    for name in ["Ana", "Bojan", "Vesna"] {
        create!(Client::factory() { name: name }).await?;
    }

    let response = app.get("/api/clients?per_page=2&page=2").acting_as(&user).await;
    let path = format!("{}/api/clients", laravel::config().app.url.trim_end_matches('/'));
    let page = |number: u32| format!("{path}?page={number}");

    response.assert_ok().assert_exact_json(json!({
        "data": [response.json()["data"][0].clone()],
        "links": { "first": page(1), "last": page(2), "prev": page(1), "next": null },
        "meta": {
            "current_page": 2,
            "from": 3,
            "last_page": 2,
            "links": [
                { "url": page(1), "label": "&laquo; Nazad", "page": 1, "active": false },
                { "url": page(1), "label": "1", "page": 1, "active": false },
                { "url": page(2), "label": "2", "page": 2, "active": true },
                { "url": null, "label": "Napred &raquo;", "page": null, "active": false },
            ],
            "path": path,
            "per_page": 2,
            "to": 3,
            "total": 3,
        },
    }));
    assert_eq!(response.json()["data"][0]["name"], "Vesna");
    assert_described(&response, "clients.index");

    Ok(())
}

#[laravel::test]
async fn refuses_a_bad_list_query_as_the_php_version_did(app: Application) -> laravel::Result<()> {
    let cases = [
        (
            Language::SerbianCyrillic,
            format!("sort=bogus&page=0&per_page=200&search={}", "a".repeat(101)),
            json!({
                "message": "Поље search мора садржати мање од 100 карактера. (и још 3 грешака)",
                "errors": {
                    "search": ["Поље search мора садржати мање од 100 карактера."],
                    "sort": ["Одабрано поље sort није валидно."],
                    "page": ["Поље page мора бити најмање 1."],
                    "per_page": ["Поље per page мора бити мање од 100."],
                },
            }),
        ),
        (
            Language::English,
            "sort=bogus&page=abc&per_page=0".to_owned(),
            json!({
                "message": "The selected sort is invalid. (and 2 more errors)",
                "errors": {
                    "sort": ["The selected sort is invalid."],
                    "page": ["The page field must be an integer."],
                    "per_page": ["The per page field must be at least 1."],
                },
            }),
        ),
    ];

    for (language, query, answer) in cases {
        let user = signed_in(Role::FrontDesk, Some(language)).await?;

        app.get(format!("/api/clients?{query}"))
            .acting_as(&user)
            .await
            .assert_unprocessable()
            .assert_exact_json(answer);
    }

    Ok(())
}

#[laravel::test]
async fn an_unknown_client_is_not_found(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk, None).await?;

    app.get("/api/clients/999999")
        .acting_as(&user)
        .await
        .assert_not_found()
        .assert_exact_json(json!({ "message": "Not Found" }));

    Ok(())
}

fn encoded(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' => char::from(byte).to_string(),
            _ => format!("%{byte:02X}"),
        })
        .collect()
}
