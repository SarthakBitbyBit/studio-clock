use gloo_storage::{LocalStorage, Storage};
use js_sys::{Array, Math};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Blob, BlobPropertyBag, HtmlAnchorElement, Url};

use crate::constants::{
    MAX_LOCK_NOTE_CHARS, MAX_LOCK_TITLE_CHARS, MAX_METRIC_NAME_CHARS, MAX_METRIC_UNIT_CHARS,
    MAX_REVIEW_TEXT_CHARS, MAX_SHIFT_OBJECTIVE_CHARS, MAX_WRAP_NOTE_CHARS, SCHEMA_VERSION,
    STORAGE_KEY_ACTIVE_SHIFT, STORAGE_KEY_LOCAL_MODE, STORAGE_KEY_SNAPSHOT,
};
use crate::date::{is_valid_date_key, now_ms};
use crate::types::{
    ActiveShift, CustomMetric, Shift, StudioBackupPayload, StudioDataSnapshot, StudioSettings,
    WeeklyLock, WeeklyReview,
};

pub fn truncate_chars(s: &str, max_chars: usize) -> String {
    s.chars().take(max_chars).collect()
}

pub fn generate_id(prefix: &str) -> String {
    let ts = now_ms().max(0);
    let rand_part = (Math::random() * 1_679_616.0) as u32; // up to 36^4
    format!("{prefix}_{ts:x}_{rand_part:04x}")
}

pub fn load_active_shift_local() -> Option<ActiveShift> {
    LocalStorage::get::<ActiveShift>(STORAGE_KEY_ACTIVE_SHIFT)
        .ok()
        .and_then(sanitize_active_shift)
}

pub fn save_active_shift_local(shift: Option<&ActiveShift>) {
    match shift {
        Some(s) => {
            let _ = LocalStorage::set(STORAGE_KEY_ACTIVE_SHIFT, s);
        }
        None => {
            LocalStorage::delete(STORAGE_KEY_ACTIVE_SHIFT);
        }
    }
}

pub fn load_local_mode_chosen() -> bool {
    LocalStorage::get::<String>(STORAGE_KEY_LOCAL_MODE)
        .map(|v| v == "1")
        .unwrap_or(false)
}

pub fn save_local_mode_chosen(chosen: bool) {
    if chosen {
        let _ = LocalStorage::set(STORAGE_KEY_LOCAL_MODE, "1");
    } else {
        LocalStorage::delete(STORAGE_KEY_LOCAL_MODE);
    }
}

pub fn load_local_snapshot() -> StudioDataSnapshot {
    let mut snapshot = LocalStorage::get::<StudioDataSnapshot>(STORAGE_KEY_SNAPSHOT)
        .map(sanitize_snapshot)
        .unwrap_or_default();

    if let Some(mirrored) = load_active_shift_local() {
        let should_use = snapshot
            .active_shift
            .as_ref()
            .map(|cur| mirrored.updated_at >= cur.updated_at)
            .unwrap_or(true);
        if should_use {
            snapshot.active_shift = Some(mirrored);
        }
    }
    snapshot
}

pub fn save_local_snapshot(snapshot: &StudioDataSnapshot) {
    let _ = LocalStorage::set(STORAGE_KEY_SNAPSHOT, snapshot);
    save_active_shift_local(snapshot.active_shift.as_ref());
}

pub fn sanitize_shift(mut s: Shift) -> Option<Shift> {
    if s.id.trim().is_empty() || !is_valid_date_key(&s.date_key) {
        return None;
    }
    let now = now_ms();
    s.id = truncate_chars(s.id.trim(), 128);
    s.objective = truncate_chars(s.objective.trim(), MAX_SHIFT_OBJECTIVE_CHARS);
    s.wrap_note = truncate_chars(s.wrap_note.trim(), MAX_WRAP_NOTE_CHARS);
    s.started_at = s.started_at.clamp(0, 8_640_000_000_000_000);
    s.ended_at = s.ended_at.clamp(s.started_at, 8_640_000_000_000_000);
    s.duration_ms = s.duration_ms.max(0);
    s.output_metric_id = s
        .output_metric_id
        .and_then(|id| {
            let trimmed = id.trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(truncate_chars(trimmed, 128))
            }
        });
    s.output_value = s.output_value.and_then(|v| {
        if v.is_finite() {
            Some(v.clamp(-1_000_000_000_000.0, 1_000_000_000_000.0))
        } else {
            None
        }
    });
    if s.output_metric_id.is_none() || s.output_value.is_none() {
        s.output_metric_id = None;
        s.output_value = None;
    }
    if s.created_at <= 0 {
        s.created_at = now;
    }
    s.updated_at = s.updated_at.max(s.created_at);
    Some(s)
}

