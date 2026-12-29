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
            DepartmentId::ProductionHustle => "Production & Networking",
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
    Roadmap,
    Review,
    Hub,
    Calendar,
    Stats,
}

impl TabId {
    pub fn title(self) -> &'static str {
        match self {
            TabId::Dashboard => "Studio",
            TabId::Roadmap => "104-Week Plan",
            TabId::Review => "Reviews",
            TabId::Hub => "Career Hub",
            TabId::Calendar => "History",
            TabId::Stats => "Stats",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HubSection {
    Projects,
    Opportunities,
    StudyGuide,
    Learning,
    Network,
    Finance,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CapacityTier {
    Low,
    Standard,
    Stretch,
}

impl Default for CapacityTier {
    fn default() -> Self {
        CapacityTier::Standard
    }
}

impl CapacityTier {
    pub const ALL: [CapacityTier; 3] = [
        CapacityTier::Low,
        CapacityTier::Standard,
        CapacityTier::Stretch,
    ];

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "low" => Some(CapacityTier::Low),
            "standard" => Some(CapacityTier::Standard),
            "stretch" => Some(CapacityTier::Stretch),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            CapacityTier::Low => "low",
            CapacityTier::Standard => "standard",
            CapacityTier::Stretch => "stretch",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            CapacityTier::Low => "Low",
            CapacityTier::Standard => "Standard",
            CapacityTier::Stretch => "Stretch",
        }
    }

    #[allow(dead_code)]
    pub fn short_label(self) -> &'static str {
        match self {
            CapacityTier::Low => "Low",
            CapacityTier::Standard => "Std",
            CapacityTier::Stretch => "Stretch",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WeekLoadType {
    Preflight,
    Term,
    Exam,
    Recovery,
    Shoot,
    Vacation,
    Performance,
}

impl WeekLoadType {
    pub fn as_str(self) -> &'static str {
        match self {
            WeekLoadType::Preflight => "preflight",
            WeekLoadType::Term => "term",
            WeekLoadType::Exam => "exam",
            WeekLoadType::Recovery => "recovery",
            WeekLoadType::Shoot => "shoot",
            WeekLoadType::Vacation => "vacation",
            WeekLoadType::Performance => "performance",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "preflight" => Some(WeekLoadType::Preflight),
            "term" => Some(WeekLoadType::Term),
            "exam" => Some(WeekLoadType::Exam),
            "recovery" => Some(WeekLoadType::Recovery),
            "shoot" => Some(WeekLoadType::Shoot),
            "vacation" => Some(WeekLoadType::Vacation),
            "performance" => Some(WeekLoadType::Performance),
            _ => None,
        }
    }

    pub fn badge(self) -> &'static str {
        match self {
            WeekLoadType::Preflight => "Preflight",
            WeekLoadType::Term => "Term",
            WeekLoadType::Exam => "Exam Mode",
            WeekLoadType::Recovery => "Recovery",
            WeekLoadType::Shoot => "Shoot Block",
            WeekLoadType::Vacation => "Vacation",
            WeekLoadType::Performance => "Show Week",
        }
    }

    pub fn option_label(self) -> &'static str {
        match self {
            WeekLoadType::Preflight => "Preflight",
            WeekLoadType::Term => "Term",
            WeekLoadType::Exam => "Exam / Maintenance",
            WeekLoadType::Recovery => "Recovery",
            WeekLoadType::Shoot => "Shoot Block",
            WeekLoadType::Vacation => "Vacation",
            WeekLoadType::Performance => "Show Week",
        }
    }

