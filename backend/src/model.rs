//! Domain types: enums, API input and output. See docs/plan/04-data-model-and-api.md.

use serde::{Deserialize, Serialize};

/// Defines a string-backed enum with `as_str`, `parse` and `ALL`.
macro_rules! str_enum {
    ($(#[$meta:meta])* $name:ident { $($variant:ident => $text:literal),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum $name { $($variant),+ }

        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$variant),+];

            pub fn as_str(self) -> &'static str {
                match self { $($name::$variant => $text),+ }
            }

            pub fn parse(value: &str) -> Option<Self> {
                match value { $($text => Some($name::$variant),)+ _ => None }
            }
        }
    };
}

str_enum!(
    /// Story kind.
    Kind { Problem => "problem", Positive => "positive" }
);

str_enum!(
    /// Planned means of transport.
    Mode {
        LongDistance => "long_distance",
        Regional => "regional",
        SBahn => "sbahn",
        Subway => "subway",
        Tram => "tram",
        Bus => "bus",
        Other => "other",
    }
);

str_enum!(
    /// What happened (problem reports).
    Reason {
        Delay => "delay",
        Cancelled => "cancelled",
        PartialCancellation => "partial_cancellation",
        MissedConnection => "missed_connection",
        Overcrowded => "overcrowded",
        Other => "other",
    }
);

str_enum!(
    /// What the traveller actually used instead (problem reports).
    Alternative {
        SameLater => "same_later",
        RailReplacement => "rail_replacement",
        OtherConnection => "other_connection",
        Taxi => "taxi",
        Car => "car",
        Bicycle => "bicycle",
        EScooter => "e_scooter",
        Walk => "walk",
        Other => "other",
        None => "none",
    }
);

str_enum!(
    /// Did the alternative cost more or less than planned?
    CostEffect { More => "more", Same => "same", Less => "less", Unknown => "unknown" }
);

str_enum!(
    /// What was good (positive stories).
    Tag {
        OnTime => "on_time",
        ConnectionWorked => "connection_worked",
        FriendlyStaff => "friendly_staff",
        HelpfulPassengers => "helpful_passengers",
        GoodInformation => "good_information",
        CleanComfortable => "clean_comfortable",
        Scenic => "scenic",
        Other => "other",
    }
);

str_enum!(
    /// Means of transport of a single leg (optional details, F1.4).
    LegMode {
        LongDistance => "long_distance",
        Regional => "regional",
        SBahn => "sbahn",
        Subway => "subway",
        Tram => "tram",
        Bus => "bus",
        RailReplacement => "rail_replacement",
        Taxi => "taxi",
        Car => "car",
        Bicycle => "bicycle",
        EScooter => "e_scooter",
        Walk => "walk",
        Other => "other",
    }
);

impl LegMode {
    /// Public transport with a line designation (counted in line statistics).
    pub fn is_transit(self) -> bool {
        !matches!(self, LegMode::Taxi | LegMode::Car | LegMode::Bicycle | LegMode::EScooter | LegMode::Walk)
    }
}

str_enum!(
    /// Status of a planned leg (F1.6).
    LegStatus { OnTime => "on_time", Delayed => "delayed", Cancelled => "cancelled", Replaced => "replaced" }
);

str_enum!(
    /// Refund status (F1.7).
    Refund { NotClaimed => "not_claimed", Claimed => "claimed", Refunded => "refunded", Rejected => "rejected" }
);

str_enum!(
    /// Why a story was flagged.
    FlagReason {
        Offensive => "offensive",
        PersonalData => "personal_data",
        Illegal => "illegal",
        Spam => "spam",
        Other => "other",
    }
);

