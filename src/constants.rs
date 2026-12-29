pub const DEFAULT_WEEKLY_GOAL_HOURS: f64 = 10.0;
pub const SCHEMA_VERSION: u32 = 1;

pub const STORAGE_KEY_ACTIVE_SHIFT: &str = "studio-clock:activeShift:v1";
pub const STORAGE_KEY_SNAPSHOT: &str = "studio-clock:snapshot:v1";
pub const STORAGE_KEY_LOCAL_MODE: &str = "studio-clock:localMode:v1";

pub const MAX_SHIFT_OBJECTIVE_CHARS: usize = 240;
pub const MAX_WRAP_NOTE_CHARS: usize = 500;
pub const MAX_LOCK_TITLE_CHARS: usize = 160;
pub const MAX_LOCK_NOTE_CHARS: usize = 500;
pub const MAX_REVIEW_TEXT_CHARS: usize = 2000;
pub const MAX_METRIC_NAME_CHARS: usize = 80;
pub const MAX_METRIC_UNIT_CHARS: usize = 32;
