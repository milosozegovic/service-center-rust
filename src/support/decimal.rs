use laravel::numeric::Decimal;
use serde_json::Value;

/// An amount or quantity from a validated request value, a JSON number or numeric text, as the PHP version's
/// `Decimal::of`. JSON numbers arrive as floats, whose shortest text is exact for the few decimals the rules allow.
pub fn of(value: &Value) -> Option<Decimal> {
    match value {
        Value::Number(number) => number.to_string().parse().ok(),
        Value::String(text) => text.trim().parse().ok(),
        _ => None,
    }
}

/// Rounds half away from zero, as the PHP version and Postgres's `round()` do. `Decimal::round` rounds half to even.
pub fn round_half_up(value: &Decimal, places: i64) -> Decimal {
    let half: Decimal = format!("0.{}5", "0".repeat(places as usize))
        .parse()
        .expect("a valid decimal");
    let rounded = (value.abs() + half).with_scale(places);

    if value < &Decimal::from(0) { -rounded } else { rounded }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decimal(text: &str) -> Decimal {
        text.parse().unwrap()
    }

    #[test]
    fn rounds_half_away_from_zero() {
        assert_eq!(
            decimal("2.345").round(2).to_string(),
            "2.34",
            "the framework's round() is half-even"
        );

        for (value, expected) in [
            ("2.345", "2.35"),
            ("-2.345", "-2.35"),
            ("2.344", "2.34"),
            ("0.005", "0.01"),
            ("11.7", "11.70"),
        ] {
            assert_eq!(round_half_up(&decimal(value), 2).to_string(), expected, "{value}");
        }
    }

    // JSON numbers reach Decimal through f64's shortest text, which is exact up to 15 significant digits:
    // numeric(12,2) and numeric(14,3) fit
    #[test]
    fn reads_json_numbers_exactly_and_writes_strings() {
        let parse = |json: &str| serde_json::from_str::<Decimal>(json).unwrap();

        assert_eq!(parse("0.1").to_string(), "0.1");
        assert_eq!(parse("9999999999.99").to_string(), "9999999999.99");
        assert_eq!(parse("99999999999.999").to_string(), "99999999999.999");
        assert_eq!(
            parse("12.345").fractional_digit_count(),
            3,
            "too many decimals stays visible to validation"
        );
        assert_eq!(serde_json::to_string(&decimal("2.500")).unwrap(), r#""2.500""#);
    }
}
