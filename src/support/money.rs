//! Amounts are decimals with 2 places, never floats, rounded half up like Postgres's `round()` (PHP log 018).

use laravel::numeric::Decimal;

use crate::models::core::Setting;
use crate::support::decimal::round_half_up;

/// The rate prices carry: the business's in the VAT system, 0 outside it (PHP log 006).
pub async fn vat_rate() -> laravel::Result<Decimal> {
    let business = Setting::read("business").await?;
    if business.get("vat_payer").and_then(|payer| payer.as_bool()) != Some(true) {
        return Ok(Decimal::from(0));
    }

    let rate = business
        .get("vat_rate")
        .map(|rate| rate.to_string().trim_matches('"').to_owned());

    Ok(rate
        .and_then(|rate| rate.parse().ok())
        .unwrap_or_else(|| Decimal::from(0)))
}

/// Both amounts of a price, net and gross: the typed one, and the other at the rate (PHP log 006).
pub fn amounts(price: &Decimal, includes_vat: bool, rate: &Decimal) -> (Decimal, Decimal) {
    let price = round_half_up(price, 2);

    if includes_vat {
        (without_vat(&price, rate), price)
    } else {
        let gross = with_vat(&price, rate);
        (price, gross)
    }
}

/// A line's total from its unit price: the typed amount times the quantity, rounded to the fening, and the other
/// amount derived from that total (PHP log 006).
pub fn line_totals(
    unit_net: &Decimal,
    unit_gross: &Decimal,
    includes_vat: bool,
    quantity: &Decimal,
    rate: &Decimal,
) -> (Decimal, Decimal) {
    let typed = if includes_vat { unit_gross } else { unit_net };

    amounts(&(typed * quantity), includes_vat, rate)
}

pub fn with_vat(net: &Decimal, rate: &Decimal) -> Decimal {
    round_half_up(&(net * &(rate + Decimal::from(100)) / Decimal::from(100)), 2)
}

pub fn without_vat(gross: &Decimal, rate: &Decimal) -> Decimal {
    round_half_up(&(gross * Decimal::from(100) / (rate + Decimal::from(100))), 2)
}

/// A decimal as PHP's `(string)` wrote a scaled `BigDecimal`: with all its places.
pub fn text(amount: &Decimal, places: i64) -> String {
    amount.with_scale(places).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decimal(text: &str) -> Decimal {
        text.parse().unwrap()
    }

    fn texts((net, gross): (Decimal, Decimal)) -> (String, String) {
        (net.to_string(), gross.to_string())
    }

    fn amounts_of(price: &str, includes_vat: bool, rate: &str) -> (String, String) {
        texts(amounts(&decimal(price), includes_vat, &decimal(rate)))
    }

    /// The PHP version's `MoneyTest`.
    #[test]
    fn derives_the_price_with_vat_from_the_one_without() {
        for (net, rate, gross) in [
            ("10.00", "17", "11.70"),
            ("10.00", "0", "10.00"),
            ("10.00", "17.5", "11.75"),
            ("0.01", "17", "0.01"),
            ("30.00", "17", "35.10"),
        ] {
            assert_eq!(
                amounts_of(net, false, rate),
                (net.to_owned(), gross.to_owned()),
                "{net} at {rate}"
            );
        }
    }

    #[test]
    fn derives_the_price_without_vat_from_the_one_with() {
        for (gross, rate, net) in [
            ("1.00", "17", "0.85"),
            ("6.50", "17", "5.56"),
            ("25.00", "17", "21.37"),
            ("20.00", "17", "17.09"),
            ("11.70", "17", "10.00"),
            ("5.00", "0", "5.00"),
        ] {
            assert_eq!(
                amounts_of(gross, true, rate),
                (net.to_owned(), gross.to_owned()),
                "{gross} at {rate}"
            );
        }
    }

    #[test]
    fn rounds_half_up_to_the_fening() {
        assert_eq!(amounts_of("0.50", false, "17"), ("0.50".to_owned(), "0.59".to_owned()));
        assert_eq!(amounts_of("1.50", false, "17"), ("1.50".to_owned(), "1.76".to_owned()));
        assert_eq!(
            amounts_of("10.005", false, "17"),
            ("10.01".to_owned(), "11.71".to_owned())
        );
    }

    #[test]
    fn totals_a_line_from_the_typed_amount_then_derives_the_other() {
        let rate = decimal("17");
        let part = line_totals(&decimal("5.56"), &decimal("6.50"), true, &decimal("2"), &rate);
        let labor = line_totals(&decimal("30.00"), &decimal("35.10"), false, &decimal("1.5"), &rate);

        assert_eq!(texts(part), ("11.11".to_owned(), "13.00".to_owned()));
        assert_eq!(texts(labor), ("45.00".to_owned(), "52.65".to_owned()));
    }

    #[test]
    fn rounds_a_fractional_quantitys_total_to_the_fening() {
        let cable = line_totals(
            &decimal("0.28"),
            &decimal("0.33"),
            true,
            &decimal("2.5"),
            &decimal("17"),
        );

        assert_eq!(texts(cable), ("0.71".to_owned(), "0.83".to_owned()));
    }
}
