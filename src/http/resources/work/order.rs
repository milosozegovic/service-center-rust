use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::Serialize;
use utoipa::ToSchema;

use super::WorkOrderStatusResource;
use crate::enums::work::LineKind;
use crate::http::resources::described;
use crate::models::work::{WorkOrder, WorkOrderLine};
use crate::support::money;

/// A work order as the PHP version's resource had it. A relation that wasn't loaded is left out; one that was, but
/// is empty, is `null`.
#[derive(Serialize, ToSchema)]
pub struct WorkOrderResource {
    pub id: u64,
    pub number: String,
    pub location_id: u64,
    pub client_id: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = OrderClient, inline, required = false)]
    pub client: Option<OrderClient>,
    pub asset_id: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = OrderAsset, inline, required = false)]
    pub asset: Option<OrderAsset>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = WorkOrderStatusResource, required = false)]
    pub status: Option<WorkOrderStatusResource>,
    #[schema(value_type = String, format = DateTime)]
    pub status_changed_at: Timestamp,
    #[schema(required = true)]
    pub assigned_to: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<String>, required = false)]
    pub assignee: Option<Option<String>>,
    pub fault_description: String,
    #[schema(required = true)]
    pub visible_damage: Option<String>,
    #[schema(required = true)]
    pub notes: Option<String>,
    pub under_warranty: bool,
    #[schema(value_type = Option<String>, format = DateTime, required = true)]
    pub client_approved_at: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<String>, required = false)]
    pub client_approved_by: Option<Option<String>>,
    /// Only on a single work order.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Vec<OrderAccessory>, inline, required = false)]
    pub accessories: Option<Vec<OrderAccessory>>,
    /// Newest first; only on a single work order.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Vec<StatusChange>, inline, required = false)]
    pub status_changes: Option<Vec<StatusChange>>,
    /// Parts and labor, with their totals; only on a single work order (PHP log 019).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Vec<OrderLine>, inline, required = false)]
    pub lines: Option<Vec<OrderLine>>,
    /// Null when the work order has no fee; only on a single work order.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<DiagnosticFee>, inline, required = false)]
    pub diagnostic_fee: Option<Option<DiagnosticFee>>,
    // the lines and the fee added up; only on a single work order (a doc comment would make utoipa wrap the schema)
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Totals, inline, required = false)]
    pub totals: Option<Totals>,
    /// Ordered parts; only in the dashboard's list.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Vec<OrderedPart>, inline, required = false)]
    pub ordered_parts: Option<Vec<OrderedPart>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<String>, required = false)]
    pub created_by: Option<Option<String>>,
    #[schema(value_type = Option<String>, format = DateTime, required = true)]
    pub created_at: Timestamp,
    #[schema(value_type = Option<String>, format = DateTime, required = true)]
    pub updated_at: Timestamp,
}

described!(WorkOrderResource);

