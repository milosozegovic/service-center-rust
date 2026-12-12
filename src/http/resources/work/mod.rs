mod assignee;
mod diagnostic_fee;
mod numbering;
mod order;
mod status;

pub use assignee::AssigneeResource;
pub use diagnostic_fee::DiagnosticFeeResource;
pub use numbering::WorkOrderNumberingResource;
pub use order::{OrderedPart, WorkOrderResource};
pub use status::WorkOrderStatusResource;
