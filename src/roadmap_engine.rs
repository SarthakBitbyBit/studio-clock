use std::collections::{BTreeMap, BTreeSet};

use crate::date::{
    format_date_key, get_monday_week_key, iso_weekday_index, parse_date_key, to_date_key,
    MONTH_SHORT,
};
use crate::stats::DaySummary;
use crate::types::{
    CapacityTier, DailyCheckIn, FinanceEntry, ReviewTriggerKind, RoadmapTask, RoadmapWeek,
    RoadmapWeekProgress, StructuredReview, WeekLoadType, WeeklyReview,
};

pub const WEEKDAY_NAMES: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoadmapStatus {
    PreflightEarly,
    Active,
    AfterEnd,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CurrentRoadmapResolution {
    pub week: RoadmapWeek,
    pub status: RoadmapStatus,
}

fn today_iso_offset(now_ms: i64) -> u8 {
    let key = to_date_key(now_ms);
    parse_date_key(&key)
        .map(|(y, m, d)| iso_weekday_index(y, m, d) as u8)
        .unwrap_or(0)
}

pub fn get_current_roadmap_week(
    weeks: &[RoadmapWeek],
    now_ms: i64,
) -> Option<CurrentRoadmapResolution> {
    if weeks.is_empty() {
        return None;
    }
    let today_key = to_date_key(now_ms);
    let week_key = get_monday_week_key(&today_key);

    if let Some(exact) = weeks.iter().find(|w| w.week_key == week_key) {
        return Some(CurrentRoadmapResolution {
            week: exact.clone(),
            status: RoadmapStatus::Active,
        });
    }
    let first = &weeks[0];
    let last = &weeks[weeks.len() - 1];
    if week_key < first.week_key {
        Some(CurrentRoadmapResolution {
            week: first.clone(),
            status: RoadmapStatus::PreflightEarly,
        })
    } else {
        Some(CurrentRoadmapResolution {
            week: last.clone(),
            status: RoadmapStatus::AfterEnd,
        })
    }
}

pub fn find_week_for_task(weeks: &[RoadmapWeek], task_id: &str) -> Option<RoadmapWeek> {
    weeks
        .iter()
        .find(|w| w.tasks.iter().any(|t| t.id == task_id))
        .cloned()
}

pub fn get_effective_load(
    week: &RoadmapWeek,
    progress: Option<&RoadmapWeekProgress>,
) -> WeekLoadType {
    progress.and_then(|p| p.load_override).unwrap_or(week.load)
}

pub fn get_default_tier_for_load(load: WeekLoadType) -> CapacityTier {
    match load {
        WeekLoadType::Exam => CapacityTier::Low,
        WeekLoadType::Vacation | WeekLoadType::Shoot | WeekLoadType::Performance => {
            CapacityTier::Stretch
        }
        _ => CapacityTier::Standard,
    }
}

pub fn get_active_tier(
    week: &RoadmapWeek,
    progress: Option<&RoadmapWeekProgress>,
) -> CapacityTier {
    if let Some(p) = progress {
        return p.selected_tier;
    }
    get_default_tier_for_load(get_effective_load(week, progress))
}

pub fn is_task_in_tier(task: &RoadmapTask, tier: CapacityTier) -> bool {
    match tier {
        CapacityTier::Low => task.priority == 1,
        CapacityTier::Standard => task.priority <= 3,
        CapacityTier::Stretch => true,
    }
}

pub fn get_tasks_for_tier(week: &RoadmapWeek, tier: CapacityTier) -> Vec<&RoadmapTask> {
    let mut tasks: Vec<&RoadmapTask> = week
        .tasks
        .iter()
        .filter(|t| is_task_in_tier(t, tier))
        .collect();
    if tasks.is_empty() {
        if let Some(first) = week.tasks.first() {
            tasks.push(first);
        }
    }
    tasks
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskBucket {
    Backlog,
    Today,
    Upcoming,
}

#[derive(Debug, Clone, PartialEq)]
pub struct QueuedTaskItem {
    pub task: RoadmapTask,
    pub bucket: TaskBucket,
    pub day_label: &'static str,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DailyTaskQueue {
    pub tier: CapacityTier,
    pub load: WeekLoadType,
    pub target_hours: f64,
    pub active_queue: Vec<QueuedTaskItem>,
    pub upcoming_queue: Vec<QueuedTaskItem>,
    pub completed_tasks: Vec<RoadmapTask>,
    pub skipped_tasks: Vec<RoadmapTask>,
    pub primary_task: Option<QueuedTaskItem>,
    pub backlog_count: usize,
    pub total_tier_tasks: usize,
}

pub fn get_todays_task_queue(
    week: &RoadmapWeek,
    progress: Option<&RoadmapWeekProgress>,
    now_ms: i64,
) -> DailyTaskQueue {
    let load = get_effective_load(week, progress);
    let tier = get_active_tier(week, progress);
    let today_offset = today_iso_offset(now_ms);

    let completed_set: BTreeSet<&str> = progress
        .map(|p| p.completed_task_ids.iter().map(|s| s.as_str()).collect())
        .unwrap_or_default();
    let skipped_set: BTreeSet<&str> = progress
        .map(|p| p.skipped_task_ids.iter().map(|s| s.as_str()).collect())
        .unwrap_or_default();

    let tier_tasks = get_tasks_for_tier(week, tier);

    let mut completed_tasks = Vec::new();
    let mut skipped_tasks = Vec::new();
    let mut overdue_raw = Vec::new();
    let mut today_raw = Vec::new();
    let mut upcoming_raw = Vec::new();

    for task in &tier_tasks {
        if completed_set.contains(task.id.as_str()) {
            completed_tasks.push((*task).clone());
            continue;
        }
        if skipped_set.contains(task.id.as_str()) {
            skipped_tasks.push((*task).clone());
            continue;
        }
        let day_label = WEEKDAY_NAMES
            .get(task.day_offset as usize)
            .copied()
            .unwrap_or("Week");
        if task.day_offset < today_offset {
            overdue_raw.push(QueuedTaskItem {
                task: (*task).clone(),
                bucket: TaskBucket::Backlog,
                day_label,
            });
        } else if task.day_offset == today_offset {
            today_raw.push(QueuedTaskItem {
                task: (*task).clone(),
                bucket: TaskBucket::Today,
                day_label,
            });
        } else {
            upcoming_raw.push(QueuedTaskItem {
                task: (*task).clone(),
                bucket: TaskBucket::Upcoming,
                day_label,
            });
        }
    }

    // Overdue/yesterday tasks always appear BEFORE today's tasks (most recent missed day first).
    overdue_raw.sort_by(|a, b| {
        b.task
            .day_offset
            .cmp(&a.task.day_offset)
            .then_with(|| a.task.priority.cmp(&b.task.priority))
    });
    today_raw.sort_by(|a, b| a.task.priority.cmp(&b.task.priority));
    upcoming_raw.sort_by(|a, b| {
        a.task
            .day_offset
            .cmp(&b.task.day_offset)
            .then_with(|| a.task.priority.cmp(&b.task.priority))
    });

    let backlog_count = overdue_raw.len();
    let mut active_raw = overdue_raw;
    active_raw.extend(today_raw);
    let primary_task = active_raw
        .first()
        .cloned()
        .or_else(|| upcoming_raw.first().cloned());

    DailyTaskQueue {
        tier,
        load,
        target_hours: week.hours.for_tier(tier),
        active_queue: active_raw,
        upcoming_queue: upcoming_raw,
        completed_tasks,
        skipped_tasks,
        primary_task,
        backlog_count,
        total_tier_tasks: tier_tasks.len(),
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DueReviewsStatus {
    pub month_key: String,
    pub monthly_required: bool,
    pub quarterly_required: bool,
    pub pending_count: usize,
}

pub fn get_month_key_from_week(week: &RoadmapWeek) -> String {
    week.end_date.chars().take(7).collect()
}

pub fn get_due_reviews(
    week: Option<&RoadmapWeek>,
    progress: Option<&RoadmapWeekProgress>,
    daily_check_ins: &BTreeMap<String, DailyCheckIn>,
    weekly_reviews: &[WeeklyReview],
    structured_reviews: &[StructuredReview],
    now_ms: i64,
) -> DueReviewsStatus {
    let date_key = to_date_key(now_ms);
    let today_offset = today_iso_offset(now_ms);
    let daily_completed = daily_check_ins.contains_key(&date_key);

    let Some(w) = week else {
        let mut pending = 0;
        if !daily_completed {
            pending += 1;
        }
        return DueReviewsStatus {
            month_key: date_key.chars().take(7).collect(),
            monthly_required: false,
            quarterly_required: false,
            pending_count: pending,
        };
    };

    let month_key = get_month_key_from_week(w);
    let weekly_completed = weekly_reviews.iter().any(|r| r.week_key == w.week_key);
    let monthly_required = w.review_triggers.contains(&ReviewTriggerKind::Monthly);
    let monthly_completed = structured_reviews
        .iter()
        .any(|r| r.kind == "monthly" && r.period_key == month_key);
    let quarterly_required = w.review_triggers.contains(&ReviewTriggerKind::Quarterly);
    let quarterly_completed = structured_reviews
        .iter()
        .any(|r| r.kind == "quarterly" && r.period_key == w.quarter);
    let gate_required = w.gate.is_some();
    let gate_completed = progress
        .and_then(|p| p.gate_outcome.as_deref())
        .is_some();

    let mut pending_count = 0usize;
    if !daily_completed {
        pending_count += 1;
    }
    if today_offset == 6 && !weekly_completed {
        pending_count += 1;
    }
    if monthly_required && !monthly_completed {
        pending_count += 1;
    }
    if quarterly_required && !quarterly_completed {
        pending_count += 1;
    }
    if gate_required && !gate_completed {
        pending_count += 1;
    }

    DueReviewsStatus {
        month_key,
        monthly_required,
        quarterly_required,
        pending_count,
    }
}

pub fn summarize_month_finance(entries: &[FinanceEntry], month_key: &str) -> (f64, f64) {
    let mut expense = 0.0;
    let mut income = 0.0;
    for e in entries {
        if !e.date_key.starts_with(month_key) {
            continue;
        }
        if e.r#type == "expense" {
            expense += e.amount_inr.max(0.0);
        } else {
            income += e.amount_inr.max(0.0);
        }
    }
    (expense, income)
}

pub fn summarize_total_income(entries: &[FinanceEntry]) -> f64 {
    entries
        .iter()
        .filter(|e| e.r#type == "income")
        .map(|e| e.amount_inr.max(0.0))
        .sum()
}

pub fn count_month_active_days(
    daily_map: &BTreeMap<String, DaySummary>,
    now_ms: i64,
) -> (&'static str, usize) {
    let today_key = to_date_key(now_ms);
    let (cy, cm, _) = parse_date_key(&today_key).unwrap_or((2026, 12, 1));
    let prefix = format_date_key(cy, cm, 1);
    let ym_prefix = &prefix[..7];
    let label = MONTH_SHORT
        .get(cm.saturating_sub(1) as usize)
        .copied()
        .unwrap_or("Dec");
    let count = daily_map
        .iter()
        .filter(|(k, v)| k.starts_with(ym_prefix) && v.count > 0)
        .count();
    (label, count)
}

/// Formats a rupee figure using Indian digit grouping (e.g., 12,500 or 1,00,000).
pub fn format_inr(amount: f64) -> String {
    let n = amount.round().max(0.0) as i64;
    let s = n.to_string();
    let len = s.len();
    if len <= 3 {
        return s;
    }
    let last3 = &s[len - 3..];
    let rest = &s[..len - 3];
    let mut out_rev = Vec::new();
    for (i, ch) in rest.chars().rev().enumerate() {
        if i > 0 && i % 2 == 0 {
            out_rev.push(',');
        }
        out_rev.push(ch);
    }
    let prefix: String = out_rev.into_iter().rev().collect();
    format!("{prefix},{last3}")
}
