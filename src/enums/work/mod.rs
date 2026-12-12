use laravel::Enum;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// What a work order line charges for (PHP log 019).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum LineKind {
    Part,
    Labor,
}

/// The palette a status's color is chosen from; the SPA maps each to its tag colors.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum StatusColor {
    Sky,
    Violet,
    Amber,
    Orange,
    Emerald,
    Teal,
    Red,
    Slate,
}

impl StatusColor {
    pub const ALL: [Self; 8] = [
        Self::Sky,
        Self::Violet,
        Self::Amber,
        Self::Orange,
        Self::Emerald,
        Self::Teal,
        Self::Red,
        Self::Slate,
    ];
}

/// The fixed stages the code understands. A business names its own statuses and maps each to a stage (PHP log 008).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum WorkStage {
    Received,
    InProgress,
    WaitingForParts,
    WaitingForClient,
    Done,
    PickedUp,
    Cancelled,
}

impl WorkStage {
    /// The stages that close a work order.
    pub const ALL: [Self; 7] = [
        Self::Received,
        Self::InProgress,
        Self::WaitingForParts,
        Self::WaitingForClient,
        Self::Done,
        Self::PickedUp,
        Self::Cancelled,
    ];

    pub const CLOSED: [Self; 2] = [Self::PickedUp, Self::Cancelled];

    /// The stages in which the work is done, so its parts are out of stock (PHP log 019).
    pub const USED: [Self; 2] = [Self::Done, Self::PickedUp];
}
