use std::collections::{BTreeMap, BTreeSet};

use gloo_storage::{LocalStorage, Storage};
use js_sys::{Array, Math};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Blob, BlobPropertyBag, HtmlAnchorElement, Url};

use crate::constants::{
    DEFAULT_FUNDS_GOAL_INR, MAX_LOCK_NOTE_CHARS, MAX_LOCK_TITLE_CHARS, MAX_METRIC_NAME_CHARS,
    MAX_METRIC_UNIT_CHARS, MAX_REVIEW_TEXT_CHARS, MAX_ROADMAP_PACK_BYTES, MAX_SHIFT_OBJECTIVE_CHARS,
    MAX_WRAP_NOTE_CHARS, SCHEMA_VERSION, STORAGE_KEY_ACTIVE_SHIFT, STORAGE_KEY_FUNDS_GOAL_INR,
    STORAGE_KEY_LOCAL_MODE, STORAGE_KEY_ROADMAP_PACK, STORAGE_KEY_SNAPSHOT,
};
use crate::date::{is_valid_date_key, now_ms};
use crate::types::{
    ActiveShift, CustomMetric, DailyCheckIn, DepartmentId, FinanceEntry, NetworkContact,
    OpportunityRecord, RoadmapPack, RoadmapWeekProgress, Shift, StructuredReview,
    StudioBackupPayload, StudioDataSnapshot, StudioSettings, WeeklyLock, WeeklyReview,
};

pub fn truncate_chars(s: &str, max_chars: usize) -> String {
    s.chars().take(max_chars).collect()
}

