//! PDFs for the business's clients (ideas/008): Typst templates compiled into the binary, given their data as JSON,
//! in the business's language whoever prints them (PHP log 021).

use std::sync::LazyLock;

use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde_json::{Value, json};
use typst::foundations::{Dict, IntoValue};
use typst_as_lib::TypstEngine;
use typst_layout::PagedDocument;

use crate::config::business::Business;
use crate::enums::core::Language;
use crate::models::core::Setting;
use crate::support::decimal::round_half_up;
use crate::support::lang::{replace, t_in};
use crate::support::serbian_latin;

pub mod work;

/// The templates and the only files they can read: nothing from disk or the network.
static ENGINE: LazyLock<TypstEngine> = LazyLock::new(|| {
    TypstEngine::builder()
        .fonts([
            include_bytes!("../../resources/documents/fonts/DejaVuSans.ttf").as_slice(),
            include_bytes!("../../resources/documents/fonts/DejaVuSans-Bold.ttf").as_slice(),
        ])
        .with_static_source_file_resolver([
            ("layout.typ", include_str!("../../resources/documents/layout.typ")),
            (
                "work/intake-slip.typ",
                include_str!("../../resources/documents/work/intake-slip.typ"),
            ),
        ])
        .build()
});

/// A PDF of a template, given its data as `sys.inputs.data`, a JSON string the template reads with `json(bytes(..))`:
/// what a user typed is never part of the template's source.
pub fn render(template: &str, data: &Value) -> laravel::Result<Vec<u8>> {
    let mut inputs = Dict::new();
    inputs.insert("data".into(), data.to_string().into_value());

    let document: PagedDocument = ENGINE
        .compile_with_input(template, inputs)
        .output
        .map_err(|error| laravel::Error::msg(format!("{template}: {error:?}")))?;

    typst_pdf::pdf(&document, &Default::default())
        .map_err(|error| laravel::Error::msg(format!("{template}: {error:?}")))
}

/// The PDF to open in the browser's tab, where it's printed or saved.
pub fn inline(pdf: Vec<u8>, filename: &str) -> Response {
    pdf.with_headers([
        ("content-type", "application/pdf".to_owned()),
        ("content-disposition", format!("inline; filename={filename}")),
        ("cache-control", "no-store, private".to_owned()),
    ])
}

/// Texts, dates and amounts as a document shows them, in its language.
pub struct Format {
    pub language: Language,
}

impl Format {
    pub fn new(language: Language) -> Self {
        Self { language }
    }

    /// A text from `lang/*/documents.json`.
    pub fn t(&self, key: &str) -> String {
        t_in(self.language, &format!("documents.{key}"))
    }

    pub fn t_with(&self, key: &str, replacements: &[(&str, &str)]) -> String {
        replace(&self.t(key), replacements)
    }

    /// A name the business configured (a tool type, a field, a choice), in the document's script, as the SPA shows it.
    pub fn label(&self, value: &str) -> String {
        match self.language {
            Language::SerbianLatin => serbian_latin::from_cyrillic(value),
            _ => value.to_owned(),
        }
    }

    pub fn date(&self, date: Date) -> String {
        date.strftime(&strftime(&self.t("date_format"))).to_string()
    }

    /// In the business's time zone.
    pub fn date_time(&self, time: Timestamp) -> String {
        let config = laravel::config();
        let format = strftime(&self.t("date_time_format"));

        match time.in_tz(&config.section::<Business>().timezone) {
            Ok(local) => local.strftime(&format).to_string(),
            Err(_) => time.strftime(&format).to_string(),
        }
    }

    /// Without grouping, as the SPA's number fields show it: 1200 W, not 1.200 W.
    pub fn number(&self, number: &Value) -> String {
        let text = match number {
            Value::String(text) => text.trim().to_owned(),
            other => other.to_string(),
        };
        let Ok(number) = text.parse::<f64>() else {
            return text;
        };
        let text = format!("{}", (number * 1e6).round() / 1e6);

        self.separators(&text, false)
    }

    /// `1.234,50 KM` in Serbian, `1,234.50 KM` in English.
    pub fn money(&self, amount: &Decimal) -> String {
        let text = round_half_up(amount, 2).with_scale(2).to_string();

        self.t_with("money", &[("amount", &self.separators(&text, true))])
    }

