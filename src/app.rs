use std::collections::{BTreeMap, BTreeSet};
use gloo_timers::callback::Interval;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;
use web_sys::Event;
use yew::prelude::*;

use crate::components::active_shift_banner::ActiveShiftBanner;
use crate::components::auth_gate::AuthGate;
use crate::components::clock_in_modal::ClockInModal;
use crate::components::custom_metric_modal::{CustomMetricModal, SaveMetricPayload};
use crate::components::dept_target_modal::DeptTargetModal;
use crate::components::friday_lock_modal::FridayLockModal;
use crate::components::hours_card_modal::HoursCardModal;
use crate::components::nav_shell::NavShell;
use crate::components::settings_modal::SettingsModal;
use crate::components::shift_edit_modal::ShiftEditModal;
use crate::components::wrap_up_modal::{ClockOutPayload, WrapUpModal};
use crate::date::{get_monday_week_key_from_ms, get_next_week_key, now_ms, to_date_key};
use crate::firebase::{self, BatchOp, FirebaseCallbacks};
use crate::icons;
use crate::roadmap_engine::{
    find_week_for_task, get_current_roadmap_week, get_default_tier_for_load, get_due_reviews,
};
use crate::storage::{
    build_backup_payload, download_json_file, generate_id, load_local_mode_chosen,
    load_local_snapshot, load_roadmap_pack_local, parse_roadmap_pack_json, sanitize_active_shift,
    sanitize_custom_metric, sanitize_daily_check_in, sanitize_finance_entry,
    sanitize_network_contact, sanitize_opportunity_record, sanitize_review,
    sanitize_roadmap_pack, sanitize_roadmap_progress, sanitize_settings, sanitize_shift,
    sanitize_structured_review, sanitize_weekly_lock, save_active_shift_local,
    save_local_mode_chosen, save_local_snapshot, save_roadmap_pack_local, truncate_chars,
};
use crate::types::{
    ActiveShift, AuthEvent, AuthUser, CapacityTier, CareerResourcesDoc, CustomMetric,
    DailyCheckIn, DepartmentId, DepartmentTargets, FinanceEntry, HoursCardRange, HubSection,
    NetworkContact, OpportunityRecord, RoadmapPack, RoadmapWeekProgress, Shift, ShiftOutcome,
    StoredRoadmapPackDoc, StructuredReview, StudioBackupPayload, StudioDataSnapshot,
    StudioSettings, SyncStatus, TabId, WeekLoadType, WeeklyLock, WeeklyReview,
};
use crate::views::calendar::CalendarView;
use crate::views::career_hub::CareerHubView;
use crate::views::dashboard::DashboardView;
use crate::views::review::{ReviewView, SaveReviewPayload, SaveStructuredReviewPayload};
use crate::views::roadmap::RoadmapView;
use crate::views::stats::StatsView;

fn default_week_progress(
    pack: Option<&RoadmapPack>,
    week_key: &str,
    ts: i64,
) -> RoadmapWeekProgress {
    let selected_tier = pack
        .and_then(|p| p.weeks.iter().find(|w| w.week_key == week_key))
        .map(|w| get_default_tier_for_load(w.load))
        .unwrap_or(CapacityTier::Standard);
    RoadmapWeekProgress {
        week_key: week_key.to_string(),
        selected_tier,
        load_override: None,
        completed_task_ids: Vec::new(),
        skipped_task_ids: Vec::new(),
        collapsed_to_fallback: false,
        spend_inr: 0.0,
        blocker: String::new(),
        evidence_path: String::new(),
        gate_outcome: None,
        updated_at: ts,
    }
}

fn count_local_drafts(local: &StudioDataSnapshot) -> usize {
    local.shifts.len()
        + local.reviews.len()
        + local.custom_metrics.len()
        + local.roadmap_progress.len()
        + local.daily_check_ins.len()
        + local.structured_reviews.len()
        + local.network_contacts.len()
        + local.finance_entries.len()
        + local.opportunity_records.len()
        + usize::from(!local.completed_resource_ids.is_empty())
}

fn apply_import(
    base: &StudioDataSnapshot,
    payload: &StudioBackupPayload,
    replace_all: bool,
) -> StudioDataSnapshot {
    let mut shifts_map: BTreeMap<String, Shift> = BTreeMap::new();
    if !replace_all {
        for s in &base.shifts {
            shifts_map.insert(s.id.clone(), s.clone());
        }
    }
    for s in &payload.shifts {
        shifts_map.insert(s.id.clone(), s.clone());
    }
    let mut shifts: Vec<Shift> = shifts_map.into_values().collect();
    shifts.sort_by(|a, b| b.ended_at.cmp(&a.ended_at));

    let mut weekly_locks: BTreeMap<String, WeeklyLock> = if replace_all {
        BTreeMap::new()
    } else {
        base.weekly_locks.clone()
    };
    for (k, v) in &payload.weekly_locks {
        weekly_locks.insert(k.clone(), v.clone());
    }

    let mut reviews_map: BTreeMap<String, WeeklyReview> = BTreeMap::new();
    if !replace_all {
        for r in &base.reviews {
            reviews_map.insert(r.id.clone(), r.clone());
        }
    }
    for r in &payload.reviews {
        reviews_map.insert(r.id.clone(), r.clone());
    }
    let mut reviews: Vec<WeeklyReview> = reviews_map.into_values().collect();
    reviews.sort_by(|a, b| {
        b.week_key
            .cmp(&a.week_key)
            .then_with(|| b.updated_at.cmp(&a.updated_at))
    });

    let mut metrics_map: BTreeMap<String, CustomMetric> = BTreeMap::new();
    if !replace_all {
        for m in &base.custom_metrics {
            metrics_map.insert(m.id.clone(), m.clone());
        }
    }
    for m in &payload.custom_metrics {
        metrics_map.insert(m.id.clone(), m.clone());
    }
    let mut custom_metrics: Vec<CustomMetric> = metrics_map.into_values().collect();
    custom_metrics.sort_by(|a, b| a.created_at.cmp(&b.created_at));

    let mut roadmap_progress: BTreeMap<String, RoadmapWeekProgress> = if replace_all {
        BTreeMap::new()
    } else {
        base.roadmap_progress.clone()
    };
    for (k, v) in &payload.roadmap_progress {
        roadmap_progress.insert(k.clone(), v.clone());
    }

    let mut daily_check_ins: BTreeMap<String, DailyCheckIn> = if replace_all {
        BTreeMap::new()
    } else {
        base.daily_check_ins.clone()
    };
    for (k, v) in &payload.daily_check_ins {
        daily_check_ins.insert(k.clone(), v.clone());
    }

    let mut sr_map: BTreeMap<String, StructuredReview> = BTreeMap::new();
    if !replace_all {
        for r in &base.structured_reviews {
            sr_map.insert(r.id.clone(), r.clone());
        }
    }
    for r in &payload.structured_reviews {
        sr_map.insert(r.id.clone(), r.clone());
    }
    let mut structured_reviews: Vec<StructuredReview> = sr_map.into_values().collect();
    structured_reviews.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));

    let mut contacts_map: BTreeMap<String, NetworkContact> = BTreeMap::new();
    if !replace_all {
        for c in &base.network_contacts {
            contacts_map.insert(c.id.clone(), c.clone());
        }
    }
    for c in &payload.network_contacts {
        contacts_map.insert(c.id.clone(), c.clone());
    }
    let mut network_contacts: Vec<NetworkContact> = contacts_map.into_values().collect();
    network_contacts.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));

    let mut finance_map: BTreeMap<String, FinanceEntry> = BTreeMap::new();
    if !replace_all {
        for f in &base.finance_entries {
            finance_map.insert(f.id.clone(), f.clone());
        }
    }
    for f in &payload.finance_entries {
        finance_map.insert(f.id.clone(), f.clone());
    }
    let mut finance_entries: Vec<FinanceEntry> = finance_map.into_values().collect();
    finance_entries.sort_by(|a, b| {
        b.date_key
            .cmp(&a.date_key)
            .then_with(|| b.updated_at.cmp(&a.updated_at))
    });

    let mut opportunity_records: BTreeMap<String, OpportunityRecord> = if replace_all {
        BTreeMap::new()
    } else {
        base.opportunity_records.clone()
    };
    for (k, v) in &payload.opportunity_records {
        opportunity_records.insert(k.clone(), v.clone());
    }

    let mut res_set: BTreeSet<String> = BTreeSet::new();
    if !replace_all {
        for id in &base.completed_resource_ids {
            res_set.insert(id.clone());
        }
    }
    for id in &payload.completed_resource_ids {
        res_set.insert(id.clone());
    }
    let completed_resource_ids: Vec<String> = res_set.into_iter().take(100).collect();

    let settings = if replace_all || payload.settings.updated_at >= base.settings.updated_at {
        payload.settings.clone()
    } else {
        base.settings.clone()
    };

    let active_shift = if replace_all {
        payload.active_shift.clone()
    } else {
        base.active_shift
            .clone()
            .or_else(|| payload.active_shift.clone())
    };

    StudioDataSnapshot {
        shifts,
        weekly_locks,
        reviews,
        custom_metrics,
        active_shift,
        settings,
        roadmap_progress,
        daily_check_ins,
        structured_reviews,
        network_contacts,
        finance_entries,
        opportunity_records,
        completed_resource_ids,
    }
}

