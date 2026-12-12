mod common;

use app::actions::work::{Accessory, Intake, create_work_order};
use app::documents::render;
use app::documents::work::IntakeSlip;
use app::enums::core::{Language, Role};
use app::enums::crm::ClientType;
use app::models::User;
use app::models::core::{Location, Setting};
use app::models::crm::{Asset, AssetType, Client, CustomFields};
use app::models::work::WorkOrder;
use app::testing::assign_role;
use common::assert_described;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::Value;

async fn signed_in(role: Role) -> laravel::Result<User> {
    let user = User::factory().create().await?;
    assign_role(&user, role).await?;

    Ok(user)
}

/// The PHP tests' `owner()`: the first owner, who takes the tools in.
async fn owner() -> laravel::Result<User> {
    signed_in(Role::Owner).await
}

async fn setting(key: &str, changes: Value) -> laravel::Result<()> {
    let mut setting = Setting::read(key).await?;
    setting.extend(changes.as_object().cloned().unwrap_or_default());

    Setting::write(key, Value::Object(setting)).await
}

async fn intake(
    client: &Client,
    asset: &Asset,
    more: Intake,
    accessories: Vec<Accessory>,
) -> laravel::Result<WorkOrder> {
    let creator = owner().await?;

    create_work_order(
        Intake {
            client_id: client.id,
            asset_id: asset.id,
            ..more
        },
        accessories,
        Some(creator.id),
    )
    .await
}

fn plain() -> Intake {
    Intake {
        client_id: 0,
        asset_id: 0,
        location_id: None,
        assigned_to: None,
        fault_description: "Не ради".to_owned(),
        visible_damage: None,
        notes: None,
        under_warranty: false,
    }
}

/// The PHP tests' `workOrder()`.
async fn work_order() -> laravel::Result<WorkOrder> {
    let asset = Asset::factory().from_template().await?.create().await?;
    let client = Client::find_or_fail(asset.client_id).await?;

    intake(&client, &asset, plain(), Vec::new()).await
}

/// A work order with everything intake can record, so the tests can check what goes on the slip and what stays off.
async fn full_order() -> laravel::Result<WorkOrder> {
    let client = create!(Client::factory() {
        r#type: ClientType::Company,
        name: "Електро Марковић д.о.о.",
        phone: "065 111 222",
        tax_number: "4401234567890",
        vat_number: None,
    })
    .await?;
    let grinder = AssetType::query()
        .filter(AssetType::name.eq("Угаона брусилица"))
        .first_or_fail()
        .await?;
    let fields = json!({
        "power_source": "Мрежно (230 V)",
        "battery_platform": null,
        "power_watts": 2200,
        "purchase_date": "2025-03-05",
    });
    let asset = create!(Asset::factory() {
        client_id: client.id,
        asset_type_id: grinder.id,
        brand: "Makita",
        model: "GA9020",
        identifier: "SN-778812",
        custom_fields: CustomFields(fields.as_object().cloned().unwrap_or_default()),
    })
    .await?;
    let technician = create!(User::factory() { name: "Сервисер Јовановић" }).await?;
    assign_role(&technician, Role::Technician).await?;

    intake(
        &client,
        &asset,
        Intake {
            fault_description: "Не пали.\nВарничи на четкицама.".to_owned(),
            visible_damage: Some("Напукло кућиште".to_owned()),
            notes: Some("Интерна напомена за сервис".to_owned()),
            assigned_to: Some(technician.id),
            under_warranty: true,
            ..plain()
        },
        vec![
            Accessory {
                description: "Кофер".to_owned(),
                serial_number: None,
            },
            Accessory {
                description: "Помоћна ручка".to_owned(),
                serial_number: Some("R-12".to_owned()),
            },
        ],
    )
    .await
}

async fn slip_in(order: &WorkOrder, language: Language) -> laravel::Result<Value> {
    IntakeSlip::in_language(WorkOrder::find_or_fail(order.id).await?, language)
        .data()
        .await
}

async fn slip(order: &WorkOrder) -> laravel::Result<Value> {
    slip_in(order, Language::SerbianCyrillic).await
}