pub fn sanitize_active_shift(mut s: ActiveShift) -> Option<ActiveShift> {
    if s.id.trim().is_empty() {
        return None;
    }
    s.id = truncate_chars(s.id.trim(), 128);
    s.objective = truncate_chars(s.objective.trim(), MAX_SHIFT_OBJECTIVE_CHARS);
    s.started_at = s.started_at.clamp(0, 8_640_000_000_000_000);
    s.accumulated_paused_ms = s.accumulated_paused_ms.max(0);
    s.paused_at = s.paused_at.map(|p| p.clamp(0, 8_640_000_000_000_000));
    s.updated_at = s.updated_at.max(s.started_at);
    Some(s)
}

pub fn sanitize_weekly_lock(mut l: WeeklyLock) -> Option<WeeklyLock> {
    if !is_valid_date_key(&l.week_key) {
        return None;
    }
    l.title = truncate_chars(l.title.trim(), MAX_LOCK_TITLE_CHARS);
    l.note = truncate_chars(l.note.trim(), MAX_LOCK_NOTE_CHARS);
    if !l.shipped {
        l.shipped_at = None;
    }
    l.updated_at = l.updated_at.max(0);
    Some(l)
}

pub fn sanitize_review(mut r: WeeklyReview) -> Option<WeeklyReview> {
    if r.id.trim().is_empty() || !is_valid_date_key(&r.week_key) {
        return None;
    }
    let now = now_ms();
    r.id = truncate_chars(r.id.trim(), 128);
    r.shipped = truncate_chars(r.shipped.trim(), MAX_REVIEW_TEXT_CHARS);
    r.stalled = truncate_chars(r.stalled.trim(), MAX_REVIEW_TEXT_CHARS);
    r.next_friday_lock = truncate_chars(r.next_friday_lock.trim(), MAX_SHIFT_OBJECTIVE_CHARS);
    if r.created_at <= 0 {
        r.created_at = now;
    }
    r.updated_at = r.updated_at.max(r.created_at);
    Some(r)
}

pub fn sanitize_custom_metric(mut m: CustomMetric) -> Option<CustomMetric> {
    if m.id.trim().is_empty() || m.name.trim().is_empty() {
        return None;
    }
    let now = now_ms();
    m.id = truncate_chars(m.id.trim(), 128);
    m.name = truncate_chars(m.name.trim(), MAX_METRIC_NAME_CHARS);
    m.unit = truncate_chars(m.unit.trim(), MAX_METRIC_UNIT_CHARS);
    m.value = if m.value.is_finite() {
        m.value.clamp(-1_000_000_000_000.0, 1_000_000_000_000.0)
    } else {
        0.0
    };
    if m.created_at <= 0 {
        m.created_at = now;
    }
    m.updated_at = m.updated_at.max(m.created_at);
    Some(m)
}

pub fn sanitize_settings(mut s: StudioSettings) -> StudioSettings {
    s.weekly_goal_hours = if s.weekly_goal_hours.is_finite() {
        s.weekly_goal_hours.clamp(0.5, 168.0)
    } else {
        crate::constants::DEFAULT_WEEKLY_GOAL_HOURS
    };
    for id in crate::types::DepartmentId::ALL {
        let val = s.department_targets.get(id);
        s.department_targets.set(id, val);
    }
    s.updated_at = s.updated_at.max(0);
    s
}