fn build_import_ops(
    uid: &str,
    old: &StudioDataSnapshot,
    merged: &StudioDataSnapshot,
    replace_all: bool,
) -> Vec<BatchOp> {
    let mut ops = Vec::new();
    if replace_all {
        for s in &old.shifts {
            if !merged.shifts.iter().any(|n| n.id == s.id) {
                ops.push(BatchOp::delete(&["users", uid, "shifts", &s.id]));
            }
        }
        for wk in old.weekly_locks.keys() {
            if !merged.weekly_locks.contains_key(wk) {
                ops.push(BatchOp::delete(&["users", uid, "weeklyLocks", wk]));
            }
        }
        for r in &old.reviews {
            if !merged.reviews.iter().any(|n| n.id == r.id) {
                ops.push(BatchOp::delete(&["users", uid, "reviews", &r.id]));
            }
        }
        for m in &old.custom_metrics {
            if !merged.custom_metrics.iter().any(|n| n.id == m.id) {
                ops.push(BatchOp::delete(&["users", uid, "customMetrics", &m.id]));
            }
        }
        for wk in old.roadmap_progress.keys() {
            if !merged.roadmap_progress.contains_key(wk) {
                ops.push(BatchOp::delete(&["users", uid, "roadmapProgress", wk]));
            }
        }
        for dk in old.daily_check_ins.keys() {
            if !merged.daily_check_ins.contains_key(dk) {
                ops.push(BatchOp::delete(&["users", uid, "dailyCheckIns", dk]));
            }
        }
        for r in &old.structured_reviews {
            if !merged.structured_reviews.iter().any(|n| n.id == r.id) {
                ops.push(BatchOp::delete(&["users", uid, "structuredReviews", &r.id]));
            }
        }
        for c in &old.network_contacts {
            if !merged.network_contacts.iter().any(|n| n.id == c.id) {
                ops.push(BatchOp::delete(&["users", uid, "networkContacts", &c.id]));
            }
        }
        for f in &old.finance_entries {
            if !merged.finance_entries.iter().any(|n| n.id == f.id) {
                ops.push(BatchOp::delete(&["users", uid, "financeEntries", &f.id]));
            }
        }
        for id in old.opportunity_records.keys() {
            if !merged.opportunity_records.contains_key(id) {
                ops.push(BatchOp::delete(&["users", uid, "opportunityRecords", id]));
            }
        }
    }

    for s in &merged.shifts {
        if let Ok(op) = BatchOp::set(&["users", uid, "shifts", &s.id], s) {
            ops.push(op);
        }
    }
    for lock in merged.weekly_locks.values() {
        if let Ok(op) = BatchOp::set(&["users", uid, "weeklyLocks", &lock.week_key], lock) {
            ops.push(op);
        }
    }
    for r in &merged.reviews {
        if let Ok(op) = BatchOp::set(&["users", uid, "reviews", &r.id], r) {
            ops.push(op);
        }
    }
    for m in &merged.custom_metrics {
        if let Ok(op) = BatchOp::set(&["users", uid, "customMetrics", &m.id], m) {
            ops.push(op);
        }
    }
    for wp in merged.roadmap_progress.values() {
        if let Ok(op) = BatchOp::set(&["users", uid, "roadmapProgress", &wp.week_key], wp) {
            ops.push(op);
        }
    }
    for ci in merged.daily_check_ins.values() {
        if let Ok(op) = BatchOp::set(&["users", uid, "dailyCheckIns", &ci.date_key], ci) {
            ops.push(op);
        }
    }
    for sr in &merged.structured_reviews {
        if let Ok(op) = BatchOp::set(&["users", uid, "structuredReviews", &sr.id], sr) {
            ops.push(op);
        }
    }
    for c in &merged.network_contacts {
        if let Ok(op) = BatchOp::set(&["users", uid, "networkContacts", &c.id], c) {
            ops.push(op);
        }
    }
    for f in &merged.finance_entries {
        if let Ok(op) = BatchOp::set(&["users", uid, "financeEntries", &f.id], f) {
            ops.push(op);
        }
    }
    for opp in merged.opportunity_records.values() {
        if let Ok(op) = BatchOp::set(&["users", uid, "opportunityRecords", &opp.id], opp) {
            ops.push(op);
        }
    }
    let res_doc = CareerResourcesDoc {
        completed_resource_ids: merged.completed_resource_ids.clone(),
        updated_at: now_ms(),
    };
    if replace_all || !merged.completed_resource_ids.is_empty() {
        if let Ok(op) = BatchOp::set(&["users", uid, "careerState", "resources"], &res_doc) {
            ops.push(op);
        }
    }
    if let Ok(op) = BatchOp::set(&["users", uid, "settings", "preferences"], &merged.settings) {
        ops.push(op);
    }
    if let Some(ref active) = merged.active_shift {
        if let Ok(op) = BatchOp::set(&["users", uid, "activeShift", "current"], active) {
            ops.push(op);
        }
    } else if replace_all {
        ops.push(BatchOp::delete(&["users", uid, "activeShift", "current"]));
    }
    ops
}

fn load_initial_roadmap_pack(firebase_configured: bool) -> Option<RoadmapPack> {
    if !firebase_configured || load_local_mode_chosen() {
        load_roadmap_pack_local()
    } else {
        None
    }
}

