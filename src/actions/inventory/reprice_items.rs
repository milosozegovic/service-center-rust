use laravel::db;
use laravel::numeric::Decimal;

/// After the business's VAT rate changed, or it joined or left the VAT system: the amounts that weren't typed follow
/// the new rate, and the typed ones stay (PHP log 018). Postgres's `round()` rounds half up, as `money` does.
pub async fn reprice_items(rate: &Decimal) -> laravel::Result<()> {
    db::query!(
        "update inventory.items set price_gross = round(price_net * (100 + {rate}::numeric) / 100, 2) \
         where price_includes_vat = false"
    )
    .update()
    .await?;
    db::query!(
        "update inventory.items set price_net = round(price_gross * 100 / (100 + {rate}::numeric), 2) \
         where price_includes_vat = true"
    )
    .update()
    .await?;

    Ok(())
}
