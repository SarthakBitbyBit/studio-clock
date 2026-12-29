pub const DEFAULT_WEEKLY_GOAL_HOURS: f64 = 10.0;
pub const DEFAULT_FUNDS_GOAL_INR: f64 = 10_000.0;
pub const SCHEMA_VERSION: u32 = 2;
pub const MONTHLY_BUDGET_CAP_INR: i64 = 1000;

pub const STORAGE_KEY_ACTIVE_SHIFT: &str = "studio-clock:activeShift:v1";
pub const STORAGE_KEY_SNAPSHOT: &str = "studio-clock:snapshot:v1";
pub const STORAGE_KEY_LOCAL_MODE: &str = "studio-clock:localMode:v1";
pub const STORAGE_KEY_ROADMAP_PACK: &str = "studio-clock:roadmapPack:v1";
pub const STORAGE_KEY_FUNDS_GOAL_INR: &str = "studio-clock:fundsGoalInr:v1";

pub const MAX_SHIFT_OBJECTIVE_CHARS: usize = 240;
pub const MAX_WRAP_NOTE_CHARS: usize = 500;
pub const MAX_LOCK_TITLE_CHARS: usize = 160;
pub const MAX_LOCK_NOTE_CHARS: usize = 500;
pub const MAX_REVIEW_TEXT_CHARS: usize = 2000;
pub const MAX_METRIC_NAME_CHARS: usize = 80;
pub const MAX_METRIC_UNIT_CHARS: usize = 32;
pub const MAX_ROADMAP_PACK_BYTES: usize = 900_000;

pub const MONTHLY_REVIEW_QUESTIONS: [(&str, &str); 9] = [
    ("completed", "1. What was completed this month?"),
    ("notCompleted", "2. What was NOT completed, and why?"),
    ("portfolioAsset", "3. Which portfolio asset improved?"),
    (
        "weaknessEvidence",
        "4. Which weakness improved (with concrete evidence)?",
    ),
    (
        "networkMoved",
        "5. Which contact, application, or opportunity moved?",
    ),
    (
        "hoursAndSpend",
        "6. Actual hours logged & ₹ spent (vs. ₹1,000 cap)?",
    ),
    (
        "learned",
        "7. What craft or production lesson did I learn?",
    ),
    ("nextMonthChange", "8. What changes next month?"),
    (
        "wellbeing",
        "9. Sleep, health, CSE grades, 9–11pm partner time & rest: all okay?",
    ),
];