pub fn generate_id(prefix: &str) -> String {
    let ts = now_ms().max(0);
    let rand_part = (Math::random() * 1_679_616.0) as u32;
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

pub fn load_roadmap_pack_local() -> Option<RoadmapPack> {
    LocalStorage::get::<RoadmapPack>(STORAGE_KEY_ROADMAP_PACK)
        .ok()
        .map(sanitize_roadmap_pack)
        .filter(|p| !p.weeks.is_empty() || !p.projects.is_empty() || !p.opportunities.is_empty())
}

pub fn save_roadmap_pack_local(pack: Option<&RoadmapPack>) {
    match pack {
        Some(p) => {
            let _ = LocalStorage::set(STORAGE_KEY_ROADMAP_PACK, p);
        }
        None => {
            LocalStorage::delete(STORAGE_KEY_ROADMAP_PACK);
        }
    }
}

pub fn load_local_mode_chosen() -> bool {
    LocalStorage::get::<String>(STORAGE_KEY_LOCAL_MODE)
        .map(|v| v == "1")
        .unwrap_or(false)
}

pub fn load_funds_goal_inr() -> f64 {
    LocalStorage::get::<f64>(STORAGE_KEY_FUNDS_GOAL_INR)
        .ok()
        .filter(|v| v.is_finite() && *v > 0.0)
        .unwrap_or(DEFAULT_FUNDS_GOAL_INR)
}

pub fn save_funds_goal_inr(val: f64) {
    let clean = if val.is_finite() && val >= 100.0 {
        val.clamp(100.0, 1_000_000_000.0).round()
    } else {
        DEFAULT_FUNDS_GOAL_INR
    };
    let _ = LocalStorage::set(STORAGE_KEY_FUNDS_GOAL_INR, clean);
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

fn sanitize_string_vec(raw: Vec<String>, max_items: usize, max_chars: usize) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for item in raw {
        let trimmed = item.trim();
        if trimmed.is_empty() {
            continue;
        }
        let cleaned = truncate_chars(trimmed, max_chars);
        if seen.insert(cleaned.clone()) && out.len() < max_items {
            out.push(cleaned);
        }
    }
    out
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
    s.output_metric_id = s.output_metric_id.and_then(|id| {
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
    s.roadmap_task_id = s.roadmap_task_id.and_then(|id| {
        let trimmed = id.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(truncate_chars(trimmed, 64))
        }
    });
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
    s.roadmap_task_id = s.roadmap_task_id.and_then(|id| {
        let trimmed = id.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(truncate_chars(trimmed, 64))
        }
    });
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

pub fn sanitize_roadmap_progress(mut p: RoadmapWeekProgress) -> Option<RoadmapWeekProgress> {
    if !is_valid_date_key(&p.week_key) {
        return None;
    }
    p.completed_task_ids = sanitize_string_vec(p.completed_task_ids, 60, 64);
    p.skipped_task_ids = sanitize_string_vec(p.skipped_task_ids, 60, 64);
    p.spend_inr = if p.spend_inr.is_finite() {
        p.spend_inr.clamp(0.0, 1_000_000_000.0)
    } else {
        0.0
    };
    p.blocker = truncate_chars(p.blocker.trim(), 500);
    p.evidence_path = truncate_chars(p.evidence_path.trim(), 300);
    p.gate_outcome = p.gate_outcome.and_then(|g| match g.as_str() {
        "passed" | "failed" | "deferred" => Some(g),
        _ => None,
    });
    p.updated_at = p.updated_at.max(0);
    Some(p)
}

pub fn sanitize_daily_check_in(mut c: DailyCheckIn) -> Option<DailyCheckIn> {
    if !is_valid_date_key(&c.date_key) {
        return None;
    }
    c.top_target = truncate_chars(c.top_target.trim(), 240);
    c.reflection_note = truncate_chars(c.reflection_note.trim(), 1000);
    c.energy = match c.energy.as_str() {
        "good" | "tight" | "drained" => c.energy,
        _ => "good".to_string(),
    };
    c.updated_at = c.updated_at.max(0);
    Some(c)
}

pub fn sanitize_structured_review(mut r: StructuredReview) -> Option<StructuredReview> {
    if r.id.trim().is_empty() || r.period_key.trim().is_empty() {
        return None;
    }
    let kind = match r.kind.as_str() {
        "monthly" | "quarterly" | "gate" => r.kind,
        _ => return None,
    };
    let now = now_ms();
    let mut answers = BTreeMap::new();
    for (k, v) in r.answers {
        if answers.len() >= 25 {
            break;
        }
        answers.insert(truncate_chars(k.trim(), 64), truncate_chars(&v, 1500));
    }
    r.id = truncate_chars(r.id.trim(), 128);
    r.kind = kind;
    r.period_key = truncate_chars(r.period_key.trim(), 32);
    r.title = truncate_chars(r.title.trim(), 160);
    r.answers = answers;
    r.spend_inr = r.spend_inr.and_then(|v| {
        if v.is_finite() {
            Some(v.clamp(0.0, 1_000_000_000.0))
        } else {
            None
        }
    });
    r.outcome = truncate_chars(r.outcome.trim(), 64);
    if r.created_at <= 0 {
        r.created_at = now;
    }
    r.updated_at = r.updated_at.max(r.created_at);
    Some(r)
}

pub fn sanitize_network_contact(mut c: NetworkContact) -> Option<NetworkContact> {
    if c.id.trim().is_empty() || c.name.trim().is_empty() {
        return None;
    }
    let now = now_ms();
    c.id = truncate_chars(c.id.trim(), 128);
    c.name = truncate_chars(c.name.trim(), 120);
    c.role = truncate_chars(c.role.trim(), 120);
    c.how_known = truncate_chars(c.how_known.trim(), 160);
    if !is_valid_date_key(&c.last_contact_date) {
        c.last_contact_date.clear();
    }
    c.what_sent = truncate_chars(c.what_sent.trim(), 300);
    c.reply_status = match c.reply_status.as_str() {
        "waiting" | "replied" | "meeting" | "archived" => c.reply_status,
        _ => "waiting".to_string(),
    };
    if !is_valid_date_key(&c.next_follow_up_date) {
        c.next_follow_up_date.clear();
    }
    c.notes = truncate_chars(c.notes.trim(), 500);
    if c.created_at <= 0 {
        c.created_at = now;
    }
    c.updated_at = c.updated_at.max(c.created_at);
    Some(c)
}

pub fn sanitize_finance_entry(mut f: FinanceEntry) -> Option<FinanceEntry> {
    if f.id.trim().is_empty() || !is_valid_date_key(&f.date_key) {
        return None;
    }
    let now = now_ms();
    f.id = truncate_chars(f.id.trim(), 128);
    f.description = truncate_chars(f.description.trim(), 160);
    f.amount_inr = if f.amount_inr.is_finite() {
        f.amount_inr.clamp(0.0, 1_000_000_000.0)
    } else {
        0.0
    };
    f.r#type = if f.r#type == "income" {
        "income".to_string()
    } else {
        "expense".to_string()
    };
    if f.created_at <= 0 {
        f.created_at = now;
    }
    f.updated_at = f.updated_at.max(f.created_at);
    Some(f)
}

pub fn sanitize_opportunity_record(mut o: OpportunityRecord) -> Option<OpportunityRecord> {
    if o.id.trim().is_empty() {
        return None;
    }
    o.id = truncate_chars(o.id.trim(), 64);
    o.status = match o.status.as_str() {
        "watching" | "prepping" | "submitted" | "selected" | "skipped" => o.status,
        _ => "watching".to_string(),
    };
    o.notes = truncate_chars(o.notes.trim(), 500);
    o.updated_at = o.updated_at.max(0);
    Some(o)
}

pub fn sanitize_settings(mut s: StudioSettings) -> StudioSettings {
    s.weekly_goal_hours = if s.weekly_goal_hours.is_finite() {
        s.weekly_goal_hours.clamp(0.5, 168.0)
    } else {
        crate::constants::DEFAULT_WEEKLY_GOAL_HOURS
    };
    for id in DepartmentId::ALL {
        let val = s.department_targets.get(id);
        s.department_targets.set(id, val);
    }
    s.updated_at = s.updated_at.max(0);
    s
}

pub fn sanitize_roadmap_pack(mut pack: RoadmapPack) -> RoadmapPack {
    pack.schema_version = pack.schema_version.clamp(1, 10);
    pack.label = truncate_chars(pack.label.trim(), 120);
    pack.owner_email = truncate_chars(pack.owner_email.trim(), 200);
    pack.weeks.retain(|w| is_valid_date_key(&w.week_key));
    pack.weeks.sort_by_key(|w| w.week_number);
    pack
}

pub fn parse_roadmap_pack_json(text: &str) -> Result<RoadmapPack, String> {
    let val: serde_json::Value =
        serde_json::from_str(text).map_err(|_| "Invalid roadmap JSON file.".to_string())?;
    let pack_val = if let Some(inner) = val.get("packJson").and_then(|v| v.as_str()) {
        serde_json::from_str::<serde_json::Value>(inner)
            .map_err(|_| "Embedded packJson is invalid.".to_string())?
    } else {
        val
    };
    let parsed: RoadmapPack = serde_json::from_value(pack_val)
        .map_err(|e| format!("Roadmap file does not match expected schema: {e}"))?;
    let clean = sanitize_roadmap_pack(parsed);
    if clean.weeks.is_empty() && clean.projects.is_empty() && clean.opportunities.is_empty() {
        return Err("Roadmap pack contains no weeks or career data.".to_string());
    }
    let compact_len = serde_json::to_string(&clean)
        .map(|s| s.len())
        .unwrap_or(usize::MAX);
    if compact_len > MAX_ROADMAP_PACK_BYTES {
        return Err("Roadmap pack exceeds Firestore 900 KB limit.".to_string());
    }
    Ok(clean)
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

    let roadmap_progress = snapshot
        .roadmap_progress
        .into_values()
        .filter_map(sanitize_roadmap_progress)
        .map(|p| (p.week_key.clone(), p))
        .collect();

    let daily_check_ins = snapshot
        .daily_check_ins
        .into_values()
        .filter_map(sanitize_daily_check_in)
        .map(|c| (c.date_key.clone(), c))
        .collect();

    let mut structured_reviews: Vec<StructuredReview> = snapshot
        .structured_reviews
        .into_iter()
        .filter_map(sanitize_structured_review)
        .collect();
    structured_reviews.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));

    let mut network_contacts: Vec<NetworkContact> = snapshot
        .network_contacts
        .into_iter()
        .filter_map(sanitize_network_contact)
        .collect();
    network_contacts.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));

    let mut finance_entries: Vec<FinanceEntry> = snapshot
        .finance_entries
        .into_iter()
        .filter_map(sanitize_finance_entry)
        .collect();
    finance_entries.sort_by(|a, b| {
        b.date_key
            .cmp(&a.date_key)
            .then_with(|| b.updated_at.cmp(&a.updated_at))
    });

    let opportunity_records = snapshot
        .opportunity_records
        .into_values()
        .filter_map(sanitize_opportunity_record)
        .map(|o| (o.id.clone(), o))
        .collect();

    let completed_resource_ids = sanitize_string_vec(snapshot.completed_resource_ids, 100, 64);

    StudioDataSnapshot {
        shifts,
        weekly_locks,
        reviews,
        custom_metrics,
        active_shift: snapshot.active_shift.and_then(sanitize_active_shift),
        settings: sanitize_settings(snapshot.settings),
        roadmap_progress,
        daily_check_ins,
        structured_reviews,
        network_contacts,
        finance_entries,
        opportunity_records,
        completed_resource_ids,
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
        roadmap_progress: snapshot.roadmap_progress.clone(),
        daily_check_ins: snapshot.daily_check_ins.clone(),
        structured_reviews: snapshot.structured_reviews.clone(),
        network_contacts: snapshot.network_contacts.clone(),
        finance_entries: snapshot.finance_entries.clone(),
        opportunity_records: snapshot.opportunity_records.clone(),
        completed_resource_ids: snapshot.completed_resource_ids.clone(),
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
        if obj.get("weeks").map(|v| v.is_array()).unwrap_or(false)
            || obj.get("projects").map(|v| v.is_array()).unwrap_or(false)
        {
            return Err(
                "That looks like a Private Roadmap Pack — use \"Import Pack JSON\" at the top of Settings."
                    .to_string(),
            );
        }
        return Err("This file does not look like a Studio Clock backup.".to_string());
    }

    let exported_at = obj
        .get("exportedAt")
        .and_then(|v| v.as_i64())
        .unwrap_or_else(now_ms);
    let raw_snapshot: StudioDataSnapshot = serde_json::from_value(value)
        .map_err(|_| "Backup file has invalid field types.".to_string())?;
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
        roadmap_progress: clean.roadmap_progress,
        daily_check_ins: clean.daily_check_ins,
        structured_reviews: clean.structured_reviews,
        network_contacts: clean.network_contacts,
        finance_entries: clean.finance_entries,
        opportunity_records: clean.opportunity_records,
        completed_resource_ids: clean.completed_resource_ids,
    })
}

pub fn download_json_file(json_text: &str, filename: &str) -> Result<(), String> {
    let window = web_sys::window().ok_or_else(|| "No window object".to_string())?;
    let document = window
        .document()
        .ok_or_else(|| "No document object".to_string())?;
    let body = document
        .body()
        .ok_or_else(|| "No document body".to_string())?;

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