/// Every text on the slip, one per line, as the PHP tests searched the HTML.
fn texts(slip: &Value) -> String {
    fn collect(value: &Value, into: &mut Vec<String>) {
        match value {
            Value::String(text) => into.push(text.clone()),
            Value::Array(items) => items.iter().for_each(|item| collect(item, into)),
            Value::Object(fields) => fields.values().for_each(|field| collect(field, into)),
            _ => {}
        }
    }
    let mut all = Vec::new();
    collect(slip, &mut all);

    all.join("\n")
}

fn assert_has(slip: &Value, expected: &[&str]) {
    let texts = texts(slip);
    for text in expected {
        assert!(texts.contains(text), "{text:?} isn't on the slip:\n{texts}");
    }
}

fn assert_lacks(slip: &Value, unexpected: &[&str]) {
    let texts = texts(slip);
    for text in unexpected {
        assert!(!texts.contains(text), "{text:?} is on the slip:\n{texts}");
    }
}

#[laravel::test]
async fn opens_the_intake_slip_as_a_pdf_for_anyone_who_can_see_work_orders(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::Accountant).await?;
    let order = work_order().await?;

    let response = app
        .get(format!("/documents/work-orders/{}/intake-slip", order.id))
        .acting_as(&user)
        .await;

    response
        .assert_ok()
        .assert_header("content-type", "application/pdf")
        .assert_header(
            "content-disposition",
            &format!("inline; filename=prijemni-list-{}.pdf", order.number),
        );
    assert!(response.text().starts_with("%PDF-"));

    Ok(())
}

