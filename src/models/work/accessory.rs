use laravel::model::model;

/// Something left with the tool, e.g. "Battery 18V Makita" with its serial number (PHP log 009).
#[model(table = "work.order_accessories")]
pub struct WorkOrderAccessory {
    pub id: u64,
    pub order_id: u64,
    pub description: String,
    pub serial_number: Option<String>,
    #[default]
    pub position: i32,
}