    /// A number written as Rust writes it, with the language's decimal separator, and thousands grouped or not.
    fn separators(&self, text: &str, grouped: bool) -> String {
        let (decimal, group) = match self.language {
            Language::English => ('.', ','),
            _ => (',', '.'),
        };
        let (sign, digits) = text.strip_prefix('-').map_or(("", text), |digits| ("-", digits));
        let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));

        let mut grouped_whole = String::new();
        for (index, digit) in whole.chars().enumerate() {
            if grouped && index > 0 && (whole.len() - index) % 3 == 0 {
                grouped_whole.push(group);
            }
            grouped_whole.push(digit);
        }

        match fraction {
            "" => format!("{sign}{grouped_whole}"),
            fraction => format!("{sign}{grouped_whole}{decimal}{fraction}"),
        }
    }

    /// The business's details for a document's header.
    pub async fn business(&self) -> laravel::Result<Value> {
        let business = Setting::read("business").await?;
        let text = |key: &str| {
            business
                .get(key)
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|text| !text.is_empty())
                .map(str::to_owned)
        };
        let joined = |parts: Vec<Option<String>>, separator: &str| {
            let parts: Vec<String> = parts.into_iter().flatten().collect();
            (!parts.is_empty()).then(|| parts.join(separator))
        };
        let name = text("name").or_else(|| text("legal_name"));
        let legal_name = text("legal_name").filter(|legal| text("name").is_some_and(|name| &name != legal));
        let vat_payer = business.get("vat_payer").and_then(Value::as_bool) == Some(true);

        Ok(json!({
            "name": name,
            "legal_name": legal_name,
            "address": joined(vec![text("address"), postal_city(text("postal_code"), text("city"))], ", "),
            "contact": joined(
                vec![text("phone").map(|phone| format!("{} {phone}", self.t("phone"))), text("email")],
                " · ",
            ),
            "numbers": joined(
                vec![
                    text("tax_number").map(|number| format!("{} {number}", self.t("tax_number"))),
                    text("vat_number")
                        .filter(|_| vat_payer)
                        .map(|number| format!("{} {number}", self.t("vat_number"))),
                ],
                " · ",
            ),
        }))
    }

    pub fn lang(&self) -> &'static str {
        match self.language {
            Language::English => "en",
            _ => "sr",
        }
    }
}

/// `78000 Бања Лука`, or whichever of the two there is.
pub fn postal_city(postal_code: Option<String>, city: Option<String>) -> Option<String> {
    let text = [postal_code, city].into_iter().flatten().collect::<Vec<_>>().join(" ");
    let text = text.trim();

    (!text.is_empty()).then(|| text.to_owned())
}

/// PHP's date letters, as the language files have them, in `strftime`'s directives.
fn strftime(php: &str) -> String {
    php.chars()
        .map(|char| match char {
            'd' => "%d".to_owned(),
            'm' => "%m".to_owned(),
            'Y' => "%Y".to_owned(),
            'H' => "%H".to_owned(),
            'i' => "%M".to_owned(),
            '%' => "%%".to_owned(),
            other => other.to_string(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_amounts_and_numbers_as_intl_did() {
        let serbian = Format::new(Language::SerbianCyrillic);
        let english = Format::new(Language::English);
        let amount = |text: &str| text.parse::<Decimal>().unwrap();

        assert_eq!(serbian.separators("1234.50", true), "1.234,50");
        assert_eq!(english.separators("1234567.5", true), "1,234,567.5");
        assert_eq!(serbian.separators("-20.00", true), "-20,00");
        assert_eq!(serbian.separators("2200", false), "2200");
        assert_eq!(serbian.number(&json!(2200)), "2200");
        assert_eq!(serbian.number(&json!(2.5)), "2,5");
        assert_eq!(english.number(&json!("1234.125")), "1234.125");
        assert_eq!(strftime("d.m.Y. H:i"), "%d.%m.%Y. %H:%M");
        assert_eq!(
            serbian.separators(&round_half_up(&amount("20"), 2).with_scale(2).to_string(), true),
            "20,00"
        );
    }
}
