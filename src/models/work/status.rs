use laravel::model::model;
use laravel::time::Timestamp;

use crate::enums::work::{StatusColor, WorkStage};

/// A status the business named, mapped to a fixed stage (PHP log 008).
#[model(table = "work.statuses")]
pub struct WorkOrderStatus {
    pub id: u64,
    pub name: String,
    pub stage: WorkStage,
    pub color: StatusColor,
    #[default]
    pub position: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub archived_at: Option<Timestamp>,
}
