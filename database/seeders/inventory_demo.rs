use laravel::db;
use laravel::model::create;
use laravel::numeric::Decimal;
use rand::seq::IndexedRandom;

use crate::actions::inventory::{Delivery, Line, receive_stock};
use crate::models::User;
use crate::models::core::Location;
use crate::models::inventory::{Category, Item, Price, Supplier, Unit};
use crate::support::decimal::round_half_up;
use crate::support::money;

/// Name, unit, category, manufacturer, part number, selling price with VAT.
type DemoItem = (
    &'static str,
    &'static str,
    &'static str,
    Option<&'static str>,
    &'static str,
    &'static str,
);

const ITEMS: [DemoItem; 20] = [
    (
        "Угљене четкице CB-325",
        "пар",
        "Четкице",
        Some("Makita"),
        "191962-2",
        "14.90",
    ),
    (
        "Угљене четкице CB-419",
        "пар",
        "Четкице",
        Some("Makita"),
        "191F43-8",
        "16.50",
    ),
    (
        "Угљене четкице GBH 2-26",
        "пар",
        "Четкице",
        Some("Bosch"),
        "1617014134",
        "18.00",
    ),
    (
        "Ротор GA9020",
        "ком",
        "Ротори и статори",
        Some("Makita"),
        "516736-2",
        "89.00",
    ),
    (
        "Статор GA9020",
        "ком",
        "Ротори и статори",
        Some("Makita"),
        "633503-2",
        "74.00",
    ),
    (
        "Ротор GBH 2-26",
        "ком",
        "Ротори и статори",
        Some("Bosch"),
        "1614010236",
        "112.00",
    ),
    (
        "Прекидач TG-73",
        "ком",
        "Прекидачи",
        Some("Makita"),
        "651247-1",
        "22.00",
    ),
    (
        "Прекидач GSB 13 RE",
        "ком",
        "Прекидачи",
        Some("Bosch"),
        "2607200180",
        "19.50",
    ),
    ("Лежај 6201-2RS", "ком", "Лежајеви", Some("SKF"), "6201-2RS", "6.50"),
    ("Лежај 608ZZ", "ком", "Лежајеви", Some("NSK"), "608ZZ", "3.80"),
    ("Лежај 6000ZZ", "ком", "Лежајеви", Some("NSK"), "6000ZZ", "4.20"),
    (
        "Зупчаник редуктора GA9020",
        "ком",
        "Редуктори",
        Some("Makita"),
        "227525-4",
        "27.00",
    ),
    (
        "Мазиво за редукторе",
        "г",
        "Потрошни материјал",
        Some("Makita"),
        "P-08361",
        "0.12",
    ),
    (
        "Ланац 3/8\" 52 карике",
        "ком",
        "Моторне пиле",
        Some("Oregon"),
        "91P052E",
        "32.00",
    ),
    ("Свјећица BPMR7A", "ком", "Моторне пиле", Some("NGK"), "BPMR7A", "7.50"),
    (
        "Филтер ваздуха MS 180",
        "ком",
        "Моторне пиле",
        Some("Stihl"),
        "1130 124 0800",
        "9.90",
    ),
    (
        "Гумени кабл 3x1,5",
        "м",
        "Електро материјал",
        None,
        "H07RN-F 3G1,5",
        "3.20",
    ),
    (
        "Утикач шуко гумени",
        "ком",
        "Електро материјал",
        None,
        "SCHUKO-16A-G",
        "5.50",
    ),
    (
        "Опруга четкице GA9020",
        "ком",
        "Четкице",
        Some("Makita"),
        "233925-7",
        "2.40",
    ),
    (
        "Контакт батерије 18V",
        "ком",
        "Прекидачи",
        Some("Makita"),
        "643892-6",
        "11.00",
    ),
];

const SUPPLIERS: [&str; 3] = ["Алат-Промет д.о.о.", "Техно Дијелови", "Лежај Центар"];

/// Power tool parts, suppliers and a few receipts (PHP's `InventoryDemoSeeder`). The parts get the codes 1001 to 1020.
pub async fn inventory() -> laravel::Result<()> {
    db::transaction(async |_| {
        let rate = money::vat_rate().await?;
        let mut items = Vec::new();
        for (index, (name, unit, category, manufacturer, part_number, price)) in (1001..).zip(ITEMS) {
            let unit = Unit::find_or_add(unit).await?;
            let price = Price::typed(Some(price.parse()?), true, &rate);
            let item = create!(Item {
                name,
                unit_id: unit.id,
                category_id: Category::find_or_add(category).await?.id,
                manufacturer: manufacturer,
                part_number,
                sku: index.to_string(),
                price_net: price.net,
                price_gross: price.gross,
                price_includes_vat: price.includes_vat,
            })
            .await?;
            items.push((item, unit.name));
        }

        let mut suppliers = Vec::new();
        for name in SUPPLIERS {
            let supplier = match Supplier::query().filter(Supplier::name.eq(name)).first().await? {
                Some(supplier) => supplier,
                None => {
                    let phone = format!(
                        "065/{:03}-{:03}",
                        rand::random_range(0..1000),
                        rand::random_range(0..1000)
                    );
                    create!(Supplier { name, phone: phone }).await?
                }
            };
            suppliers.push(supplier.id);
        }
        let location = Location::query()
            .filter(Location::archived_at.is_null())
            .order_by(Location::position)
            .order_by(Location::id)
            .first_or_fail()
            .await?;
        let user = User::query().order_by(User::id).first().await?;

        for _ in 0..4 {
            let count = rand::random_range(4..=8);
            // purchase prices without VAT, about 60% of the selling price
            let lines = items
                .choose_multiple(&mut rand::rng(), count)
                .map(|(item, unit)| Line {
                    item_id: item.id,
                    quantity: Decimal::from(if unit == "г" { 500 } else { rand::random_range(1..=10) }),
                    unit_cost: item
                        .price_net
                        .as_ref()
                        .map(|net| round_half_up(&(net * "0.6".parse::<Decimal>().expect("a decimal")), 2)),
                })
                .collect();

            let delivery = Delivery {
                location_id: location.id,
                supplier_id: suppliers.choose(&mut rand::rng()).copied(),
                document_number: Some(format!("UF-{:04}/26", rand::random_range(0..10_000))),
                notes: None,
            };

            receive_stock(delivery, lines, user.as_ref().map(|user| user.id)).await?;
        }

        Ok(())
    })
    .await
}
