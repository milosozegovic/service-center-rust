use laravel::model::{BelongsTo, HasMany, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use super::{WorkOrderAccessory, WorkOrderLine, WorkOrderStatus, WorkOrderStatusChange};
use crate::models::User;
use crate::models::core::Location;
use crate::models::crm::{Asset, Client};

/// A tool taken in for service (PHP log 009). The number, status and creator are set by the intake, not filled.
#[model(table = "work.orders")]
pub struct WorkOrder {
    pub id: u64,
    pub number: String,
    pub location_id: u64,
    pub client_id: u64,
    pub asset_id: u64,
    pub status_id: u64,
    pub status_changed_at: Timestamp,
    pub assigned_to: Option<u64>,
    pub fault_description: String,
    pub visible_damage: Option<String>,
    pub notes: Option<String>,
    #[default]
    pub under_warranty: bool,
    pub client_approved_at: Option<Timestamp>,
    pub client_approved_by: Option<u64>,
    #[serde(skip)]
    pub search_text: String,
    pub created_by: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    /// The fee copied from the setting at intake (PHP log 019).
    pub diagnostic_fee_net: Option<Decimal>,
    pub diagnostic_fee_gross: Option<Decimal>,
    pub diagnostic_fee_includes_vat: Option<bool>,
    pub diagnostic_fee_vat_rate: Option<Decimal>,
    /// The shop's choice; unset is automatic: charged while there are no lines.
    pub diagnostic_fee_applies: Option<bool>,

    #[belongs_to]
    pub location: BelongsTo<Location>,
    #[belongs_to]
    pub client: BelongsTo<Client>,
    #[belongs_to]
    pub asset: BelongsTo<Asset>,
    #[belongs_to]
    pub status: BelongsTo<WorkOrderStatus>,
    #[belongs_to(foreign_key = "assigned_to")]
    pub assignee: BelongsTo<Option<User>>,
    #[belongs_to(foreign_key = "created_by")]
    pub creator: BelongsTo<Option<User>>,
    #[belongs_to(foreign_key = "client_approved_by")]
    pub client_approver: BelongsTo<Option<User>>,
    #[has_many(foreign_key = "order_id")]
    pub accessories: HasMany<WorkOrderAccessory>,
    #[has_many(foreign_key = "order_id")]
    pub status_changes: HasMany<WorkOrderStatusChange>,
    #[has_many(foreign_key = "order_id")]
    pub lines: HasMany<WorkOrderLine>,
}
