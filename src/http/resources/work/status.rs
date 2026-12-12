use serde::Serialize;
use utoipa::ToSchema;

use crate::enums::work::{StatusColor, WorkStage};
use crate::http::resources::described;
use crate::models::work::WorkOrderStatus;

#[derive(Serialize, ToSchema)]
pub struct WorkOrderStatusResource {
    pub id: u64,
    pub name: String,
    pub stage: WorkStage,
    pub color: StatusColor,
    pub archived: bool,
}

described!(WorkOrderStatusResource);

impl From<&WorkOrderStatus> for WorkOrderStatusResource {
    fn from(status: &WorkOrderStatus) -> Self {
        Self {
            id: status.id,
            name: status.name.clone(),
            stage: status.stage,
            color: status.color,
            archived: status.archived_at.is_some(),
        }
    }
}
