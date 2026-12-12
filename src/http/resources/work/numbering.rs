use serde::Serialize;
use utoipa::ToSchema;

use crate::actions::work::{Numbering, peek};
use crate::http::resources::described;

/// The "work_orders.numbering" setting (PHP log 017).
#[derive(Serialize, ToSchema)]
pub struct WorkOrderNumberingResource {
    pub prefix: String,
    pub yearly: bool,
    pub next: u64,
    /// The number the next intake gets.
    pub preview: String,
}

described!(WorkOrderNumberingResource);

impl WorkOrderNumberingResource {
    pub async fn of(numbering: Numbering) -> laravel::Result<Self> {
        let (preview, _) = peek(numbering.clone()).await?;

        Ok(Self {
            prefix: numbering.prefix,
            yearly: numbering.yearly,
            next: numbering.next,
            preview,
        })
    }
}
