use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DepartmentId {
    WritersRoom,
    DirectorsChair,
    ActorsGym,
    ProductionHustle,
}

impl DepartmentId {
    pub const ALL: [DepartmentId; 4] = [
        DepartmentId::WritersRoom,
        DepartmentId::DirectorsChair,
        DepartmentId::ActorsGym,
        DepartmentId::ProductionHustle,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            DepartmentId::WritersRoom => "writers_room",
            DepartmentId::DirectorsChair => "directors_chair",
            DepartmentId::ActorsGym => "actors_gym",
            DepartmentId::ProductionHustle => "production_hustle",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "writers_room" => Some(DepartmentId::WritersRoom),
            "directors_chair" => Some(DepartmentId::DirectorsChair),
            "actors_gym" => Some(DepartmentId::ActorsGym),
            "production_hustle" => Some(DepartmentId::ProductionHustle),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            DepartmentId::WritersRoom => "Writers' Room",
            DepartmentId::DirectorsChair => "Director's Chair",
            DepartmentId::ActorsGym => "Actor's Gym",
            DepartmentId::ProductionHustle => "Production & Hustle",
        }
    }

    pub fn short_name(self) -> &'static str {
        match self {
            DepartmentId::WritersRoom => "Writing",
            DepartmentId::DirectorsChair => "Directing",
            DepartmentId::ActorsGym => "Acting",
            DepartmentId::ProductionHustle => "Production",
        }
    }

    pub fn default_target_pct(self) -> f64 {
        match self {
            DepartmentId::WritersRoom => 40.0,
            DepartmentId::DirectorsChair => 30.0,
            DepartmentId::ActorsGym => 15.0,
            DepartmentId::ProductionHustle => 15.0,
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            DepartmentId::WritersRoom => "Pages, outlines, structure, and dialogue passes.",
            DepartmentId::DirectorsChair => "Shot lists, lookbooks, rehearsals, and edit notes.",
            DepartmentId::ActorsGym => "Monologues, scene work, voice, and camera reps.",
            DepartmentId::ProductionHustle => "Pitching, scheduling, casting, and outreach.",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ShiftOutcome {
    Yes,
    Partial,
    No,
}

impl ShiftOutcome {
    pub fn as_str(self) -> &'static str {
        match self {
            ShiftOutcome::Yes => "yes",
            ShiftOutcome::Partial => "partial",
            ShiftOutcome::No => "no",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ShiftOutcome::Yes => "Completed",
            ShiftOutcome::Partial => "Partial",
            ShiftOutcome::No => "Incomplete",
        }
    }

    pub fn button_label(self) -> &'static str {
        match self {
            ShiftOutcome::Yes => "Yes",
            ShiftOutcome::Partial => "Partial",
            ShiftOutcome::No => "No",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabId {
    Dashboard,
    Calendar,
    Stats,
    Review,
}

impl TabId {
    pub fn title(self) -> &'static str {
        match self {
            TabId::Dashboard => "Studio",
            TabId::Calendar => "History",
            TabId::Stats => "Stats",
            TabId::Review => "Review",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HoursCardRange {
    #[serde(rename = "week")]
    Week,
    #[serde(rename = "7d")]
    Last7Days,
    #[serde(rename = "all")]
    All,
}

impl Default for HoursCardRange {
    fn default() -> Self {
        HoursCardRange::Week
    }
}

impl HoursCardRange {
    pub fn label(self) -> &'static str {
        match self {
            HoursCardRange::Week => "Hours logged",
            HoursCardRange::Last7Days => "Hours (7d)",
            HoursCardRange::All => "All-time hours",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncStatus {
    Synced,
    Syncing,
    Offline,
    Local,
}

impl SyncStatus {
    pub fn label(self) -> &'static str {
        match self {
            SyncStatus::Synced => "Synced",
            SyncStatus::Syncing => "Syncing...",
            SyncStatus::Offline => "Offline",
            SyncStatus::Local => "Offline",
        }
    }

    pub fn class_name(self) -> &'static str {
        match self {
            SyncStatus::Synced => "synced",
            SyncStatus::Syncing => "syncing",
            SyncStatus::Offline => "offline",
            SyncStatus::Local => "local",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Shift {
    pub id: String,
    pub department_id: DepartmentId,
    pub objective: String,
    pub started_at: i64,
    pub ended_at: i64,
    pub duration_ms: i64,
    pub date_key: String,
    pub outcome: ShiftOutcome,
    #[serde(default)]
    pub wrap_note: String,
    #[serde(default)]
    pub output_metric_id: Option<String>,
    #[serde(default)]
    pub output_value: Option<f64>,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveShift {
    pub id: String,
    pub department_id: DepartmentId,
    pub objective: String,
    pub started_at: i64,
    #[serde(default)]
    pub accumulated_paused_ms: i64,
    #[serde(default)]
    pub paused_at: Option<i64>,
    #[serde(default)]
    pub is_paused: bool,
    pub updated_at: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeeklyLock {
    pub week_key: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub shipped: bool,
    #[serde(default)]
    pub shipped_at: Option<i64>,
    pub updated_at: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeeklyReview {
    pub id: String,
    pub week_key: String,
    #[serde(default)]
    pub shipped: String,
    #[serde(default)]
    pub stalled: String,
    #[serde(default)]
    pub next_friday_lock: String,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomMetric {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub unit: String,
    #[serde(default)]
    pub department_id: Option<DepartmentId>,
    #[serde(default)]
    pub value: f64,
    pub created_at: i64,
    pub updated_at: i64,
}

// Keep snake_case field names to match Firestore security rules verbatim.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DepartmentTargets {
    pub writers_room: f64,
    pub directors_chair: f64,
    pub actors_gym: f64,
    pub production_hustle: f64,
}

impl Default for DepartmentTargets {
    fn default() -> Self {
        Self {
            writers_room: 40.0,
            directors_chair: 30.0,
            actors_gym: 15.0,
            production_hustle: 15.0,
        }
    }
}

impl DepartmentTargets {
    pub fn get(self, id: DepartmentId) -> f64 {
        match id {
            DepartmentId::WritersRoom => self.writers_room,
            DepartmentId::DirectorsChair => self.directors_chair,
            DepartmentId::ActorsGym => self.actors_gym,
            DepartmentId::ProductionHustle => self.production_hustle,
        }
    }

    pub fn set(&mut self, id: DepartmentId, value: f64) {
        let clamped = if value.is_finite() {
            value.clamp(0.0, 100.0)
        } else {
            0.0
        };
        match id {
            DepartmentId::WritersRoom => self.writers_room = clamped,
            DepartmentId::DirectorsChair => self.directors_chair = clamped,
            DepartmentId::ActorsGym => self.actors_gym = clamped,
            DepartmentId::ProductionHustle => self.production_hustle = clamped,
        }
    }

    pub fn total(self) -> f64 {
        ((self.writers_room + self.directors_chair + self.actors_gym + self.production_hustle)
            * 10.0)
            .round()
            / 10.0
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StudioSettings {
    pub weekly_goal_hours: f64,
    #[serde(default)]
    pub department_targets: DepartmentTargets,
    #[serde(default)]
    pub hours_card_range: HoursCardRange,
    #[serde(default)]
    pub updated_at: i64,
}

impl Default for StudioSettings {
    fn default() -> Self {
        Self {
            weekly_goal_hours: crate::constants::DEFAULT_WEEKLY_GOAL_HOURS,
            department_targets: DepartmentTargets::default(),
            hours_card_range: HoursCardRange::Week,
            updated_at: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StudioDataSnapshot {
    #[serde(default)]
    pub shifts: Vec<Shift>,
    #[serde(default)]
    pub weekly_locks: BTreeMap<String, WeeklyLock>,
    #[serde(default)]
    pub reviews: Vec<WeeklyReview>,
    #[serde(default)]
    pub custom_metrics: Vec<CustomMetric>,
    #[serde(default)]
    pub active_shift: Option<ActiveShift>,
    #[serde(default)]
    pub settings: StudioSettings,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StudioBackupPayload {
    pub app: String,
    pub schema_version: u32,
    pub exported_at: i64,
    pub shifts: Vec<Shift>,
    pub weekly_locks: BTreeMap<String, WeeklyLock>,
    pub reviews: Vec<WeeklyReview>,
    pub custom_metrics: Vec<CustomMetric>,
    pub active_shift: Option<ActiveShift>,
    pub settings: StudioSettings,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthUser {
    pub uid: String,
    #[serde(default)]
    pub display_name: String,
    #[serde(default)]
    pub email: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthEvent {
    pub ready: bool,
    pub user: Option<AuthUser>,
    #[serde(default)]
    pub sdk_failed: bool,
}