/// Raw story input as sent by the client. Everything is a string so that validation can
/// return precise, field-specific messages (see `validate.rs`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct StoryInput {
    pub kind: String,
    pub date: String,
    pub origin: String,
    pub destination: String,
    pub mode: String,
    pub line: Option<String>,
    pub planned_departure: Option<String>,
    pub planned_arrival: Option<String>,
    pub actual_arrival: Option<String>,
    pub reasons: Vec<String>,
    pub alternatives: Vec<String>,
    pub cost_effect: Option<String>,
    pub cost_amount_cents: Option<i64>,
    pub tags: Vec<String>,
    pub comment: Option<String>,
    pub details: Option<DetailsInput>,
    pub refund: Option<String>,
}

/// Raw optional details (all strings, validated in `validate.rs`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct DetailsInput {
    pub planned: SectionInput,
    pub actual: SectionInput,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct SectionInput {
    pub start: Option<String>,
    pub end: Option<String>,
    pub legs: Vec<LegInput>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct LegInput {
    pub mode: String,
    pub line: Option<String>,
    pub from: Option<String>,
    pub departure: Option<String>,
    pub to: Option<String>,
    pub arrival: Option<String>,
    pub status: Option<String>,
}

/// Validated details as stored (JSON column `details`) and returned by the API.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Details {
    pub planned: Section,
    pub actual: Section,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Section {
    pub start: Option<String>,
    pub end: Option<String>,
    pub legs: Vec<Leg>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Leg {
    pub mode: String,
    pub line: Option<String>,
    pub from: Option<String>,
    pub departure: Option<String>,
    pub to: Option<String>,
    pub arrival: Option<String>,
    pub status: Option<String>,
}

impl Section {
    pub fn is_empty(&self) -> bool {
        self.start.is_none() && self.end.is_none() && self.legs.is_empty()
    }
}

#[derive(Debug, Deserialize)]
pub struct RefundRequest {
    #[serde(default)]
    pub refund: Option<String>,
}

/// Solution of a proof-of-work challenge (see `captcha.rs`).
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CaptchaSolution {
    pub salt: String,
    pub challenge: String,
    pub signature: String,
    pub number: u64,
}

#[derive(Debug, Deserialize)]
pub struct CreateRequest {
    pub story: StoryInput,
    pub captcha: Option<CaptchaSolution>,
    /// Honeypot: a visually hidden field that humans leave empty.
    #[serde(default)]
    pub website: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateRequest {
    pub story: StoryInput,
}

#[derive(Debug, Deserialize)]
pub struct FlagRequest {
    #[serde(default)]
    pub reason: String,
    #[serde(default)]
    pub note: String,
    pub captcha: Option<CaptchaSolution>,
}

/// A validated, normalised story ready to be stored.
#[derive(Debug, Clone, PartialEq)]
pub struct NewStory {
    pub kind: Kind,
    pub date: String,
    pub origin: String,
    pub destination: String,
    pub mode: Mode,
    pub line: Option<String>,
    pub planned_departure: Option<String>,
    pub planned_arrival: Option<String>,
    pub actual_arrival: Option<String>,
    pub planned_minutes: Option<i64>,
    pub actual_minutes: Option<i64>,
    pub delay_minutes: Option<i64>,
    pub reasons: Vec<Reason>,
    pub alternatives: Vec<Alternative>,
    pub cost_effect: Option<CostEffect>,
    pub cost_amount_cents: Option<i64>,
    pub tags: Vec<Tag>,
    pub comment: String,
    pub details: Option<Details>,
    pub extra: crate::calc::DetailDurations,
    pub refund: Option<Refund>,
}

/// Database row of `stories` (public columns only).
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct StoryRow {
    pub id: String,
    pub kind: String,
    pub created_at: String,
    pub updated_at: Option<String>,
    pub travel_date: String,
    pub origin: String,
    pub destination: String,
    pub mode: String,
    pub line: Option<String>,
    pub planned_departure: Option<String>,
    pub planned_arrival: Option<String>,
    pub actual_arrival: Option<String>,
    pub planned_minutes: Option<i64>,
    pub actual_minutes: Option<i64>,
    pub delay_minutes: Option<i64>,
    pub reasons: String,
    pub alternatives: String,
    pub cost_effect: Option<String>,
    pub cost_amount_cents: Option<i64>,
    pub tags: String,
    pub comment: String,
    pub details: Option<String>,
    pub door_planned_minutes: Option<i64>,
    pub door_actual_minutes: Option<i64>,
    pub ride_planned_minutes: Option<i64>,
    pub ride_actual_minutes: Option<i64>,
    pub wait_planned_minutes: Option<i64>,
    pub wait_actual_minutes: Option<i64>,
    pub refund: Option<String>,
}

/// Column list matching `StoryRow`.
pub const STORY_COLUMNS: &str = "id, kind, created_at, updated_at, travel_date, origin, destination, mode, line, \
     planned_departure, planned_arrival, actual_arrival, planned_minutes, actual_minutes, delay_minutes, \
     reasons, alternatives, cost_effect, cost_amount_cents, tags, comment, details, door_planned_minutes, \
     door_actual_minutes, ride_planned_minutes, ride_actual_minutes, wait_planned_minutes, wait_actual_minutes, refund";

/// Public story representation.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Story {
    pub id: String,
    pub kind: String,
    pub created_at: String,
    pub updated_at: Option<String>,
    pub date: String,
    pub origin: String,
    pub destination: String,
    pub mode: String,
    pub line: Option<String>,
    pub planned_departure: Option<String>,
    pub planned_arrival: Option<String>,
    pub actual_arrival: Option<String>,
    pub planned_minutes: Option<i64>,
    pub actual_minutes: Option<i64>,
    pub delay_minutes: Option<i64>,
    pub reasons: Vec<String>,
    pub alternatives: Vec<String>,
    pub cost_effect: Option<String>,
    pub cost_amount_cents: Option<i64>,
    pub tags: Vec<String>,
    pub comment: String,
    pub details: Option<Details>,
    pub door_planned_minutes: Option<i64>,
    pub door_actual_minutes: Option<i64>,
    pub ride_planned_minutes: Option<i64>,
    pub ride_actual_minutes: Option<i64>,
    pub wait_planned_minutes: Option<i64>,
    pub wait_actual_minutes: Option<i64>,
    pub refund: Option<String>,
}

impl From<StoryRow> for Story {
    fn from(row: StoryRow) -> Self {
        let list = |json: &str| serde_json::from_str::<Vec<String>>(json).unwrap_or_default();
        Story {
            reasons: list(&row.reasons),
            alternatives: list(&row.alternatives),
            tags: list(&row.tags),
            id: row.id,
            kind: row.kind,
            created_at: row.created_at,
            updated_at: row.updated_at,
            date: row.travel_date,
            origin: row.origin,
            destination: row.destination,
            mode: row.mode,
            line: row.line,
            planned_departure: row.planned_departure,
            planned_arrival: row.planned_arrival,
            actual_arrival: row.actual_arrival,
            planned_minutes: row.planned_minutes,
            actual_minutes: row.actual_minutes,
            delay_minutes: row.delay_minutes,
            cost_effect: row.cost_effect,
            cost_amount_cents: row.cost_amount_cents,
            comment: row.comment,
            details: row.details.as_deref().and_then(|d| serde_json::from_str(d).ok()),
            door_planned_minutes: row.door_planned_minutes,
            door_actual_minutes: row.door_actual_minutes,
            ride_planned_minutes: row.ride_planned_minutes,
            ride_actual_minutes: row.ride_actual_minutes,
            wait_planned_minutes: row.wait_planned_minutes,
            wait_actual_minutes: row.wait_actual_minutes,
            refund: row.refund,
        }
    }
}

/// Serialise a list of enum values as a JSON array of their API names.
pub fn enum_list_json<T: Copy>(items: &[T], as_str: fn(T) -> &'static str) -> String {
    serde_json::to_string(&items.iter().map(|i| as_str(*i)).collect::<Vec<_>>()).unwrap_or_else(|_| "[]".into())
}
