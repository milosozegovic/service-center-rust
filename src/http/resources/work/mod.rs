mod assignee;
mod diagnostic_fee;
mod intake_slip_settings;
mod numbering;
mod order;
mod status;

pub use assignee::AssigneeResource;
pub use diagnostic_fee::DiagnosticFeeResource;
pub use intake_slip_settings::IntakeSlipSettingsResource;
pub use numbering::WorkOrderNumberingResource;
pub use order::{OrderedPart, WorkOrderResource};
pub use status::WorkOrderStatusResource;
