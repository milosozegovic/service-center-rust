use laravel::Enum;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Why stock was corrected (PHP log 018). What the correction's quantity means depends on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum AdjustmentReason {
    /// The quantity counted; the movement is the difference.
    Count,
    /// The quantity that left stock.
    Damage,
    /// The quantity that left stock.
    Loss,
    /// A change up or down, explained in the note.
    Other,
}

impl AdjustmentReason {
    pub const ALL: [Self; 4] = [Self::Count, Self::Damage, Self::Loss, Self::Other];
}

/// What changed stock (PHP log 010). Sales and transfers come later.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum MovementType {
    Receipt,
    Adjustment,
    /// Parts used on a work order: negative when they leave stock, positive when they come back (PHP log 019).
    Consumption,
}