    pub const ALL: [WeekLoadType; 7] = [
        WeekLoadType::Preflight,
        WeekLoadType::Term,
        WeekLoadType::Exam,
        WeekLoadType::Recovery,
        WeekLoadType::Shoot,
        WeekLoadType::Vacation,
        WeekLoadType::Performance,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum ProjectTag {
    #[serde(rename = "IFP")]
    Ifp,
    #[serde(rename = "RASM")]
    Rasm,
    #[serde(rename = "FYEO")]
    Fyeo,
    #[serde(rename = "PORTFOLIO")]
    Portfolio,
    #[serde(rename = "FEATURE")]
    Feature,
    #[serde(rename = "OTT")]
    Ott,
    #[serde(rename = "CRAFT")]
    Craft,
    #[serde(rename = "ADMIN")]
    Admin,
}

impl ProjectTag {
    pub const ALL: [ProjectTag; 8] = [
        ProjectTag::Ifp,
        ProjectTag::Rasm,
        ProjectTag::Fyeo,
        ProjectTag::Portfolio,
        ProjectTag::Feature,
        ProjectTag::Ott,
        ProjectTag::Craft,
        ProjectTag::Admin,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            ProjectTag::Ifp => "IFP",
            ProjectTag::Rasm => "RASM",
            ProjectTag::Fyeo => "FYEO",
            ProjectTag::Portfolio => "PORTFOLIO",
            ProjectTag::Feature => "FEATURE",
            ProjectTag::Ott => "OTT",
            ProjectTag::Craft => "CRAFT",
            ProjectTag::Admin => "ADMIN",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "IFP" => Some(ProjectTag::Ifp),
            "RASM" => Some(ProjectTag::Rasm),
            "FYEO" => Some(ProjectTag::Fyeo),
            "PORTFOLIO" => Some(ProjectTag::Portfolio),
            "FEATURE" => Some(ProjectTag::Feature),
            "OTT" => Some(ProjectTag::Ott),
            "CRAFT" => Some(ProjectTag::Craft),
            "ADMIN" => Some(ProjectTag::Admin),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RoadmapTaskKind {
    Core,
    Learn,
    Assignment,
    Networking,
    Gate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ReviewTriggerKind {
    Weekly,
    Monthly,
    Quarterly,
    Gate,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoadmapTask {
    pub id: String,
    pub title: String,
    pub priority: u8,
    pub day_offset: u8,
    pub kind: RoadmapTaskKind,
    pub department_id: DepartmentId,
    pub project_tag: ProjectTag,
    pub estimated_minutes: u32,
    #[serde(default)]
    pub resource_url: Option<String>,
    #[serde(default)]
    pub done_when: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoadmapGate {
    pub id: String,
    pub title: String,
    pub date: String,
    pub pass_criteria: String,
    pub fail_action: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoadmapHours {
    pub low: f64,
    pub standard: f64,
    pub stretch: f64,
}

impl RoadmapHours {
    pub fn for_tier(&self, tier: CapacityTier) -> f64 {
        match tier {
            CapacityTier::Low => self.low,
            CapacityTier::Standard => self.standard,
            CapacityTier::Stretch => self.stretch,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoadmapWeek {
    pub week_number: u32,
    pub week_key: String,
    pub start_date: String,
    pub end_date: String,
    pub quarter: String,
    #[serde(default)]
    pub quarter_milestone: String,
    pub load: WeekLoadType,
    pub objective: String,
    #[serde(default)]
    pub tasks: Vec<RoadmapTask>,
    pub deliverable: String,
    pub done_when: String,
    pub fallback: String,
    pub hours: RoadmapHours,
    #[serde(default)]
    pub gate: Option<RoadmapGate>,
    #[serde(default)]
    pub networking_target: Option<String>,
    #[serde(default)]
    pub reflection_prompt: String,
    #[serde(default)]
    pub review_triggers: Vec<ReviewTriggerKind>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectBrief {
    pub id: ProjectTag,
    pub title: String,
    pub role: String,
    pub status: String,
    pub target_milestone: String,
    pub critical_check: String,
    #[serde(default)]
    pub rules: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpportunitySeed {
    pub id: String,
    pub name: String,
    pub fit: String,
    pub project_tag: ProjectTag,
    pub status_summary: String,
    pub deadline_label: String,
    pub event_window: String,
    pub cost_label: String,
    pub url: String,
    pub rules_summary: String,
    pub next_action: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LearningResourceSeed {
    pub id: String,
    pub category: String,
    pub title: String,
    pub language: String,
    pub cost: String,
    pub duration: String,
    #[serde(default)]
    pub url: Option<String>,
    pub exercise: String,
}

/// Private account-linked roadmap pack imported from a separate JSON file and synced
/// exclusively under `users/{uid}/careerState/roadmapPack`.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoadmapPack {
    #[serde(default = "default_pack_schema")]
    pub schema_version: u32,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub owner_email: String,
    #[serde(default)]
    pub weeks: Vec<RoadmapWeek>,
    #[serde(default)]
    pub projects: Vec<ProjectBrief>,
    #[serde(default)]
    pub opportunities: Vec<OpportunitySeed>,
    #[serde(default)]
    pub learning_resources: Vec<LearningResourceSeed>,
    #[serde(default)]
    pub cold_email_template: String,
}

fn default_pack_schema() -> u32 {
    1
}

/// Firestore document wrapper for `users/{uid}/careerState/roadmapPack`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoredRoadmapPackDoc {
    pub schema_version: u32,
    pub owner_uid: String,
    pub owner_email: String,
    pub pack_json: String,
    pub week_count: u32,
    pub updated_at: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoadmapWeekProgress {
    pub week_key: String,
    #[serde(default)]
    pub selected_tier: CapacityTier,
    #[serde(default)]
    pub load_override: Option<WeekLoadType>,
    #[serde(default)]
    pub completed_task_ids: Vec<String>,
    #[serde(default)]
    pub skipped_task_ids: Vec<String>,
    #[serde(default)]
    pub collapsed_to_fallback: bool,
    #[serde(default)]
    pub spend_inr: f64,
    #[serde(default)]
    pub blocker: String,
    #[serde(default)]
    pub evidence_path: String,
    #[serde(default)]
    pub gate_outcome: Option<String>,
    pub updated_at: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DailyCheckIn {
    pub date_key: String,
    #[serde(default)]
    pub top_target: String,
    #[serde(default)]
    pub completed: bool,
    #[serde(default)]
    pub reflection_note: String,
    #[serde(default = "default_energy")]
    pub energy: String,
    pub updated_at: i64,
}

fn default_energy() -> String {
    "good".to_string()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StructuredReview {
    pub id: String,
    pub kind: String,
    pub period_key: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub answers: BTreeMap<String, String>,
    #[serde(default)]
    pub spend_inr: Option<f64>,
    #[serde(default)]
    pub outcome: String,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkContact {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub how_known: String,
    #[serde(default)]
    pub last_contact_date: String,
    #[serde(default)]
    pub what_sent: String,
    #[serde(default = "default_reply_status")]
    pub reply_status: String,
    #[serde(default)]
    pub next_follow_up_date: String,
    #[serde(default)]
    pub notes: String,
    pub created_at: i64,
    pub updated_at: i64,
}

fn default_reply_status() -> String {
    "waiting".to_string()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FinanceEntry {
    pub id: String,
    pub date_key: String,
    pub project_tag: ProjectTag,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub amount_inr: f64,
    #[serde(default = "default_fin_type")]
    pub r#type: String,
    pub created_at: i64,
    pub updated_at: i64,
}

fn default_fin_type() -> String {
    "expense".to_string()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpportunityRecord {
    pub id: String,
    #[serde(default = "default_opp_status")]
    pub status: String,
    #[serde(default)]
    pub notes: String,
    pub updated_at: i64,
}

fn default_opp_status() -> String {
    "watching".to_string()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CareerResourcesDoc {
    pub completed_resource_ids: Vec<String>,
    pub updated_at: i64,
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
    #[serde(default)]
    pub roadmap_task_id: Option<String>,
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
    #[serde(default)]
    pub roadmap_task_id: Option<String>,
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
    #[serde(default)]
    pub roadmap_progress: BTreeMap<String, RoadmapWeekProgress>,
    #[serde(default)]
    pub daily_check_ins: BTreeMap<String, DailyCheckIn>,
    #[serde(default)]
    pub structured_reviews: Vec<StructuredReview>,
    #[serde(default)]
    pub network_contacts: Vec<NetworkContact>,
    #[serde(default)]
    pub finance_entries: Vec<FinanceEntry>,
    #[serde(default)]
    pub opportunity_records: BTreeMap<String, OpportunityRecord>,
    #[serde(default)]
    pub completed_resource_ids: Vec<String>,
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
    #[serde(default)]
    pub roadmap_progress: BTreeMap<String, RoadmapWeekProgress>,
    #[serde(default)]
    pub daily_check_ins: BTreeMap<String, DailyCheckIn>,
    #[serde(default)]
    pub structured_reviews: Vec<StructuredReview>,
    #[serde(default)]
    pub network_contacts: Vec<NetworkContact>,
    #[serde(default)]
    pub finance_entries: Vec<FinanceEntry>,
    #[serde(default)]
    pub opportunity_records: BTreeMap<String, OpportunityRecord>,
    #[serde(default)]
    pub completed_resource_ids: Vec<String>,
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