#[laravel::test]
async fn sends_someone_signed_out_to_the_sign_in_page(app: Application) -> laravel::Result<()> {
    let order = work_order().await?;

    app.get(format!("/documents/work-orders/{}/intake-slip", order.id))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn answers_404_for_a_work_order_that_doesnt_exist(app: Application) -> laravel::Result<()> {
    let user = owner().await?;

    app.get("/documents/work-orders/999999/intake-slip")
        .acting_as(&user)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn puts_the_intake_on_the_slip_and_keeps_internal_data_off_it(_app: Application) -> laravel::Result<()> {
    let order = full_order().await?;
    let creator = User::find_or_fail(order.created_by.expect("a creator")).await?;

    let slip = slip(&order).await?;

    assert_has(
        &slip,
        &[
            "Пријемни лист",
            &format!("Радни налог бр. {}", order.number),
            "Електро Марковић д.о.о.",
            "065 111 222",
            "ЈИБ 4401234567890",
            "Makita GA9020",
            "Угаона брусилица",
            "Серијски број: SN-778812",
            "Напајање: Мрежно (230 V)",
            "Снага (W): 2200",
            "Датум куповине: 05.03.2025.",
            "Напукло кућиште",
            "Кофер",
            "Помоћна ручка",
            "сер. бр. R-12",
            "Поправка у гаранцији.",
            &format!("За сервис: {}", creator.name),
        ],
    );
    assert_eq!(slip["fault"]["text"], json!("Не пали.\nВарничи на четкицама."));
    assert_lacks(
        &slip,
        &[
            "Акумулаторска платформа",
            "Интерна напомена за сервис",
            "Сервисер Јовановић",
        ],
    );

    Ok(())
}

#[laravel::test]
async fn says_when_there_are_no_accessories_and_leaves_warranty_and_damage_off_when_there_are_none(
    _app: Application,
) -> laravel::Result<()> {
    let slip = slip(&work_order().await?).await?;

    assert_has(&slip, &["Без прибора."]);
    assert_lacks(&slip, &["Поправка у гаранцији.", "Видљива оштећења"]);

    Ok(())
}

#[laravel::test]
async fn shows_when_the_tool_was_taken_in_in_the_businesss_time_zone(app: Application) -> laravel::Result<()> {
    app.travel_to("2026-10-14T08:30:00Z".parse::<Timestamp>()?);
    let summer = work_order().await?;
    app.travel_to("2026-12-01T08:30:00Z".parse::<Timestamp>()?);
    let winter = work_order().await?;

    assert_has(&slip(&summer).await?, &["Примљено 14.10.2026. 10:30"]);
    assert_has(&slip(&winter).await?, &["Примљено 01.12.2026. 09:30"]);

    Ok(())
}

#[laravel::test]
async fn is_in_the_businesss_language_whatever_the_user_who_prints_it_reads(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { language: Language::English }).await?;
    assign_role(&user, Role::FrontDesk).await?;
    let order = work_order().await?;

    app.get(format!("/documents/work-orders/{}/intake-slip", order.id))
        .acting_as(&user)
        .await
        .assert_header(
            "content-disposition",
            &format!("inline; filename=prijemni-list-{}.pdf", order.number),
        );

    let slip = IntakeSlip::new(WorkOrder::find_or_fail(order.id).await?).data().await?;
    assert_has(&slip, &["Пријемни лист"]);
    assert_lacks(&slip, &["Intake slip"]);

    Ok(())
}

#[laravel::test]
async fn shows_the_businesss_labels_in_latin_for_a_latin_installation_and_data_as_typed(
    _app: Application,
) -> laravel::Result<()> {
    let slip = slip_in(&full_order().await?, Language::SerbianLatin).await?;

    assert_has(
        &slip,
        &[
            "Prijemni list",
            "Ugaona brusilica",
            "Napajanje: Mrežno (230 V)",
            "Snaga (W): 2200",
            "Електро Марковић д.о.о.",
        ],
    );
    assert_eq!(slip["fault"]["text"], json!("Не пали.\nВарничи на четкицама."));
    assert_eq!(slip["lang"], json!("sr"));

    Ok(())
}

#[laravel::test]
async fn can_be_in_english(app: Application) -> laravel::Result<()> {
    setting("business", json!({ "vat_payer": true, "vat_rate": 17 })).await?;
    setting(
        "work_orders.diagnostic_fee",
        json!({ "enabled": true, "price": "1234.5", "price_includes_vat": true }),
    )
    .await?;
    app.travel_to("2026-10-14T08:30:00Z".parse::<Timestamp>()?);

    let slip = slip_in(&full_order().await?, Language::English).await?;

    assert_has(
        &slip,
        &[
            "Intake slip",
            "Received 14/10/2026 10:30",
            // the business's own labels stay as it named them
            "Датум куповине: 05/03/2025",
            "a diagnostic fee is charged: 1,234.50 KM incl. VAT.",
        ],
    );
    assert_eq!(slip["lang"], json!("en"));

    Ok(())
}

#[laravel::test]
async fn names_the_location_only_when_the_business_has_more_than_one(_app: Application) -> laravel::Result<()> {
    let order = work_order().await?;

    assert_eq!(slip(&order).await?["location"], Value::Null);

    create!(Location {
        name: "Друга локација",
        position: 1
    })
    .await?;

    let location = slip(&order).await?["location"].clone();
    assert_eq!(location["label"], json!("Локација"));
    assert_eq!(location["text"], json!("Главна локација"));

    Ok(())
}

#[laravel::test]
async fn states_the_diagnostic_fee_the_client_pays_if_the_tool_isnt_repaired(_app: Application) -> laravel::Result<()> {
    setting(
        "work_orders.diagnostic_fee",
        json!({ "enabled": true, "price": "20", "price_includes_vat": true }),
    )
    .await?;

    assert_eq!(
        slip(&work_order().await?).await?["diagnostic_fee"],
        json!("Ако поправка не буде урађена, наплаћује се дијагностика: 20,00 KM.")
    );

    setting("business", json!({ "vat_payer": true, "vat_rate": 17 })).await?;
    let mut order = work_order().await?;

    assert_has(
        &slip(&order).await?,
        &["наплаћује се дијагностика: 20,00 KM са ПДВ-ом."],
    );

    update!(order {
        diagnostic_fee_applies: false
    })
    .await?;

    assert_lacks(&slip(&order).await?, &["дијагностика"]);

    Ok(())
}

#[laravel::test]
async fn has_no_fee_line_for_a_work_order_taken_in_without_the_fee(_app: Application) -> laravel::Result<()> {
    assert_lacks(&slip(&work_order().await?).await?, &["дијагностика"]);

    Ok(())
}

#[laravel::test]
async fn prints_the_businesss_terms_as_text_with_their_line_breaks(_app: Application) -> laravel::Result<()> {
    let terms = "Чувамо алат 90 дана.\n<b>Гаранција</b> 3 мјесеца.";
    setting("work_orders.intake_slip", json!({ "terms": terms })).await?;

    assert_eq!(slip(&work_order().await?).await?["terms"], json!(terms));

    Ok(())
}

#[laravel::test]
async fn puts_the_businesss_details_in_the_header(_app: Application) -> laravel::Result<()> {
    setting(
        "business",
        json!({
            "name": "Сервис Петровић",
            "legal_name": "Петровић д.о.о.",
            "address": "Краља Петра I 12",
            "postal_code": "78000",
            "city": "Бања Лука",
            "phone": "051 123 456",
            "tax_number": "4400000000001",
            "vat_number": "400000000001",
        }),
    )
    .await?;

    let business = slip(&work_order().await?).await?["business"].clone();

    assert_eq!(
        business,
        json!({
            "name": "Сервис Петровић",
            "legal_name": "Петровић д.о.о.",
            "address": "Краља Петра I 12, 78000 Бања Лука",
            "contact": "Тел. 051 123 456",
            // the PDV number belongs to VAT payers
            "numbers": "ЈИБ 4400000000001",
        })
    );

    Ok(())
}

/// The template is laid out from the data, and what a user typed stays text: the PDF's own text says so.
#[laravel::test]
async fn renders_the_slip_with_its_cyrillic_and_what_was_typed_as_text(_app: Application) -> laravel::Result<()> {
    setting(
        "work_orders.intake_slip",
        json!({ "terms": "Чувамо алат 90 дана.\n<b>Гаранција</b> #set page(width: 1cm)" }),
    )
    .await?;
    let order = full_order().await?;

    let data = IntakeSlip::new(WorkOrder::find_or_fail(order.id).await?).data().await?;
    let pdf = render("work/intake-slip.typ", &data)?;
    // the reader spaces out letter-spaced headings and joins lines, so the texts are compared without spaces
    let squeezed = |text: &str| text.split_whitespace().collect::<String>();
    let text = squeezed(&pdf_extract::extract_text_from_mem(&pdf).expect("the PDF's text"));

    for expected in [
        "ПРИЈЕМНИ ЛИСТ",
        &format!("Радни налог бр. {}", order.number),
        "Електро Марковић д.о.о.",
        "Не пали.\nВарничи на четкицама.",
        "Снага (W): 2200",
        "<b>Гаранција</b> #set page(width: 1cm)",
    ] {
        assert!(
            text.contains(&squeezed(expected)),
            "{expected:?} isn't in the PDF:\n{text}"
        );
    }

    Ok(())
}

#[laravel::test]
async fn keeps_the_terms_starting_empty_trimmed_and_up_to_2000_characters(app: Application) -> laravel::Result<()> {
    let user = owner().await?;
    let put = |terms: Value| {
        app.put("/api/settings/intake-slip")
            .acting_as(&user)
            .json(json!({ "terms": terms }))
    };

    let shown = app.get("/api/settings/intake-slip").acting_as(&user).await;
    shown.assert_ok().assert_exact_json(json!({ "data": { "terms": "" } }));
    assert_described(&shown, "settings.intake-slip.show");

    let saved = put(json!("  Чувамо алат 90 дана.\n")).await;
    saved.assert_ok().assert_json_path("data.terms", "Чувамо алат 90 дана.");
    assert_described(&saved, "settings.intake-slip.update");
    put(json!("")).await.assert_ok().assert_json_path("data.terms", "");

    put(json!("а".repeat(2001)))
        .await
        .assert_unprocessable()
        .assert_exact_json(json!({
            "message": "Поље услови на пријемном листу мора садржати мање од 2000 карактера.",
            "errors": { "terms": ["Поље услови на пријемном листу мора садржати мање од 2000 карактера."] },
        }));
    assert_eq!(
        Setting::read("work_orders.intake_slip").await?.get("terms"),
        Some(&json!(""))
    );

    Ok(())
}