#[function_component(App)]
pub fn app() -> Html {
    let firebase_configured = *use_memo((), |_| firebase::is_configured());

    let data = use_state(load_local_snapshot);
    let data_ref = use_mut_ref(load_local_snapshot);

    // Only hydrate local roadmap pack cache immediately when offline/local mode is active.
    // Signed-in accounts load exclusively from users/{uid}/careerState/roadmapPack.
    let roadmap_pack = use_state(|| load_initial_roadmap_pack(firebase_configured));
    let roadmap_pack_ref = use_mut_ref(|| load_initial_roadmap_pack(firebase_configured));

    let user = use_state(|| None::<AuthUser>);
    let user_ref = use_mut_ref(|| None::<AuthUser>);

    let auth_ready = use_state(|| !firebase_configured);
    let local_mode = use_state(|| {
        if firebase_configured {
            load_local_mode_chosen()
        } else {
            true
        }
    });
    let auth_error = use_state(|| None::<String>);
    let pack_sync_error = use_state(|| None::<String>);
    let is_online = use_state(firebase::is_online);
    let has_pending_writes = use_state(|| false);
    let local_draft_count = use_state(|| 0usize);
    let current_ms = use_state(now_ms);

    // Navigation & modals
    let active_tab = use_state(|| TabId::Dashboard);
    let hub_section = use_state(|| HubSection::Projects);
    let calendar_jump_date = use_state(|| None::<String>);

    let clock_in_open = use_state(|| false);
    let clock_in_dept = use_state(|| DepartmentId::WritersRoom);
    let wrap_up_open = use_state(|| false);
    let settings_open = use_state(|| false);
    let friday_lock_open = use_state(|| false);
    let hours_modal_open = use_state(|| false);
    let editing_dept_target = use_state(|| None::<DepartmentId>);
    let metric_modal_open = use_state(|| false);
    let editing_metric = use_state(|| None::<CustomMetric>);
    let shift_modal_open = use_state(|| false);
    let editing_shift = use_state(|| None::<Shift>);
    let manual_shift_date = use_state(|| None::<String>);

    // Track browser online / offline status
    {
        let is_online = is_online.clone();
        use_effect_with((), move |_| {
            let mut listeners: Option<(
                web_sys::Window,
                Closure<dyn FnMut(Event)>,
                Closure<dyn FnMut(Event)>,
            )> = None;
            if let Some(win) = web_sys::window() {
                let on_state = is_online.clone();
                let on_cb = Closure::<dyn FnMut(Event)>::wrap(Box::new(move |_| {
                    on_state.set(true);
                }));
                let off_state = is_online.clone();
                let off_cb = Closure::<dyn FnMut(Event)>::wrap(Box::new(move |_| {
                    off_state.set(false);
                }));
                let _ = win.add_event_listener_with_callback(
                    "online",
                    on_cb.as_ref().unchecked_ref(),
                );
                let _ = win.add_event_listener_with_callback(
                    "offline",
                    off_cb.as_ref().unchecked_ref(),
                );
                listeners = Some((win, on_cb, off_cb));
            }
            move || {
                if let Some((win, on_cb, off_cb)) = listeners {
                    let _ = win.remove_event_listener_with_callback(
                        "online",
                        on_cb.as_ref().unchecked_ref(),
                    );
                    let _ = win.remove_event_listener_with_callback(
                        "offline",
                        off_cb.as_ref().unchecked_ref(),
                    );
                }
            }
        });
    }

    // Live clock ticker (250ms while running shift, 30s when idle)
    let has_running_shift = data
        .active_shift
        .as_ref()
        .map(|s| !s.is_paused)
        .unwrap_or(false);
    {
        let current_ms = current_ms.clone();
        use_effect_with(has_running_shift, move |running| {
            current_ms.set(now_ms());
            let interval_ms = if *running { 250 } else { 30_000 };
            let tick = Interval::new(interval_ms, move || {
                current_ms.set(now_ms());
            });
            move || drop(tick)
        });
    }

    // Connect Firebase bridge once on mount when configured
    {
        let data = data.clone();
        let data_ref = data_ref.clone();
        let roadmap_pack = roadmap_pack.clone();
        let roadmap_pack_ref = roadmap_pack_ref.clone();
        let user = user.clone();
        let user_ref = user_ref.clone();
        let auth_ready = auth_ready.clone();
        let auth_error = auth_error.clone();
        let has_pending_writes = has_pending_writes.clone();
        let local_draft_count = local_draft_count.clone();

        use_effect_with(firebase_configured, move |configured| {
            let mut session = None;
            if *configured {
                let d_auth_user = user.clone();
                let d_auth_user_ref = user_ref.clone();
                let d_auth_ready = auth_ready.clone();
                let d_auth_err = auth_error.clone();
                let d_draft = local_draft_count.clone();
                let d_pending_clear = has_pending_writes.clone();
                let d_auth_pack = roadmap_pack.clone();
                let dr_auth_pack = roadmap_pack_ref.clone();

                let d_shifts = data.clone();
                let dr_shifts = data_ref.clone();

                let d_locks = data.clone();
                let dr_locks = data_ref.clone();

                let d_reviews = data.clone();
                let dr_reviews = data_ref.clone();

                let d_metrics = data.clone();
                let dr_metrics = data_ref.clone();

                let d_rp = data.clone();
                let dr_rp = data_ref.clone();

                let d_daily = data.clone();
                let dr_daily = data_ref.clone();

                let d_sr = data.clone();
                let dr_sr = data_ref.clone();

                let d_contacts = data.clone();
                let dr_contacts = data_ref.clone();

                let d_finance = data.clone();
                let dr_finance = data_ref.clone();

                let d_opps = data.clone();
                let dr_opps = data_ref.clone();

                let d_res = data.clone();
                let dr_res = data_ref.clone();

                let d_pack = roadmap_pack.clone();
                let dr_pack = roadmap_pack_ref.clone();
                let u_pack_ref = user_ref.clone();

                let d_active = data.clone();
                let dr_active = data_ref.clone();

                let d_settings = data.clone();
                let dr_settings = data_ref.clone();

                let d_pending = has_pending_writes.clone();

                let cbs = FirebaseCallbacks {
                    on_auth: Box::new(move |json| {
                        if let Ok(evt) = serde_json::from_str::<AuthEvent>(&json) {
                            let prev_uid =
                                d_auth_user_ref.borrow().as_ref().map(|u| u.uid.clone());
                            let next_uid = evt.user.as_ref().map(|u| u.uid.clone());
                            if prev_uid != next_uid && (prev_uid.is_some() || next_uid.is_some()) {
                                // Clear any cached pack from a prior user session before loading next account.
                                *dr_auth_pack.borrow_mut() = None;
                                d_auth_pack.set(None);
                                save_roadmap_pack_local(None);
                            }

                            *d_auth_user_ref.borrow_mut() = evt.user.clone();
                            let signed_in = evt.user.is_some();
                            d_auth_user.set(evt.user);
                            d_auth_ready.set(evt.ready);
                            if signed_in {
                                d_auth_err.set(None);
                                let local = load_local_snapshot();
                                d_draft.set(count_local_drafts(&local));
                            } else {
                                d_pending_clear.set(false);
                                d_draft.set(0);
                            }
                        } else {
                            d_auth_ready.set(true);
                        }
                    }),
                    on_shifts: Box::new(move |json| {
                        if let Ok(raw) = serde_json::from_str::<Vec<Shift>>(&json) {
                            let mut list: Vec<Shift> =
                                raw.into_iter().filter_map(sanitize_shift).collect();
                            list.sort_by(|a, b| b.ended_at.cmp(&a.ended_at));
                            let mut next = dr_shifts.borrow().clone();
                            next.shifts = list;
                            *dr_shifts.borrow_mut() = next.clone();
                            d_shifts.set(next);
                        }
                    }),
                    on_weekly_locks: Box::new(move |json| {
                        if let Ok(raw) = serde_json::from_str::<Vec<WeeklyLock>>(&json) {
                            let mut map = BTreeMap::new();
                            for item in raw.into_iter().filter_map(sanitize_weekly_lock) {
                                map.insert(item.week_key.clone(), item);
                            }
                            let mut next = dr_locks.borrow().clone();
                            next.weekly_locks = map;
                            *dr_locks.borrow_mut() = next.clone();
                            d_locks.set(next);
                        }
                    }),
                    on_reviews: Box::new(move |json| {
                        if let Ok(raw) = serde_json::from_str::<Vec<WeeklyReview>>(&json) {
                            let mut list: Vec<WeeklyReview> =
                                raw.into_iter().filter_map(sanitize_review).collect();
                            list.sort_by(|a, b| {
                                b.week_key
                                    .cmp(&a.week_key)
                                    .then_with(|| b.updated_at.cmp(&a.updated_at))
                            });
                            let mut next = dr_reviews.borrow().clone();
                            next.reviews = list;
                            *dr_reviews.borrow_mut() = next.clone();
                            d_reviews.set(next);
                        }
                    }),
                    on_custom_metrics: Box::new(move |json| {
                        if let Ok(raw) = serde_json::from_str::<Vec<CustomMetric>>(&json) {
                            let mut list: Vec<CustomMetric> =
                                raw.into_iter().filter_map(sanitize_custom_metric).collect();
                            list.sort_by(|a, b| a.created_at.cmp(&b.created_at));
                            let mut next = dr_metrics.borrow().clone();
                            next.custom_metrics = list;
                            *dr_metrics.borrow_mut() = next.clone();
                            d_metrics.set(next);
                        }
                    }),
                    on_roadmap_progress: Box::new(move |json| {
                        if let Ok(raw) = serde_json::from_str::<Vec<RoadmapWeekProgress>>(&json) {
                            let mut map = BTreeMap::new();
                            for item in raw.into_iter().filter_map(sanitize_roadmap_progress) {
                                map.insert(item.week_key.clone(), item);
                            }
                            let mut next = dr_rp.borrow().clone();
                            next.roadmap_progress = map;
                            *dr_rp.borrow_mut() = next.clone();
                            d_rp.set(next);
                        }
                    }),
                    on_daily_check_ins: Box::new(move |json| {
                        if let Ok(raw) = serde_json::from_str::<Vec<DailyCheckIn>>(&json) {
                            let mut map = BTreeMap::new();
                            for item in raw.into_iter().filter_map(sanitize_daily_check_in) {
                                map.insert(item.date_key.clone(), item);
                            }
                            let mut next = dr_daily.borrow().clone();
                            next.daily_check_ins = map;
                            *dr_daily.borrow_mut() = next.clone();
                            d_daily.set(next);
                        }
                    }),
                    on_structured_reviews: Box::new(move |json| {
                        if let Ok(raw) = serde_json::from_str::<Vec<StructuredReview>>(&json) {
                            let mut list: Vec<StructuredReview> = raw
                                .into_iter()
                                .filter_map(sanitize_structured_review)
                                .collect();
                            list.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
                            let mut next = dr_sr.borrow().clone();
                            next.structured_reviews = list;
                            *dr_sr.borrow_mut() = next.clone();
                            d_sr.set(next);
                        }
                    }),
                    on_network_contacts: Box::new(move |json| {
                        if let Ok(raw) = serde_json::from_str::<Vec<NetworkContact>>(&json) {
                            let mut list: Vec<NetworkContact> = raw
                                .into_iter()
                                .filter_map(sanitize_network_contact)
                                .collect();
                            list.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
                            let mut next = dr_contacts.borrow().clone();
                            next.network_contacts = list;
                            *dr_contacts.borrow_mut() = next.clone();
                            d_contacts.set(next);
                        }
                    }),
                    on_finance_entries: Box::new(move |json| {
                        if let Ok(raw) = serde_json::from_str::<Vec<FinanceEntry>>(&json) {
                            let mut list: Vec<FinanceEntry> =
                                raw.into_iter().filter_map(sanitize_finance_entry).collect();
                            list.sort_by(|a, b| {
                                b.date_key
                                    .cmp(&a.date_key)
                                    .then_with(|| b.updated_at.cmp(&a.updated_at))
                            });
                            let mut next = dr_finance.borrow().clone();
                            next.finance_entries = list;
                            *dr_finance.borrow_mut() = next.clone();
                            d_finance.set(next);
                        }
                    }),
                    on_opportunity_records: Box::new(move |json| {
                        if let Ok(raw) = serde_json::from_str::<Vec<OpportunityRecord>>(&json) {
                            let mut map = BTreeMap::new();
                            for item in raw.into_iter().filter_map(sanitize_opportunity_record) {
                                map.insert(item.id.clone(), item);
                            }
                            let mut next = dr_opps.borrow().clone();
                            next.opportunity_records = map;
                            *dr_opps.borrow_mut() = next.clone();
                            d_opps.set(next);
                        }
                    }),
                    on_career_resources: Box::new(move |json| {
                        let ids = serde_json::from_str::<Option<CareerResourcesDoc>>(&json)
                            .ok()
                            .flatten()
                            .map(|doc| doc.completed_resource_ids)
                            .unwrap_or_default();
                        let mut seen = BTreeSet::new();
                        let clean: Vec<String> = ids
                            .into_iter()
                            .map(|s| truncate_chars(s.trim(), 64))
                            .filter(|s| !s.is_empty() && seen.insert(s.clone()))
                            .take(100)
                            .collect();
                        let mut next = dr_res.borrow().clone();
                        next.completed_resource_ids = clean;
                        *dr_res.borrow_mut() = next.clone();
                        d_res.set(next);
                    }),
                    on_roadmap_pack: Box::new(move |json| {
                        let current_uid = u_pack_ref.borrow().as_ref().map(|u| u.uid.clone());
                        let parsed_doc =
                            serde_json::from_str::<Option<StoredRoadmapPackDoc>>(&json)
                                .ok()
                                .flatten();
                        let next_pack = parsed_doc.and_then(|doc| {
                            if let Some(ref uid) = current_uid {
                                if doc.owner_uid != *uid {
                                    return None;
                                }
                            } else {
                                return None;
                            }
                            parse_roadmap_pack_json(&doc.pack_json).ok()
                        });
                        save_roadmap_pack_local(next_pack.as_ref());
                        *dr_pack.borrow_mut() = next_pack.clone();
                        d_pack.set(next_pack);
                    }),
                    on_active_shift: Box::new(move |json| {
                        let parsed: Option<ActiveShift> = serde_json::from_str(&json)
                            .ok()
                            .flatten()
                            .and_then(sanitize_active_shift);
                        save_active_shift_local(parsed.as_ref());
                        let mut next = dr_active.borrow().clone();
                        next.active_shift = parsed;
                        *dr_active.borrow_mut() = next.clone();
                        d_active.set(next);
                    }),
                    on_settings: Box::new(move |json| {
                        let parsed = serde_json::from_str::<Option<StudioSettings>>(&json)
                            .ok()
                            .flatten()
                            .map(sanitize_settings)
                            .unwrap_or_default();
                        let mut next = dr_settings.borrow().clone();
                        next.settings = parsed;
                        *dr_settings.borrow_mut() = next.clone();
                        d_settings.set(next);
                    }),
                    on_pending: Box::new(move |pending| {
                        d_pending.set(pending);
                    }),
                };

                match firebase::connect(cbs) {
                    Ok(s) => session = Some(s),
                    Err(err) => {
                        auth_error.set(Some(err));
                        auth_ready.set(true);
                    }
                }
            }

            move || drop(session)
        });
    }

    // Helper: update Yew state + ref + localStorage mirror
    let commit_local = {
        let data = data.clone();
        let data_ref = data_ref.clone();
        let user_ref = user_ref.clone();
        move |next: StudioDataSnapshot| {
            if user_ref.borrow().is_none() {
                save_local_snapshot(&next);
            } else {
                save_active_shift_local(next.active_shift.as_ref());
            }
            *data_ref.borrow_mut() = next.clone();
            data.set(next);
        }
    };

    // Auth actions
    let on_sign_in = {
        let auth_error = auth_error.clone();
        let local_mode = local_mode.clone();
        Callback::from(move |_: ()| {
            let auth_error = auth_error.clone();
            let local_mode = local_mode.clone();
            spawn_local(async move {
                auth_error.set(None);
                match firebase::sign_in().await {
                    Ok(()) => {
                        local_mode.set(false);
                        save_local_mode_chosen(false);
                    }
                    Err(err) => auth_error.set(Some(err)),
                }
            });
        })
    };

    let on_continue_locally = {
        let local_mode = local_mode.clone();
        Callback::from(move |_: ()| {
            local_mode.set(true);
            save_local_mode_chosen(true);
        })
    };

    let on_sign_out = {
        let user = user.clone();
        let user_ref = user_ref.clone();
        let roadmap_pack = roadmap_pack.clone();
        let roadmap_pack_ref = roadmap_pack_ref.clone();
        let local_mode = local_mode.clone();
        let data = data.clone();
        let data_ref = data_ref.clone();
        Callback::from(move |_: ()| {
            let user = user.clone();
            let user_ref = user_ref.clone();
            let roadmap_pack = roadmap_pack.clone();
            let roadmap_pack_ref = roadmap_pack_ref.clone();
            let local_mode = local_mode.clone();
            let data = data.clone();
            let data_ref = data_ref.clone();
            spawn_local(async move {
                let _ = firebase::sign_out().await;
                *user_ref.borrow_mut() = None;
                user.set(None);
                // Always clear private roadmap pack from memory & local cache on Sign Out.
                *roadmap_pack_ref.borrow_mut() = None;
                roadmap_pack.set(None);
                save_roadmap_pack_local(None);
                local_mode.set(true);
                save_local_mode_chosen(true);
                let local = load_local_snapshot();
                *data_ref.borrow_mut() = local.clone();
                data.set(local);
            });
        })
    };

    // Private Roadmap Pack actions
    let on_import_roadmap_pack = {
        let roadmap_pack = roadmap_pack.clone();
        let roadmap_pack_ref = roadmap_pack_ref.clone();
        let user_ref = user_ref.clone();
        let pack_sync_error = pack_sync_error.clone();
        Callback::from(move |raw_pack: RoadmapPack| {
            let mut clean = sanitize_roadmap_pack(raw_pack);
            let current_user = user_ref.borrow().clone();
            if let Some(ref u) = current_user {
                if clean.owner_email.is_empty() && !u.email.is_empty() {
                    clean.owner_email = truncate_chars(&u.email, 200);
                }
            }
            pack_sync_error.set(None);
            save_roadmap_pack_local(Some(&clean));
            *roadmap_pack_ref.borrow_mut() = Some(clean.clone());
            roadmap_pack.set(Some(clean.clone()));

            if let Some(u) = current_user {
                if let Ok(pack_json) = serde_json::to_string(&clean) {
                    let doc = StoredRoadmapPackDoc {
                        schema_version: 1,
                        owner_uid: u.uid.clone(),
                        owner_email: truncate_chars(&u.email, 200),
                        pack_json,
                        week_count: clean.weeks.len().min(200) as u32,
                        updated_at: now_ms(),
                    };
                    let uid = u.uid;
                    let pack_sync_error = pack_sync_error.clone();
                    spawn_local(async move {
                        match firebase::set_doc(
                            &["users", &uid, "careerState", "roadmapPack"],
                            &doc,
                        )
                        .await
                        {
                            Ok(()) => pack_sync_error.set(None),
                            Err(err) => pack_sync_error.set(Some(format!(
                                "Cloud sync failed: {err} — make sure you ran `firebase deploy --only firestore:rules`."
                            ))),
                        }
                    });
                }
            }
        })
    };

    let on_export_roadmap_pack = {
        let roadmap_pack_ref = roadmap_pack_ref.clone();
        Callback::from(move |_: ()| {
            if let Some(ref pack) = *roadmap_pack_ref.borrow() {
                if let Ok(json) = serde_json::to_string_pretty(pack) {
                    let _ = download_json_file(&json, "studio-clock-roadmap-pack.json");
                }
            }
        })
    };

    let on_remove_roadmap_pack = {
        let roadmap_pack = roadmap_pack.clone();
        let roadmap_pack_ref = roadmap_pack_ref.clone();
        let user_ref = user_ref.clone();
        Callback::from(move |_: ()| {
            save_roadmap_pack_local(None);
            *roadmap_pack_ref.borrow_mut() = None;
            roadmap_pack.set(None);
            if let Some(uid) = user_ref.borrow().as_ref().map(|u| u.uid.clone()) {
                spawn_local(async move {
                    let _ =
                        firebase::delete_doc(&["users", &uid, "careerState", "roadmapPack"]).await;
                });
            }
        })
    };

    // Active Shift actions
    let start_shift_internal = {
        let data_ref = data_ref.clone();
        let user_ref = user_ref.clone();
        let commit_local = commit_local.clone();
        move |dept: DepartmentId, objective: String, roadmap_task_id: Option<String>| {
            let ts = now_ms();
            let clean_task_id = roadmap_task_id.and_then(|id| {
                let t = id.trim();
                if t.is_empty() {
                    None
                } else {
                    Some(truncate_chars(t, 64))
                }
            });
            let active = ActiveShift {
                id: generate_id("shift"),
                department_id: dept,
                objective: truncate_chars(objective.trim(), 240),
                started_at: ts,
                accumulated_paused_ms: 0,
                paused_at: None,
                is_paused: false,
                roadmap_task_id: clean_task_id,
                updated_at: ts,
            };
            let mut next = data_ref.borrow().clone();
            next.active_shift = Some(active.clone());
            commit_local(next);
            if let Some(uid) = user_ref.borrow().as_ref().map(|u| u.uid.clone()) {
                spawn_local(async move {
                    let _ =
                        firebase::set_doc(&["users", &uid, "activeShift", "current"], &active)
                            .await;
                });
            }
        }
    };

    let on_start_shift = {
        let start = start_shift_internal.clone();
        Callback::from(move |(dept, objective): (DepartmentId, String)| {
            start(dept, objective, None);
        })
    };

    let on_start_task_shift = {
        let start = start_shift_internal.clone();
        let data_ref = data_ref.clone();
        let wrap_up_open = wrap_up_open.clone();
        Callback::from(
            move |(dept, objective, task_id): (DepartmentId, String, String)| {
                if data_ref.borrow().active_shift.is_some() {
                    wrap_up_open.set(true);
                    return;
                }
                start(dept, objective, Some(task_id));
            },
        )
    };

    let on_toggle_pause = {
        let data_ref = data_ref.clone();
        let user_ref = user_ref.clone();
        let commit_local = commit_local.clone();
        Callback::from(move |_: ()| {
            let Some(current) = data_ref.borrow().active_shift.clone() else {
                return;
            };
            let ts = now_ms();
            let updated = if current.is_paused {
                let paused_span = current.paused_at.map(|p| (ts - p).max(0)).unwrap_or(0);
                ActiveShift {
                    accumulated_paused_ms: current.accumulated_paused_ms + paused_span,
                    paused_at: None,
                    is_paused: false,
                    updated_at: ts,
                    ..current
                }
            } else {
                ActiveShift {
                    paused_at: Some(ts),
                    is_paused: true,
                    updated_at: ts,
                    ..current
                }
            };
            let mut next = data_ref.borrow().clone();
            next.active_shift = Some(updated.clone());
            commit_local(next);
            if let Some(uid) = user_ref.borrow().as_ref().map(|u| u.uid.clone()) {
                spawn_local(async move {
                    let _ =
                        firebase::set_doc(&["users", &uid, "activeShift", "current"], &updated)
                            .await;
                });
            }
        })
    };

    let on_discard_shift = {
        let data_ref = data_ref.clone();
        let user_ref = user_ref.clone();
        let commit_local = commit_local.clone();
        Callback::from(move |_: ()| {
            let mut next = data_ref.borrow().clone();
            next.active_shift = None;
            commit_local(next);
            if let Some(uid) = user_ref.borrow().as_ref().map(|u| u.uid.clone()) {
                spawn_local(async move {
                    let _ = firebase::delete_doc(&["users", &uid, "activeShift", "current"]).await;
                });
            }
        })
    };

    let on_complete_shift = {
        let data_ref = data_ref.clone();
        let roadmap_pack_ref = roadmap_pack_ref.clone();
        let user_ref = user_ref.clone();
        let commit_local = commit_local.clone();
        Callback::from(move |payload: ClockOutPayload| {
            let mut next = data_ref.borrow().clone();
            let Some(current) = next.active_shift.take() else {
                return;
            };
            let end_ms = payload.ended_at.max(current.started_at);
            let paused_extra = if current.is_paused {
                current
                    .paused_at
                    .map(|p| (end_ms - p).max(0))
                    .unwrap_or(0)
            } else {
                0
            };
            let duration_ms =
                (end_ms - current.started_at - current.accumulated_paused_ms - paused_extra).max(0);
            let shift = Shift {
                id: current.id,
                department_id: current.department_id,
                objective: current.objective,
                started_at: current.started_at,
                ended_at: end_ms,
                duration_ms,
                date_key: to_date_key(end_ms),
                outcome: payload.outcome,
                wrap_note: truncate_chars(payload.wrap_note.trim(), 500),
                output_metric_id: payload.output_metric_id.clone(),
                output_value: payload.output_value,
                roadmap_task_id: current.roadmap_task_id.clone(),
                created_at: end_ms,
                updated_at: end_ms,
            };

            let mut updated_metric: Option<CustomMetric> = None;
            if let (Some(mid), Some(val)) = (&shift.output_metric_id, shift.output_value) {
                if val.is_finite() && val != 0.0 {
                    if let Some(m) = next.custom_metrics.iter_mut().find(|m| m.id == *mid) {
                        m.value = ((m.value + val) * 100.0).round() / 100.0;
                        m.updated_at = end_ms.max(m.created_at);
                        updated_metric = Some(m.clone());
                    }
                }
            }

            let mut updated_week_prog: Option<RoadmapWeekProgress> = None;
            if shift.outcome == ShiftOutcome::Yes {
                if let Some(ref tid) = shift.roadmap_task_id {
                    let pack_guard = roadmap_pack_ref.borrow();
                    let week_opt = pack_guard
                        .as_ref()
                        .and_then(|pack| find_week_for_task(&pack.weeks, tid));
                    if let Some(week) = week_opt {
                        let mut prog = next
                            .roadmap_progress
                            .get(&week.week_key)
                            .cloned()
                            .unwrap_or_else(|| {
                                default_week_progress(pack_guard.as_ref(), &week.week_key, end_ms)
                            });
                        if !prog.completed_task_ids.iter().any(|x| x == tid) {
                            prog.completed_task_ids.push(tid.clone());
                        }
                        prog.skipped_task_ids.retain(|x| x != tid);
                        prog.updated_at = end_ms;
                        if let Some(clean) = sanitize_roadmap_progress(prog) {
                            next.roadmap_progress
                                .insert(clean.week_key.clone(), clean.clone());
                            updated_week_prog = Some(clean);
                        }
                    }
                }
            }

            next.shifts.retain(|s| s.id != shift.id);
            next.shifts.push(shift.clone());
            next.shifts.sort_by(|a, b| b.ended_at.cmp(&a.ended_at));
            commit_local(next);

            if let Some(uid) = user_ref.borrow().as_ref().map(|u| u.uid.clone()) {
                spawn_local(async move {
                    let mut ops = Vec::new();
                    if let Ok(op) = BatchOp::set(&["users", &uid, "shifts", &shift.id], &shift) {
                        ops.push(op);
                    }
                    ops.push(BatchOp::delete(&["users", &uid, "activeShift", "current"]));
                    if let Some(ref m) = updated_metric {
                        if let Ok(op) = BatchOp::set(&["users", &uid, "customMetrics", &m.id], m) {
                            ops.push(op);
                        }
                    }
                    if let Some(ref wp) = updated_week_prog {
                        if let Ok(op) =
                            BatchOp::set(&["users", &uid, "roadmapProgress", &wp.week_key], wp)
                        {
                            ops.push(op);
                        }
                    }
                    let _ = firebase::apply_batch(&ops).await;
                });
            }
        })
    };

    // Roadmap Progress CRUD
    let update_week_progress = {
        let data_ref = data_ref.clone();
        let roadmap_pack_ref = roadmap_pack_ref.clone();
        let user_ref = user_ref.clone();
        let commit_local = commit_local.clone();
        move |week_key: &str, mutate: &dyn Fn(&mut RoadmapWeekProgress)| {
            let ts = now_ms();
            let mut next = data_ref.borrow().clone();
            let mut prog = next
                .roadmap_progress
                .get(week_key)
                .cloned()
                .unwrap_or_else(|| {
                    let pack_guard = roadmap_pack_ref.borrow();
                    default_week_progress(pack_guard.as_ref(), week_key, ts)
                });
            mutate(&mut prog);
            prog.updated_at = ts;
            let Some(clean) = sanitize_roadmap_progress(prog) else {
                return;
            };
            next.roadmap_progress
                .insert(clean.week_key.clone(), clean.clone());
            commit_local(next);
            if let Some(uid) = user_ref.borrow().as_ref().map(|u| u.uid.clone()) {
                spawn_local(async move {
                    let _ = firebase::set_doc(
                        &["users", &uid, "roadmapProgress", &clean.week_key],
                        &clean,
                    )
                    .await;
                });
            }
        }
    };

    let on_set_week_tier = {
        let upd = update_week_progress.clone();
        Callback::from(move |(week_key, tier): (String, CapacityTier)| {
            upd(&week_key, &|p| {
                p.selected_tier = tier;
                p.collapsed_to_fallback = tier == CapacityTier::Low;
            });
        })
    };

    let on_set_week_load_override = {
        let upd = update_week_progress.clone();
        Callback::from(move |(week_key, load_opt): (String, Option<WeekLoadType>)| {
            upd(&week_key, &|p| {
                p.load_override = load_opt;
                if let Some(l) = load_opt {
                    p.selected_tier = get_default_tier_for_load(l);
                }
            });
        })
    };

    let on_toggle_roadmap_task = {
        let upd = update_week_progress.clone();
        Callback::from(
            move |(week_key, task_id, explicit_done): (String, String, Option<bool>)| {
                upd(&week_key, &|p| {
                    let already_done = p.completed_task_ids.iter().any(|id| id == &task_id);
                    let next_done = explicit_done.unwrap_or(!already_done);
                    if next_done {
                        if !already_done {
                            p.completed_task_ids.push(task_id.clone());
                        }
                        p.skipped_task_ids.retain(|id| id != &task_id);
                    } else {
                        p.completed_task_ids.retain(|id| id != &task_id);
                    }
                });
            },
        )
    };

    let on_skip_roadmap_task = {
        let upd = update_week_progress.clone();
        Callback::from(move |(week_key, task_id): (String, String)| {
            upd(&week_key, &|p| {
                if !p.skipped_task_ids.iter().any(|id| id == &task_id) {
                    p.skipped_task_ids.push(task_id.clone());
                }
                p.completed_task_ids.retain(|id| id != &task_id);
            });
        })
    };

    let on_collapse_week_fallback = {
        let upd = update_week_progress.clone();
        Callback::from(move |week_key: String| {
            upd(&week_key, &|p| {
                p.selected_tier = CapacityTier::Low;
                p.collapsed_to_fallback = true;
            });
        })
    };

    let on_save_gate_outcome = {
        let upd = update_week_progress.clone();
        Callback::from(move |(week_key, outcome, evidence): (String, String, String)| {
            upd(&week_key, &|p| {
                p.gate_outcome = Some(outcome.clone());
                p.evidence_path = truncate_chars(evidence.trim(), 300);
            });
        })
    };

    // Shift CRUD
    let on_save_shift = {
        let data_ref = data_ref.clone();
        let user_ref = user_ref.clone();
        let commit_local = commit_local.clone();
        Callback::from(move |raw_shift: Shift| {
            let Some(shift) = sanitize_shift(raw_shift) else {
                return;
            };
            let mut next = data_ref.borrow().clone();
            next.shifts.retain(|s| s.id != shift.id);
            next.shifts.push(shift.clone());
            next.shifts.sort_by(|a, b| b.ended_at.cmp(&a.ended_at));
            commit_local(next);
            if let Some(uid) = user_ref.borrow().as_ref().map(|u| u.uid.clone()) {
                spawn_local(async move {
                    let _ = firebase::set_doc(&["users", &uid, "shifts", &shift.id], &shift).await;
                });
            }
        })
    };

    let on_delete_shift = {
        let data_ref = data_ref.clone();
        let user_ref = user_ref.clone();
        let commit_local = commit_local.clone();
        Callback::from(move |shift_id: String| {
            let mut next = data_ref.borrow().clone();
            next.shifts.retain(|s| s.id != shift_id);
            commit_local(next);
            if let Some(uid) = user_ref.borrow().as_ref().map(|u| u.uid.clone()) {
                spawn_local(async move {
                    let _ = firebase::delete_doc(&["users", &uid, "shifts", &shift_id]).await;
                });
            }
        })
    };

    // Friday Lock
    let on_save_lock = {
        let data_ref = data_ref.clone();
        let user_ref = user_ref.clone();
        let commit_local = commit_local.clone();
        Callback::from(move |raw_lock: WeeklyLock| {
            let Some(lock) = sanitize_weekly_lock(raw_lock) else {
                return;
            };
            let mut next = data_ref.borrow().clone();
            next.weekly_locks.insert(lock.week_key.clone(), lock.clone());
            commit_local(next);
            if let Some(uid) = user_ref.borrow().as_ref().map(|u| u.uid.clone()) {
                spawn_local(async move {
                    let _ =
                        firebase::set_doc(&["users", &uid, "weeklyLocks", &lock.week_key], &lock)
                            .await;
                });
            }
        })
    };

    let on_toggle_friday_shipped = {
        let data_ref = data_ref.clone();
        let roadmap_pack_ref = roadmap_pack_ref.clone();
        let on_save_lock = on_save_lock.clone();
        Callback::from(move |week_key: String| {
            let existing = data_ref.borrow().weekly_locks.get(&week_key).cloned();
            let next_shipped = !existing.as_ref().map(|l| l.shipped).unwrap_or(false);
            let ts = now_ms();
            let default_title = roadmap_pack_ref
                .borrow()
                .as_ref()
                .and_then(|p| p.weeks.iter().find(|w| w.week_key == week_key))
                .map(|w| w.deliverable.clone())
                .unwrap_or_default();
            on_save_lock.emit(WeeklyLock {
                week_key,
                title: existing
                    .as_ref()
                    .map(|l| l.title.clone())
                    .filter(|s| !s.is_empty())
                    .unwrap_or(default_title),
                note: existing.as_ref().map(|l| l.note.clone()).unwrap_or_default(),
                shipped: next_shipped,
                shipped_at: if next_shipped { Some(ts) } else { None },
                updated_at: ts,
            });
        })
    };

    // Reviews (Weekly + Daily + Structured)
    let on_save_review = {
        let data_ref = data_ref.clone();
        let user_ref = user_ref.clone();
        let commit_local = commit_local.clone();
        Callback::from(move |payload: SaveReviewPayload| {
            let ts = now_ms();
            let created_at = payload.created_at.unwrap_or(ts);
            let review = WeeklyReview {
                id: payload.id,
                week_key: payload.week_key.clone(),
                shipped: truncate_chars(payload.shipped.trim(), 2000),
                stalled: truncate_chars(payload.stalled.trim(), 2000),
                next_friday_lock: truncate_chars(payload.next_friday_lock.trim(), 240),
                created_at,
                updated_at: ts.max(created_at),
            };
            let mut next = data_ref.borrow().clone();
            let mut next_lock: Option<WeeklyLock> = None;
            if payload.sync_next_lock && !review.next_friday_lock.is_empty() {
                let next_wk = get_next_week_key(&payload.week_key);
                let prev = next.weekly_locks.get(&next_wk).cloned();
                let lock = WeeklyLock {
                    week_key: next_wk.clone(),
                    title: truncate_chars(&review.next_friday_lock, 160),
                    note: prev.as_ref().map(|l| l.note.clone()).unwrap_or_default(),
                    shipped: prev.as_ref().map(|l| l.shipped).unwrap_or(false),
                    shipped_at: prev.as_ref().and_then(|l| l.shipped_at),
                    updated_at: ts,
                };
                next.weekly_locks.insert(next_wk, lock.clone());
                next_lock = Some(lock);
            }

            next.reviews.retain(|r| r.id != review.id);
            next.reviews.push(review.clone());
            next.reviews.sort_by(|a, b| {
                b.week_key
                    .cmp(&a.week_key)
                    .then_with(|| b.updated_at.cmp(&a.updated_at))
            });
            commit_local(next);

            if let Some(uid) = user_ref.borrow().as_ref().map(|u| u.uid.clone()) {
                spawn_local(async move {
                    let mut ops = Vec::new();
                    if let Ok(op) = BatchOp::set(&["users", &uid, "reviews", &review.id], &review) {
                        ops.push(op);
                    }
                    if let Some(ref lock) = next_lock {
                        if let Ok(op) =
                            BatchOp::set(&["users", &uid, "weeklyLocks", &lock.week_key], lock)
                        {
                            ops.push(op);
                        }
                    }
                    let _ = firebase::apply_batch(&ops).await;
                });
            }
        })
    };

    let on_delete_review = {
        let data_ref = data_ref.clone();
        let user_ref = user_ref.clone();
        let commit_local = commit_local.clone();
        Callback::from(move |review_id: String| {
            let mut next = data_ref.borrow().clone();
            next.reviews.retain(|r| r.id != review_id);
            commit_local(next);
            if let Some(uid) = user_ref.borrow().as_ref().map(|u| u.uid.clone()) {
                spawn_local(async move {
                    let _ = firebase::delete_doc(&["users", &uid, "reviews", &review_id]).await;
                });
            }
        })
    };

    let on_save_daily_check_in = {
        let data_ref = data_ref.clone();
        let user_ref = user_ref.clone();
        let commit_local = commit_local.clone();
        Callback::from(move |raw: DailyCheckIn| {
            let Some(clean) = sanitize_daily_check_in(raw) else {
                return;
            };
            let mut next = data_ref.borrow().clone();
            next.daily_check_ins
                .insert(clean.date_key.clone(), clean.clone());
            commit_local(next);
            if let Some(uid) = user_ref.borrow().as_ref().map(|u| u.uid.clone()) {
                spawn_local(async move {
                    let _ = firebase::set_doc(
                        &["users", &uid, "dailyCheckIns", &clean.date_key],
                        &clean,
                    )
                    .await;
                });
            }
        })
    };

    let on_save_structured_review = {
        let data_ref = data_ref.clone();
        let user_ref = user_ref.clone();
        let commit_local = commit_local.clone();
        Callback::from(move |payload: SaveStructuredReviewPayload| {
            let ts = now_ms();
            let id = format!("{}_{}", payload.kind, payload.period_key);
            let mut next = data_ref.borrow().clone();
            let created_at = next
                .structured_reviews
                .iter()
                .find(|r| r.id == id)
                .map(|r| r.created_at)
                .unwrap_or(ts);
            let raw = StructuredReview {
                id,
                kind: payload.kind,
                period_key: payload.period_key,
                title: payload.title,
                answers: payload.answers,
                spend_inr: payload.spend_inr,
                outcome: payload.outcome,
                created_at,
                updated_at: ts.max(created_at),
            };
            let Some(clean) = sanitize_structured_review(raw) else {
                return;
            };
            next.structured_reviews.retain(|r| r.id != clean.id);
            next.structured_reviews.push(clean.clone());
            next.structured_reviews
                .sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
            commit_local(next);
            if let Some(uid) = user_ref.borrow().as_ref().map(|u| u.uid.clone()) {
                spawn_local(async move {
                    let _ = firebase::set_doc(
                        &["users", &uid, "structuredReviews", &clean.id],
                        &clean,
                    )
                    .await;
                });
            }
        })
    };

    // Career Hub CRUD
    let on_save_contact = {
        let data_ref = data_ref.clone();
        let user_ref = user_ref.clone();
        let commit_local = commit_local.clone();
        Callback::from(move |raw: NetworkContact| {
            let Some(clean) = sanitize_network_contact(raw) else {
                return;
            };
            let mut next = data_ref.borrow().clone();
            next.network_contacts.retain(|c| c.id != clean.id);
            next.network_contacts.push(clean.clone());
            next.network_contacts
                .sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
            commit_local(next);
            if let Some(uid) = user_ref.borrow().as_ref().map(|u| u.uid.clone()) {
                spawn_local(async move {
                    let _ = firebase::set_doc(
                        &["users", &uid, "networkContacts", &clean.id],
                        &clean,
                    )
                    .await;
                });
            }
        })
    };

    let on_delete_contact = {
        let data_ref = data_ref.clone();
        let user_ref = user_ref.clone();
        let commit_local = commit_local.clone();
        Callback::from(move |contact_id: String| {
            let mut next = data_ref.borrow().clone();
            next.network_contacts.retain(|c| c.id != contact_id);
            commit_local(next);
            if let Some(uid) = user_ref.borrow().as_ref().map(|u| u.uid.clone()) {
                spawn_local(async move {
                    let _ =
                        firebase::delete_doc(&["users", &uid, "networkContacts", &contact_id])
                            .await;
                });
            }
        })
    };

    let on_save_finance_entry = {
        let data_ref = data_ref.clone();
        let user_ref = user_ref.clone();
        let commit_local = commit_local.clone();
        Callback::from(move |raw: FinanceEntry| {
            let Some(clean) = sanitize_finance_entry(raw) else {
                return;
            };
            let mut next = data_ref.borrow().clone();
            next.finance_entries.retain(|f| f.id != clean.id);
            next.finance_entries.push(clean.clone());
            next.finance_entries.sort_by(|a, b| {
                b.date_key
                    .cmp(&a.date_key)
                    .then_with(|| b.updated_at.cmp(&a.updated_at))
            });
            commit_local(next);
            if let Some(uid) = user_ref.borrow().as_ref().map(|u| u.uid.clone()) {
                spawn_local(async move {
                    let _ = firebase::set_doc(
                        &["users", &uid, "financeEntries", &clean.id],
                        &clean,
                    )
                    .await;
                });
            }
        })
    };

    let on_delete_finance_entry = {
        let data_ref = data_ref.clone();
        let user_ref = user_ref.clone();
        let commit_local = commit_local.clone();
        Callback::from(move |entry_id: String| {
            let mut next = data_ref.borrow().clone();
            next.finance_entries.retain(|f| f.id != entry_id);
            commit_local(next);
            if let Some(uid) = user_ref.borrow().as_ref().map(|u| u.uid.clone()) {
                spawn_local(async move {
                    let _ = firebase::delete_doc(&["users", &uid, "financeEntries", &entry_id])
                        .await;
                });
            }
        })
    };

    let on_save_opportunity_status = {
        let data_ref = data_ref.clone();
        let user_ref = user_ref.clone();
        let commit_local = commit_local.clone();
        Callback::from(move |(opp_id, status, notes): (String, String, String)| {
            let raw = OpportunityRecord {
                id: opp_id,
                status,
                notes,
                updated_at: now_ms(),
            };
            let Some(clean) = sanitize_opportunity_record(raw) else {
                return;
            };
            let mut next = data_ref.borrow().clone();
            next.opportunity_records
                .insert(clean.id.clone(), clean.clone());
            commit_local(next);
            if let Some(uid) = user_ref.borrow().as_ref().map(|u| u.uid.clone()) {
                spawn_local(async move {
                    let _ = firebase::set_doc(
                        &["users", &uid, "opportunityRecords", &clean.id],
                        &clean,
                    )
                    .await;
                });
            }
        })
    };

    let on_toggle_resource = {
        let data_ref = data_ref.clone();
        let user_ref = user_ref.clone();
        let commit_local = commit_local.clone();
        Callback::from(move |resource_id: String| {
            let clean_id = truncate_chars(resource_id.trim(), 64);
            if clean_id.is_empty() {
                return;
            }
            let mut next = data_ref.borrow().clone();
            if next.completed_resource_ids.iter().any(|x| x == &clean_id) {
                next.completed_resource_ids.retain(|x| x != &clean_id);
            } else if next.completed_resource_ids.len() < 100 {
                next.completed_resource_ids.push(clean_id);
            }
            let doc = CareerResourcesDoc {
                completed_resource_ids: next.completed_resource_ids.clone(),
                updated_at: now_ms(),
            };
            commit_local(next);
            if let Some(uid) = user_ref.borrow().as_ref().map(|u| u.uid.clone()) {
                spawn_local(async move {
                    let _ =
                        firebase::set_doc(&["users", &uid, "careerState", "resources"], &doc).await;
                });
            }
        })
    };

    // Custom Metrics
    let on_save_metric = {
        let data_ref = data_ref.clone();
        let user_ref = user_ref.clone();
        let commit_local = commit_local.clone();
        Callback::from(move |payload: SaveMetricPayload| {
            let ts = now_ms();
            let created_at = payload.created_at.unwrap_or(ts);
            let raw = CustomMetric {
                id: payload.id.unwrap_or_else(|| generate_id("metric")),
                name: payload.name,
                unit: payload.unit,
                department_id: payload.department_id,
                value: payload.value,
                created_at,
                updated_at: ts.max(created_at),
            };
            let Some(metric) = sanitize_custom_metric(raw) else {
                return;
            };
            let mut next = data_ref.borrow().clone();
            if let Some(pos) = next.custom_metrics.iter().position(|m| m.id == metric.id) {
                next.custom_metrics[pos] = metric.clone();
            } else {
                next.custom_metrics.push(metric.clone());
            }
            commit_local(next);
            if let Some(uid) = user_ref.borrow().as_ref().map(|u| u.uid.clone()) {
                spawn_local(async move {
                    let _ = firebase::set_doc(
                        &["users", &uid, "customMetrics", &metric.id],
                        &metric,
                    )
                    .await;
                });
            }
        })
    };

    let on_adjust_metric = {
        let data_ref = data_ref.clone();
        let user_ref = user_ref.clone();
        let commit_local = commit_local.clone();
        let editing_metric = editing_metric.clone();
        Callback::from(move |(metric_id, delta): (String, f64)| {
            let mut next = data_ref.borrow().clone();
            let Some(m) = next.custom_metrics.iter_mut().find(|m| m.id == metric_id) else {
                return;
            };
            let ts = now_ms();
            m.value = ((m.value + delta) * 100.0).round() / 100.0;
            m.updated_at = ts.max(m.created_at);
            let updated = m.clone();
            if editing_metric
                .as_ref()
                .map(|cur| cur.id == updated.id)
                .unwrap_or(false)
            {
                editing_metric.set(Some(updated.clone()));
            }
            commit_local(next);
            if let Some(uid) = user_ref.borrow().as_ref().map(|u| u.uid.clone()) {
                spawn_local(async move {
                    let _ = firebase::set_doc(
                        &["users", &uid, "customMetrics", &updated.id],
                        &updated,
                    )
                    .await;
                });
            }
        })
    };

    let on_delete_metric = {
        let data_ref = data_ref.clone();
        let user_ref = user_ref.clone();
        let commit_local = commit_local.clone();
        Callback::from(move |metric_id: String| {
            let mut next = data_ref.borrow().clone();
            next.custom_metrics.retain(|m| m.id != metric_id);
            commit_local(next);
            if let Some(uid) = user_ref.borrow().as_ref().map(|u| u.uid.clone()) {
                spawn_local(async move {
                    let _ =
                        firebase::delete_doc(&["users", &uid, "customMetrics", &metric_id]).await;
                });
            }
        })
    };

    // Settings
    let save_settings_fn = {
        let data_ref = data_ref.clone();
        let user_ref = user_ref.clone();
        let commit_local = commit_local.clone();
        move |next_settings: StudioSettings| {
            let clean = sanitize_settings(next_settings);
            let mut next = data_ref.borrow().clone();
            next.settings = clean.clone();
            commit_local(next);
            if let Some(uid) = user_ref.borrow().as_ref().map(|u| u.uid.clone()) {
                spawn_local(async move {
                    let _ =
                        firebase::set_doc(&["users", &uid, "settings", "preferences"], &clean)
                            .await;
                });
            }
        }
    };

    let on_save_goal_targets = {
        let data_ref = data_ref.clone();
        let save_settings_fn = save_settings_fn.clone();
        Callback::from(move |(goal, targets): (f64, DepartmentTargets)| {
            let mut s = data_ref.borrow().settings.clone();
            s.weekly_goal_hours = goal;
            s.department_targets = targets;
            s.updated_at = now_ms();
            save_settings_fn(s);
        })
    };

    let on_select_hours_range = {
        let data_ref = data_ref.clone();
        let save_settings_fn = save_settings_fn.clone();
        Callback::from(move |range: HoursCardRange| {
            let mut s = data_ref.borrow().settings.clone();
            s.hours_card_range = range;
            s.updated_at = now_ms();
            save_settings_fn(s);
        })
    };

    let on_save_dept_target = {
        let data_ref = data_ref.clone();
        let save_settings_fn = save_settings_fn.clone();
        Callback::from(move |(dept, pct): (DepartmentId, f64)| {
            let mut s = data_ref.borrow().settings.clone();
            s.department_targets.set(dept, pct);
            s.updated_at = now_ms();
            save_settings_fn(s);
        })
    };

    // Export / Import
    let on_export_backup = {
        let data_ref = data_ref.clone();
        Callback::from(move |_: ()| {
            let payload = build_backup_payload(&data_ref.borrow());
            if let Ok(json) = serde_json::to_string_pretty(&payload) {
                let filename = format!("studio-clock-backup-{}.json", to_date_key(now_ms()));
                let _ = download_json_file(&json, &filename);
            }
        })
    };

    let on_import_backup = {
        let data_ref = data_ref.clone();
        let user_ref = user_ref.clone();
        let commit_local = commit_local.clone();
        Callback::from(move |(payload, replace_all): (StudioBackupPayload, bool)| {
            let old = data_ref.borrow().clone();
            let merged = apply_import(&old, &payload, replace_all);
            commit_local(merged.clone());
            if let Some(uid) = user_ref.borrow().as_ref().map(|u| u.uid.clone()) {
                let ops = build_import_ops(&uid, &old, &merged, replace_all);
                spawn_local(async move {
                    let _ = firebase::apply_batch(&ops).await;
                });
            }
        })
    };

    let on_import_local_to_cloud = {
        let data_ref = data_ref.clone();
        let user_ref = user_ref.clone();
        let commit_local = commit_local.clone();
        let local_draft_count = local_draft_count.clone();
        Callback::from(move |_: ()| {
            let local = load_local_snapshot();
            let payload = build_backup_payload(&local);
            let old = data_ref.borrow().clone();
            let merged = apply_import(&old, &payload, false);
            commit_local(merged.clone());
            save_local_snapshot(&StudioDataSnapshot::default());
            save_active_shift_local(merged.active_shift.as_ref());
            local_draft_count.set(0);
            if let Some(uid) = user_ref.borrow().as_ref().map(|u| u.uid.clone()) {
                let ops = build_import_ops(&uid, &old, &merged, false);
                spawn_local(async move {
                    let _ = firebase::apply_batch(&ops).await;
                });
            }
        })
    };

    // Modal opener helpers
    let open_clock_in_dept = {
        let data = data.clone();
        let clock_in_dept = clock_in_dept.clone();
        let clock_in_open = clock_in_open.clone();
        let wrap_up_open = wrap_up_open.clone();
        Callback::from(move |dept: DepartmentId| {
            if data.active_shift.is_some() {
                wrap_up_open.set(true);
            } else {
                clock_in_dept.set(dept);
                clock_in_open.set(true);
            }
        })
    };

    let on_header_plus = {
        let open_clock_in_dept = open_clock_in_dept.clone();
        Callback::from(move |_: MouseEvent| open_clock_in_dept.emit(DepartmentId::WritersRoom))
    };

    let on_open_settings = {
        let settings_open = settings_open.clone();
        Callback::from(move |_: ()| settings_open.set(true))
    };

    let on_header_settings = {
        let settings_open = settings_open.clone();
        Callback::from(move |_: MouseEvent| settings_open.set(true))
    };

    // Early returns for auth loading / gate
    if !*auth_ready {
        return html! {
            <div class="auth-screen">
                <div class="spinner" aria-label="Loading" />
            </div>
        };
    }

    if firebase_configured && user.is_none() && !*local_mode {
        return html! {
            <AuthGate
                auth_error={(*auth_error).clone()}
                on_sign_in={on_sign_in}
                on_continue_locally={on_continue_locally}
            />
        };
    }

    let sync_status = if !*is_online {
        SyncStatus::Offline
    } else if !firebase_configured || user.is_none() {
        SyncStatus::Local
    } else if *has_pending_writes {
        SyncStatus::Syncing
    } else {
        SyncStatus::Synced
    };

    let week_key = get_monday_week_key_from_ms(*current_ms);
    let current_lock = data.weekly_locks.get(&week_key).cloned();

    let roadmap_week = roadmap_pack
        .as_ref()
        .and_then(|pack| get_current_roadmap_week(&pack.weeks, *current_ms))
        .map(|r| r.week);
    let current_week_prog = roadmap_week
        .as_ref()
        .and_then(|w| data.roadmap_progress.get(&w.week_key));
    let due_reviews = get_due_reviews(
        roadmap_week.as_ref(),
        current_week_prog,
        &data.daily_check_ins,
        &data.reviews,
        &data.structured_reviews,
        *current_ms,
    );
    let suggested_lock_title = roadmap_week.as_ref().map(|w| w.deliverable.clone());
    let suggested_lock_note = roadmap_week.as_ref().map(|w| w.done_when.clone());

    let on_select_tab = {
        let active_tab = active_tab.clone();
        Callback::from(move |tab: TabId| active_tab.set(tab))
    };
    let on_open_review = {
        let active_tab = active_tab.clone();
        Callback::from(move |_: ()| active_tab.set(TabId::Review))
    };
    let on_open_roadmap = {
        let active_tab = active_tab.clone();
        Callback::from(move |_: ()| active_tab.set(TabId::Roadmap))
    };
    let on_open_finance = {
        let hub_section = hub_section.clone();
        let active_tab = active_tab.clone();
        Callback::from(move |_: ()| {
            hub_section.set(HubSection::Finance);
            active_tab.set(TabId::Hub);
        })
    };
    let on_select_heatmap_date = {
        let calendar_jump_date = calendar_jump_date.clone();
        let active_tab = active_tab.clone();
        Callback::from(move |key: String| {
            calendar_jump_date.set(Some(key));
            active_tab.set(TabId::Calendar);
        })
    };
    let on_clear_cal_date = {
        let calendar_jump_date = calendar_jump_date.clone();
        Callback::from(move |_: ()| calendar_jump_date.set(None))
    };

    let on_edit_dept_target = {
        let editing_dept_target = editing_dept_target.clone();
        Callback::from(move |d: DepartmentId| editing_dept_target.set(Some(d)))
    };
    let on_edit_hours_card = {
        let hours_modal_open = hours_modal_open.clone();
        Callback::from(move |_: ()| hours_modal_open.set(true))
    };
    let on_edit_friday_lock = {
        let friday_lock_open = friday_lock_open.clone();
        Callback::from(move |_: ()| friday_lock_open.set(true))
    };
    let on_add_custom_metric = {
        let editing_metric = editing_metric.clone();
        let metric_modal_open = metric_modal_open.clone();
        Callback::from(move |_: ()| {
            editing_metric.set(None);
            metric_modal_open.set(true);
        })
    };
    let on_open_custom_metric = {
        let editing_metric = editing_metric.clone();
        let metric_modal_open = metric_modal_open.clone();
        Callback::from(move |m: CustomMetric| {
            editing_metric.set(Some(m));
            metric_modal_open.set(true);
        })
    };
    let on_open_wrap_up = {
        let wrap_up_open = wrap_up_open.clone();
        Callback::from(move |_: ()| wrap_up_open.set(true))
    };
    let on_edit_shift = {
        let editing_shift = editing_shift.clone();
        let manual_shift_date = manual_shift_date.clone();
        let shift_modal_open = shift_modal_open.clone();
        Callback::from(move |s: Shift| {
            editing_shift.set(Some(s));
            manual_shift_date.set(None);
            shift_modal_open.set(true);
        })
    };
    let on_add_manual_shift = {
        let editing_shift = editing_shift.clone();
        let manual_shift_date = manual_shift_date.clone();
        let shift_modal_open = shift_modal_open.clone();
        Callback::from(move |date_key: String| {
            editing_shift.set(None);
            manual_shift_date.set(Some(date_key));
            shift_modal_open.set(true);
        })
    };

    html! {
        <div class="app-shell">
            <NavShell
                active_tab={*active_tab}
                on_select_tab={on_select_tab}
                on_open_settings={on_open_settings.clone()}
                sync_status={sync_status}
                due_review_count={due_reviews.pending_count}
            />

            <main class="app-main">
                <header class="top-header">
                    <div class="header-title-wrap">
                        <h1 class="page-title">{ active_tab.title() }</h1>
                        <span class="sync-badge" aria-live="polite">
                            <span class={classes!("sync-dot", sync_status.class_name())} aria-hidden="true" />
                            { sync_status.label() }
                        </span>
                    </div>

                    <div class="header-actions">
                        <button
                            r#type="button"
                            class="icon-circle-btn"
                            aria-label="Open settings"
                            title="Settings"
                            onclick={on_header_settings}
                        >
                            { icons::sliders_horizontal(19, 1.85) }
                        </button>
                        <button
                            r#type="button"
                            class="icon-circle-btn"
                            aria-label="Quick clock in"
                            title={if data.active_shift.is_some() { "Clock out active shift" } else { "Start shift" }}
                            onclick={on_header_plus}
                        >
                            { icons::plus(21, 1.85) }
                        </button>
                    </div>
                </header>

                {if let Some(ref active) = data.active_shift {
                    html! {
                        <ActiveShiftBanner
                            shift={active.clone()}
                            now_ms={*current_ms}
                            on_toggle_pause={on_toggle_pause}
                            on_clock_out={on_open_wrap_up}
                        />
                    }
                } else {
                    html! {}
                }}

                {match *active_tab {
                    TabId::Dashboard => html! {
                        <DashboardView
                            data={(*data).clone()}
                            roadmap_pack={(*roadmap_pack).clone()}
                            now_ms={*current_ms}
                            on_start_dept_shift={open_clock_in_dept}
                            on_start_task_shift={on_start_task_shift.clone()}
                            on_toggle_roadmap_task={on_toggle_roadmap_task.clone()}
                            on_skip_roadmap_task={on_skip_roadmap_task}
                            on_select_week_tier={on_set_week_tier.clone()}
                            on_collapse_week_fallback={on_collapse_week_fallback}
                            on_edit_dept_target={on_edit_dept_target}
                            on_edit_hours_card={on_edit_hours_card}
                            on_edit_friday_lock={on_edit_friday_lock}
                            on_toggle_friday_shipped={on_toggle_friday_shipped}
                            on_open_settings={on_open_settings.clone()}
                            on_open_review={on_open_review}
                            on_open_roadmap={on_open_roadmap}
                            on_open_finance={on_open_finance}
                            on_add_custom_metric={on_add_custom_metric}
                            on_open_custom_metric={on_open_custom_metric}
                            on_select_heatmap_date={on_select_heatmap_date}
                        />
                    },
                    TabId::Roadmap => html! {
                        <RoadmapView
                            roadmap_pack={(*roadmap_pack).clone()}
                            roadmap_progress={data.roadmap_progress.clone()}
                            now_ms={*current_ms}
                            has_active_shift={data.active_shift.is_some()}
                            on_select_tier={on_set_week_tier}
                            on_set_load_override={on_set_week_load_override}
                            on_toggle_task={on_toggle_roadmap_task}
                            on_start_task_shift={on_start_task_shift}
                            on_open_settings={on_open_settings.clone()}
                        />
                    },
                    TabId::Review => html! {
                        <ReviewView
                            data={(*data).clone()}
                            roadmap_pack={(*roadmap_pack).clone()}
                            now_ms={*current_ms}
                            on_save_review={on_save_review}
                            on_delete_review={on_delete_review}
                            on_save_daily_check_in={on_save_daily_check_in}
                            on_save_structured_review={on_save_structured_review}
                            on_save_gate_outcome={on_save_gate_outcome}
                        />
                    },
                    TabId::Hub => html! {
                        <CareerHubView
                            data={(*data).clone()}
                            roadmap_pack={(*roadmap_pack).clone()}
                            now_ms={*current_ms}
                            initial_section={*hub_section}
                            on_save_opportunity_status={on_save_opportunity_status}
                            on_toggle_resource={on_toggle_resource}
                            on_save_contact={on_save_contact}
                            on_delete_contact={on_delete_contact}
                            on_save_finance_entry={on_save_finance_entry}
                            on_delete_finance_entry={on_delete_finance_entry}
                            on_open_settings={on_open_settings.clone()}
                        />
                    },
                    TabId::Calendar => html! {
                        <CalendarView
                            shifts={data.shifts.clone()}
                            custom_metrics={data.custom_metrics.clone()}
                            initial_selected_date={(*calendar_jump_date).clone()}
                            on_clear_initial_date={on_clear_cal_date}
                            on_edit_shift={on_edit_shift}
                            on_add_manual_shift={on_add_manual_shift}
                        />
                    },
                    TabId::Stats => html! {
                        <StatsView
                            data={(*data).clone()}
                            now_ms={*current_ms}
                            on_open_settings={on_open_settings.clone()}
                        />
                    },
                }}
            </main>

            // Modals
            <ClockInModal
                open={*clock_in_open}
                initial_department={*clock_in_dept}
                has_active_shift={data.active_shift.is_some()}
                on_close={{
                    let s = clock_in_open.clone();
                    Callback::from(move |_: ()| s.set(false))
                }}
                on_start={on_start_shift}
            />

            <WrapUpModal
                open={*wrap_up_open}
                shift={data.active_shift.clone()}
                custom_metrics={data.custom_metrics.clone()}
                on_close={{
                    let s = wrap_up_open.clone();
                    Callback::from(move |_: ()| s.set(false))
                }}
                on_save={on_complete_shift}
                on_discard={on_discard_shift}
            />

            <FridayLockModal
                open={*friday_lock_open}
                week_key={week_key}
                lock={current_lock}
                suggested_title={suggested_lock_title}
                suggested_note={suggested_lock_note}
                on_close={{
                    let s = friday_lock_open.clone();
                    Callback::from(move |_: ()| s.set(false))
                }}
                on_save={on_save_lock}
            />

            <HoursCardModal
                open={*hours_modal_open}
                range={data.settings.hours_card_range}
                on_close={{
                    let s = hours_modal_open.clone();
                    Callback::from(move |_: ()| s.set(false))
                }}
                on_select_range={on_select_hours_range}
                on_open_settings={on_open_settings.clone()}
            />

            <DeptTargetModal
                open={editing_dept_target.is_some()}
                department_id={*editing_dept_target}
                targets={data.settings.department_targets}
                weekly_goal_hours={data.settings.weekly_goal_hours}
                on_close={{
                    let s = editing_dept_target.clone();
                    Callback::from(move |_: ()| s.set(None))
                }}
                on_save_target={on_save_dept_target}
                on_open_settings={on_open_settings.clone()}
            />

            <CustomMetricModal
                open={*metric_modal_open}
                metric={(*editing_metric).clone()}
                on_close={{
                    let s = metric_modal_open.clone();
                    Callback::from(move |_: ()| s.set(false))
                }}
                on_save={on_save_metric}
                on_adjust={on_adjust_metric}
                on_delete={on_delete_metric}
            />

            <ShiftEditModal
                open={*shift_modal_open}
                shift={(*editing_shift).clone()}
                default_date_key={(*manual_shift_date).clone()}
                custom_metrics={data.custom_metrics.clone()}
                on_close={{
                    let s = shift_modal_open.clone();
                    Callback::from(move |_: ()| s.set(false))
                }}
                on_save={on_save_shift}
                on_delete={on_delete_shift}
            />

            <SettingsModal
                open={*settings_open}
                settings={data.settings.clone()}
                user={(*user).clone()}
                firebase_configured={firebase_configured}
                local_draft_count={*local_draft_count}
                roadmap_pack={(*roadmap_pack).clone()}
                pack_sync_error={(*pack_sync_error).clone()}
                on_close={{
                    let s = settings_open.clone();
                    Callback::from(move |_: ()| s.set(false))
                }}
                on_save_goal_targets={on_save_goal_targets}
                on_export_backup={on_export_backup}
                on_import_backup={on_import_backup}
                on_import_roadmap_pack={on_import_roadmap_pack}
                on_export_roadmap_pack={on_export_roadmap_pack}
                on_remove_roadmap_pack={on_remove_roadmap_pack}
                on_sign_in={on_sign_in}
                on_sign_out={on_sign_out}
                on_import_local_to_cloud={on_import_local_to_cloud}
            />
        </div>
    }
}
