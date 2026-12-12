use serde::Serialize;
use serde_json::{Map, Value};
use utoipa::ToSchema;

use crate::http::resources::described;

/// What the business prints on the intake slip (PHP log 021).
#[derive(Serialize, ToSchema)]
pub struct IntakeSlipSettingsResource {
    pub terms: String,
}

described!(IntakeSlipSettingsResource);

impl From<&Map<String, Value>> for IntakeSlipSettingsResource {
    fn from(setting: &Map<String, Value>) -> Self {
        Self {
            terms: setting
                .get("terms")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
        }
    }
}
