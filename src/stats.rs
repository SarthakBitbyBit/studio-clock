use std::collections::BTreeMap;

use crate::date::{add_days_to_date_key, get_monday_week_key, to_date_key};
use crate::types::{ActiveShift, DepartmentId, HoursCardRange, Shift, ShiftOutcome, StudioSettings};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatsRange {
    Week,
    Last7Days,
    Last30Days,
    All,
}

impl StatsRange {
    #[allow(dead_code)]
    pub fn from_hours_range(range: HoursCardRange) -> Self {
        match range {
            HoursCardRange::Week => StatsRange::Week,
            HoursCardRange::Last7Days => StatsRange::Last7Days,
            HoursCardRange::All => StatsRange::All,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            StatsRange::Week => "This week",
            StatsRange::Last7Days => "7 days",
            StatsRange::Last30Days => "30 days",
            StatsRange::All => "All time",
        }
    }
}

pub fn get_elapsed_ms(shift: &ActiveShift, current_ms: i64) -> i64 {
    let end = if shift.is_paused {
        shift.paused_at.unwrap_or(current_ms)
    } else {
        current_ms
    };
    (end - shift.started_at - shift.accumulated_paused_ms).max(0)
}

pub fn is_date_key_in_range(date_key: &str, range: StatsRange, current_ms: i64) -> bool {
    if range == StatsRange::All {
        return true;
    }
    let today_key = to_date_key(current_ms);
    match range {
        StatsRange::Week => {
            let monday = get_monday_week_key(&today_key);
            let sunday = add_days_to_date_key(&monday, 6);
            date_key >= monday.as_str() && date_key <= sunday.as_str()
        }
        StatsRange::Last7Days => {
            let start = add_days_to_date_key(&today_key, -6);
            date_key >= start.as_str() && date_key <= today_key.as_str()
        }
        StatsRange::Last30Days => {
            let start = add_days_to_date_key(&today_key, -29);
            date_key >= start.as_str() && date_key <= today_key.as_str()
        }
        StatsRange::All => true,
    }
}

pub fn filter_shifts_by_range(shifts: &[Shift], range: StatsRange, current_ms: i64) -> Vec<Shift> {
    shifts
        .iter()
        .filter(|s| is_date_key_in_range(&s.date_key, range, current_ms))
        .cloned()
        .collect()
}

pub fn sum_duration_ms(shifts: &[Shift]) -> i64 {
    shifts.iter().map(|s| s.duration_ms.max(0)).sum()
}

#[derive(Debug, Clone, PartialEq)]
pub struct DaySummary {
    pub count: usize,
    pub total_ms: i64,
    pub shifts: Vec<Shift>,
}

pub fn build_daily_shift_map(shifts: &[Shift]) -> BTreeMap<String, DaySummary> {
    let mut map: BTreeMap<String, DaySummary> = BTreeMap::new();
    for shift in shifts {
        let entry = map.entry(shift.date_key.clone()).or_insert_with(|| DaySummary {
            count: 0,
            total_ms: 0,
            shifts: Vec::new(),
        });
        entry.count += 1;
        entry.total_ms += shift.duration_ms.max(0);
        entry.shifts.push(shift.clone());
    }
    map
}

#[derive(Debug, Clone, PartialEq)]
pub struct DepartmentSplit {
    pub department_id: DepartmentId,
    pub total_ms: i64,
    pub shift_count: usize,
    pub actual_pct: f64,
    #[allow(dead_code)]
    pub target_pct: f64,
    #[allow(dead_code)]
    pub delta_pct: f64,
    #[allow(dead_code)]
    pub progress_ratio: f64,
}

pub fn compute_department_splits(
    shifts: &[Shift],
    settings: &StudioSettings,
    goal_multiplier: f64,
) -> Vec<DepartmentSplit> {
    let total_ms = sum_duration_ms(shifts);
    let effective_goal_hours = (settings.weekly_goal_hours * goal_multiplier).max(0.25);

    DepartmentId::ALL
        .iter()
        .map(|&dept_id| {
            let mut dept_ms: i64 = 0;
            let mut shift_count: usize = 0;
            for s in shifts {
                if s.department_id == dept_id {
                    dept_ms += s.duration_ms.max(0);
                    shift_count += 1;
                }
            }
            let hours = (dept_ms as f64) / 3_600_000.0;
            let actual_pct = if total_ms > 0 {
                (dept_ms as f64 / total_ms as f64) * 100.0
            } else {
                0.0
            };
            let target_pct = settings.department_targets.get(dept_id);
            let target_hours = (effective_goal_hours * target_pct) / 100.0;
            let progress_ratio = if target_hours > 0.0 {
                (hours / target_hours).clamp(0.0, 1.0)
            } else if hours > 0.0 {
                1.0
            } else {
                0.0
            };

            DepartmentSplit {
                department_id: dept_id,
                total_ms: dept_ms,
                shift_count,
                actual_pct,
                target_pct,
                delta_pct: actual_pct - target_pct,
                progress_ratio,
            }
        })
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OutcomeSummary {
    pub yes: usize,
    pub partial: usize,
    pub no: usize,
    pub completion_rate: f64,
}

pub fn compute_outcome_summary(shifts: &[Shift]) -> OutcomeSummary {
    let mut yes = 0usize;
    let mut partial = 0usize;
    let mut no = 0usize;
    for s in shifts {
        match s.outcome {
            ShiftOutcome::Yes => yes += 1,
            ShiftOutcome::Partial => partial += 1,
            ShiftOutcome::No => no += 1,
        }
    }
    let total = shifts.len();
    let completion_rate = if total > 0 {
        ((yes as f64 + partial as f64 * 0.5) / total as f64) * 100.0
    } else {
        0.0
    };
    OutcomeSummary {
        yes,
        partial,
        no,
        completion_rate,
    }
}

pub fn get_latest_shift_timestamp(shifts: &[Shift]) -> Option<i64> {
    shifts.iter().map(|s| s.ended_at).max().filter(|&t| t > 0)
}
