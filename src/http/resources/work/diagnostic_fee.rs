use laravel::numeric::Decimal;
use serde::Serialize;
use serde_json::{Map, Value};
use utoipa::ToSchema;

use crate::http::resources::described;
use crate::support::money;

/// The diagnostic fee setting, with both amounts at the business's current VAT rate.
#[derive(Serialize, ToSchema)]
pub struct DiagnosticFeeResource {
    pub enabled: bool,
    #[schema(required = true)]
    pub price_net: Option<String>,
    #[schema(required = true)]
    pub price_gross: Option<String>,
    pub price_includes_vat: bool,
}

described!(DiagnosticFeeResource);

impl DiagnosticFeeResource {
    pub fn new(setting: &Map<String, Value>, rate: &Decimal) -> Self {
        let includes_vat = setting
            .get("price_includes_vat")
            .and_then(Value::as_bool)
            .unwrap_or(true);
        let amounts = setting
            .get("price")
            .and_then(crate::support::decimal::of)
            .map(|price| money::amounts(&price, includes_vat, rate));

        Self {
            enabled: setting.get("enabled").and_then(Value::as_bool).unwrap_or(false),
            price_net: amounts.as_ref().map(|(net, _)| money::text(net, 2)),
            price_gross: amounts.as_ref().map(|(_, gross)| money::text(gross, 2)),
            price_includes_vat: includes_vat,
        }
    }
}
