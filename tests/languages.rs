use app::enums::core::{Language, Role};
use app::models::User;
use app::testing::assign_role;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn front_desk(language: Option<Language>) -> laravel::Result<User> {
    let user = create!(User::factory() { language: language }).await?;
    assign_role(&user, Role::FrontDesk).await?;

    Ok(user)
}

#[laravel::test]
async fn starts_users_in_the_installation_default(app: Application) -> laravel::Result<()> {
    let user = front_desk(None).await?;

    app.get("/api/user")
        .acting_as(&user)
        .await
        .assert_json_path("data.language", "sr-Cyrl");

    Ok(())
}

#[laravel::test]
async fn saves_the_language_a_user_chooses(app: Application) -> laravel::Result<()> {
    let user = front_desk(None).await?;

    for language in Language::ALL.into_iter().rev() {
        app.put("/api/user/language")
            .acting_as(&user)
            .json(json!({ "language": language }))
            .await
            .assert_ok()
            .assert_json_path("data.language", language.code());

        assert_eq!(User::find_or_fail(user.id).await?.language, Some(language));
    }

    Ok(())
}

#[laravel::test]
async fn refuses_a_language_it_does_not_know(app: Application) -> laravel::Result<()> {
    let user = front_desk(None).await?;

    for language in ["de", "sr_Latn", ""] {
        app.put("/api/user/language")
            .acting_as(&user)
            .json(json!({ "language": language }))
            .await
            .assert_unprocessable()
            .assert_invalid(&["language"]);
    }

    Ok(())
}

/// The PHP version's bodies, word for word, except Latin's summary and mismatch sentence, which laravel-lang's Latin
/// file had in capitals (ideas/013).
#[laravel::test]
async fn answers_in_the_users_language(app: Application) -> laravel::Result<()> {
    let cases = [
        (
            Language::SerbianCyrillic,
            json!({
                "message": "Поље Тренутна лозинка је обавезно. (и још 1 грешака)",
                "errors": {
                    "current_password": ["Поље Тренутна лозинка је обавезно."],
                    "password": ["Поље лозинка је обавезно."],
                },
            }),
            json!({
                "message": "Вредност поља језик није у листи дозвољених вредности. (и још 1 грешака)",
                "errors": {
                    "language": [
                        "Вредност поља језик није у листи дозвољених вредности.",
                        "Одабрано поље језик није валидно.",
                    ],
                },
            }),
        ),
        (
            Language::SerbianLatin,
            json!({
                "message": "Polje trenutna lozinka je obavezno. (i još 1 grešaka)",
                "errors": {
                    "current_password": ["Polje trenutna lozinka je obavezno."],
                    "password": ["Polje lozinka je obavezno."],
                },
            }),
            json!({
                "message": "Vrednost polja jezik nije u listi dozvoljenih vrednosti. (i još 1 grešaka)",
                "errors": {
                    "language": [
                        "Vrednost polja jezik nije u listi dozvoljenih vrednosti.",
                        "Odabrano polje jezik nije validno.",
                    ],
                },
            }),
        ),
        (
            Language::English,
            json!({
                "message": "The current password field is required. (and 1 more error)",
                "errors": {
                    "current_password": ["The current password field is required."],
                    "password": ["The password field is required."],
                },
            }),
            json!({
                "message": "The selected language is invalid.",
                "errors": { "language": ["The selected language is invalid."] },
            }),
        ),
    ];

    for (language, password, unknown_language) in cases {
        let user = front_desk(Some(language)).await?;

        app.put("/api/user/password")
            .acting_as(&user)
            .json(json!({}))
            .await
            .assert_unprocessable()
            .assert_exact_json(password);

        app.put("/api/user/language")
            .acting_as(&user)
            .json(json!({ "language": "de" }))
            .await
            .assert_exact_json(unknown_language);
    }

    Ok(())
}

#[laravel::test]
async fn a_wrong_current_password_is_named_in_the_users_language(app: Application) -> laravel::Result<()> {
    let cases = [
        (
            Language::SerbianLatin,
            "Uneli ste lozinku koja se ne poklapa sa Vašom lozinkom.",
        ),
        (
            Language::English,
            "The provided password does not match your current password.",
        ),
    ];

    for (language, message) in cases {
        let user = front_desk(Some(language)).await?;

        app.put("/api/user/password")
            .acting_as(&user)
            .json(json!({ "current_password": "wrong", "password": "new-password", "password_confirmation": "new-password" }))
            .await
            .assert_exact_json(json!({ "message": message, "errors": { "current_password": [message] } }));
    }

    Ok(())
}

fn app_without_english() -> Application {
    app::testing::configure()
        .with_env("APP_LANGUAGES", "sr-Cyrl,sr-Latn")
        .create()
}

#[laravel::test(app = app_without_english)]
async fn without_english_refuses_it(app: Application) -> laravel::Result<()> {
    let user = front_desk(None).await?;

    app.put("/api/user/language")
        .acting_as(&user)
        .json(json!({ "language": "en" }))
        .await
        .assert_unprocessable()
        .assert_exact_json(json!({
            "message": "Одабрано поље језик није валидно.",
            "errors": { "language": ["Одабрано поље језик није валидно."] },
        }));

    Ok(())
}

#[laravel::test(app = app_without_english)]
async fn without_english_a_user_who_chose_it_gets_the_default(app: Application) -> laravel::Result<()> {
    let user = front_desk(Some(Language::English)).await?;

    app.get("/api/user")
        .acting_as(&user)
        .await
        .assert_json_path("data.language", "sr-Cyrl");
    app.put("/api/user/password")
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_json_path_where("errors.current_password.0", |message: String| {
            message.starts_with("Поље")
        });

    Ok(())
}

fn app_with_a_loose_list() -> Application {
    app::testing::configure()
        .with_env("APP_LANGUAGES", " sr-Latn , xx,en ")
        .create()
}

#[laravel::test(app = app_with_a_loose_list)]
async fn reads_the_list_loosely(_app: Application) {
    assert_eq!(Language::enabled(), [Language::SerbianLatin, Language::English]);
}