#[derive(Serialize, ToSchema)]
pub struct OrderClient {
    pub id: u64,
    pub name: String,
    #[schema(required = true)]
    pub phone: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct OrderAsset {
    pub id: u64,
    #[serde(rename = "type")]
    #[schema(value_type = String)]
    pub asset_type: Option<String>,
    #[schema(required = true)]
    pub brand: Option<String>,
    #[schema(required = true)]
    pub model: Option<String>,
    #[schema(required = true)]
    pub identifier: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct OrderAccessory {
    pub description: String,
    #[schema(required = true)]
    pub serial_number: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct StatusChange {
    #[schema(required = true)]
    pub from: Option<WorkOrderStatusResource>,
    pub to: WorkOrderStatusResource,
    #[schema(required = true)]
    pub user: Option<String>,
    #[schema(value_type = String, format = DateTime)]
    pub created_at: Timestamp,
}

#[derive(Serialize, ToSchema)]
pub struct OrderLine {
    pub id: u64,
    pub kind: LineKind,
    #[schema(value_type = Option<LineItem>, inline, required = true)]
    pub item: Option<LineItem>,
    #[schema(required = true)]
    pub description: Option<String>,
    pub quantity: String,
    pub unit_price_net: String,
    pub unit_price_gross: String,
    pub price_includes_vat: bool,
    pub vat_rate: String,
    pub total_net: String,
    pub total_gross: String,
    #[schema(value_type = Option<String>, format = DateTime, required = true)]
    pub ordered_at: Option<Timestamp>,
    #[schema(value_type = Option<String>, required = true)]
    pub expected_on: Option<Date>,
    #[schema(value_type = Option<String>, format = DateTime, required = true)]
    pub arrived_at: Option<Timestamp>,
    /// Whether the part is out of stock for this work order: it's done.
    pub consumed: bool,
}

#[derive(Serialize, ToSchema)]
pub struct LineItem {
    pub id: u64,
    pub name: String,
    pub part_number: String,
    pub unit: String,
}

#[derive(Serialize, ToSchema)]
pub struct DiagnosticFee {
    #[schema(required = true)]
    pub price_net: Option<String>,
    #[schema(required = true)]
    pub price_gross: Option<String>,
    #[schema(required = true)]
    pub price_includes_vat: Option<bool>,
    /// Whether it's charged now.
    pub applies: bool,
    /// The shop's choice; null is automatic (charged while there are no lines).
    #[schema(required = true)]
    pub choice: Option<bool>,
}

#[derive(Serialize, ToSchema)]
pub struct Totals {
    pub net: String,
    pub vat: String,
    pub gross: String,
}

#[derive(Serialize, ToSchema)]
pub struct OrderedPart {
    pub id: u64,
    pub name: String,
    pub quantity: String,
    pub unit: String,
    #[schema(value_type = Option<String>, format = DateTime, required = true)]
    pub ordered_at: Option<Timestamp>,
    #[schema(value_type = Option<String>, required = true)]
    pub expected_on: Option<Date>,
    #[schema(value_type = Option<String>, format = DateTime, required = true)]
    pub arrived_at: Option<Timestamp>,
}

/// With whichever relations are loaded.
impl From<WorkOrder> for WorkOrderResource {
    fn from(order: WorkOrder) -> Self {
        let name = |user: &Option<crate::models::User>| user.as_ref().map(|user| user.name.clone());
        let lines = order
            .lines
            .try_loaded()
            .map(|lines| lines.iter().map(OrderLine::from).collect::<Vec<_>>());
        let fee = order.lines.try_loaded().map(|lines| fee(&order, lines));
        let totals = order.lines.try_loaded().map(|lines| totals(&order, lines));

        Self {
            id: order.id,
            number: order.number.clone(),
            location_id: order.location_id,
            client_id: order.client_id,
            client: order.client.try_loaded().map(|client| OrderClient {
                id: client.id,
                name: client.name.clone(),
                phone: client.phone.clone(),
            }),
            asset_id: order.asset_id,
            asset: order.asset.try_loaded().map(|asset| OrderAsset {
                id: asset.id,
                asset_type: asset.asset_type.try_loaded().map(|asset_type| asset_type.name.clone()),
                brand: asset.brand.clone(),
                model: asset.model.clone(),
                identifier: asset.identifier.clone(),
            }),
            status: order.status.try_loaded().map(WorkOrderStatusResource::from),
            status_changed_at: order.status_changed_at,
            assigned_to: order.assigned_to,
            assignee: order.assignee.try_loaded().map(name),
            fault_description: order.fault_description.clone(),
            visible_damage: order.visible_damage.clone(),
            notes: order.notes.clone(),
            under_warranty: order.under_warranty,
            client_approved_at: order.client_approved_at,
            client_approved_by: order.client_approver.try_loaded().map(name),
            accessories: order.accessories.try_loaded().map(|accessories| {
                accessories
                    .iter()
                    .map(|accessory| OrderAccessory {
                        description: accessory.description.clone(),
                        serial_number: accessory.serial_number.clone(),
                    })
                    .collect()
            }),
            status_changes: order.status_changes.try_loaded().map(|changes| {
                changes
                    .iter()
                    .map(|change| StatusChange {
                        from: change
                            .from
                            .try_loaded()
                            .and_then(Option::as_ref)
                            .map(WorkOrderStatusResource::from),
                        to: WorkOrderStatusResource::from(&*change.to),
                        user: change.user.try_loaded().and_then(name),
                        created_at: change.created_at,
                    })
                    .collect()
            }),
            lines,
            diagnostic_fee: fee,
            totals,
            ordered_parts: None,
            created_by: order.creator.try_loaded().map(name),
            created_at: order.created_at,
            updated_at: order.updated_at,
        }
    }
}

impl WorkOrderResource {
    /// For the dashboard: the lines loaded are the ordered parts, shown as such rather than as lines.
    pub fn with_ordered_parts(order: WorkOrder) -> Self {
        let parts = order.lines.iter().map(OrderedPart::from_line).collect();
        let mut resource = Self::from(order);
        resource.lines = None;
        resource.diagnostic_fee = None;
        resource.totals = None;
        resource.ordered_parts = Some(parts);

        resource
    }
}

impl From<&WorkOrderLine> for OrderLine {
    fn from(line: &WorkOrderLine) -> Self {
        let (total_net, total_gross) = line_totals(line);

        Self {
            id: line.id,
            kind: line.kind,
            item: line.item.try_loaded().and_then(Option::as_ref).map(|item| LineItem {
                id: item.id,
                name: item.name.clone(),
                part_number: item.part_number.clone(),
                unit: item.unit.try_loaded().map(|unit| unit.name.clone()).unwrap_or_default(),
            }),
            description: line.description.clone(),
            quantity: money::text(&line.quantity, 3),
            unit_price_net: money::text(&line.unit_price_net, 2),
            unit_price_gross: money::text(&line.unit_price_gross, 2),
            price_includes_vat: line.price_includes_vat,
            vat_rate: money::text(&line.vat_rate, 2),
            total_net: money::text(&total_net, 2),
            total_gross: money::text(&total_gross, 2),
            ordered_at: line.ordered_at,
            expected_on: line.expected_on,
            arrived_at: line.arrived_at,
            consumed: line.consumed_quantity > Decimal::from(0),
        }
    }
}

impl OrderedPart {
    pub fn from_line(line: &WorkOrderLine) -> Self {
        let item = line.item.try_loaded().and_then(Option::as_ref);

        Self {
            id: line.id,
            name: item.map(|item| item.name.clone()).unwrap_or_default(),
            quantity: money::text(&line.quantity, 3),
            unit: item
                .and_then(|item| item.unit.try_loaded().map(|unit| unit.name.clone()))
                .unwrap_or_default(),
            ordered_at: line.ordered_at,
            expected_on: line.expected_on,
            arrived_at: line.arrived_at,
        }
    }
}

fn line_totals(line: &WorkOrderLine) -> (Decimal, Decimal) {
    money::line_totals(
        &line.unit_price_net,
        &line.unit_price_gross,
        line.price_includes_vat,
        &line.quantity,
        &line.vat_rate,
    )
}

/// Whether the diagnostic fee is charged: the shop's choice, or, left automatic, while there are no lines.
fn fee_applies(order: &WorkOrder, lines: &[WorkOrderLine]) -> bool {
    order.diagnostic_fee_net.is_some() && order.diagnostic_fee_applies.unwrap_or(lines.is_empty())
}

fn fee(order: &WorkOrder, lines: &[WorkOrderLine]) -> Option<DiagnosticFee> {
    order.diagnostic_fee_net.as_ref()?;

    Some(DiagnosticFee {
        price_net: order.diagnostic_fee_net.as_ref().map(|net| money::text(net, 2)),
        price_gross: order.diagnostic_fee_gross.as_ref().map(|gross| money::text(gross, 2)),
        price_includes_vat: order.diagnostic_fee_includes_vat,
        applies: fee_applies(order, lines),
        choice: order.diagnostic_fee_applies,
    })
}

/// The lines and the diagnostic fee added up.
fn totals(order: &WorkOrder, lines: &[WorkOrderLine]) -> Totals {
    let (mut net, mut gross) = (Decimal::from(0), Decimal::from(0));
    for line in lines {
        let (line_net, line_gross) = line_totals(line);
        net += line_net;
        gross += line_gross;
    }
    if fee_applies(order, lines) {
        let zero = Decimal::from(0);
        net += order.diagnostic_fee_net.clone().unwrap_or_else(|| zero.clone());
        gross += order.diagnostic_fee_gross.clone().unwrap_or(zero);
    }

    Totals {
        net: money::text(&net, 2),
        vat: money::text(&(&gross - &net), 2),
        gross: money::text(&gross, 2),
    }
}