pub fn sanitize_snapshot(snapshot: StudioDataSnapshot) -> StudioDataSnapshot {
    let mut shifts: Vec<Shift> = snapshot
        .shifts
        .into_iter()
        .filter_map(sanitize_shift)
        .collect();
    shifts.sort_by(|a, b| b.ended_at.cmp(&a.ended_at));

    let weekly_locks = snapshot
        .weekly_locks
        .into_values()
        .filter_map(sanitize_weekly_lock)
        .map(|l| (l.week_key.clone(), l))
        .collect();

    let mut reviews: Vec<WeeklyReview> = snapshot
        .reviews
        .into_iter()
        .filter_map(sanitize_review)
        .collect();
    reviews.sort_by(|a, b| {
        b.week_key
            .cmp(&a.week_key)
            .then_with(|| b.updated_at.cmp(&a.updated_at))
    });

    let mut custom_metrics: Vec<CustomMetric> = snapshot
        .custom_metrics
        .into_iter()
        .filter_map(sanitize_custom_metric)
        .collect();
    custom_metrics.sort_by(|a, b| a.created_at.cmp(&b.created_at));

    StudioDataSnapshot {
        shifts,
        weekly_locks,
        reviews,
        custom_metrics,
        active_shift: snapshot.active_shift.and_then(sanitize_active_shift),
        settings: sanitize_settings(snapshot.settings),
    }
}

pub fn build_backup_payload(snapshot: &StudioDataSnapshot) -> StudioBackupPayload {
    StudioBackupPayload {
        app: "studio-clock".to_string(),
        schema_version: SCHEMA_VERSION,
        exported_at: now_ms(),
        shifts: snapshot.shifts.clone(),
        weekly_locks: snapshot.weekly_locks.clone(),
        reviews: snapshot.reviews.clone(),
        custom_metrics: snapshot.custom_metrics.clone(),
        active_shift: snapshot.active_shift.clone(),
        settings: snapshot.settings.clone(),
    }
}

pub fn parse_backup_json(text: &str) -> Result<StudioBackupPayload, String> {
    let value: serde_json::Value =
        serde_json::from_str(text).map_err(|_| "Invalid JSON file.".to_string())?;
    let obj = value
        .as_object()
        .ok_or_else(|| "Backup file must be a JSON object.".to_string())?;

    let looks_valid = obj.get("app").and_then(|v| v.as_str()) == Some("studio-clock")
        || obj.get("shifts").map(|v| v.is_array()).unwrap_or(false)
        || obj.get("settings").map(|v| v.is_object()).unwrap_or(false)
        || obj
            .get("customMetrics")
            .map(|v| v.is_array())
            .unwrap_or(false);
    if !looks_valid {
        return Err("This file does not look like a Studio Clock backup.".to_string());
    }

    let exported_at = obj
        .get("exportedAt")
        .and_then(|v| v.as_i64())
        .unwrap_or_else(now_ms);
    let raw_snapshot: StudioDataSnapshot =
        serde_json::from_value(value).map_err(|_| "Backup file has invalid field types.".to_string())?;
    let clean = sanitize_snapshot(raw_snapshot);

    Ok(StudioBackupPayload {
        app: "studio-clock".to_string(),
        schema_version: SCHEMA_VERSION,
        exported_at,
        shifts: clean.shifts,
        weekly_locks: clean.weekly_locks,
        reviews: clean.reviews,
        custom_metrics: clean.custom_metrics,
        active_shift: clean.active_shift,
        settings: clean.settings,
    })
}

pub fn download_json_file(json_text: &str, filename: &str) -> Result<(), String> {
    let window = web_sys::window().ok_or_else(|| "No window object".to_string())?;
    let document = window.document().ok_or_else(|| "No document object".to_string())?;
    let body = document.body().ok_or_else(|| "No document body".to_string())?;

    let parts = Array::new();
    parts.push(&JsValue::from_str(json_text));
    #[allow(unused_mut)]
    let mut bag = BlobPropertyBag::new();
    bag.set_type("application/json");
    let blob = Blob::new_with_str_sequence_and_options(&parts, &bag)
        .map_err(|_| "Failed to create backup Blob.".to_string())?;
    let url = Url::create_object_url_with_blob(&blob)
        .map_err(|_| "Failed to create object URL.".to_string())?;

    let anchor: HtmlAnchorElement = document
        .create_element("a")
        .map_err(|_| "Failed to create anchor element.".to_string())?
        .unchecked_into();
    anchor.set_href(&url);
    anchor.set_download(filename);
    let _ = body.append_child(&anchor);
    anchor.click();
    let _ = body.remove_child(&anchor);
    let _ = Url::revoke_object_url(&url);
    Ok(())
}
