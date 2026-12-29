use std::collections::BTreeMap;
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
use crate::storage::{
    build_backup_payload, download_json_file, generate_id, load_local_mode_chosen,
    load_local_snapshot, sanitize_active_shift, sanitize_custom_metric, sanitize_review,
    sanitize_settings, sanitize_shift, sanitize_weekly_lock, save_active_shift_local,
    save_local_mode_chosen, save_local_snapshot,
};
use crate::types::{
    ActiveShift, AuthEvent, AuthUser, CustomMetric, DepartmentId, DepartmentTargets,
    HoursCardRange, Shift, StudioBackupPayload, StudioDataSnapshot, StudioSettings, SyncStatus,
    TabId, WeeklyLock, WeeklyReview,
};
use crate::views::calendar::CalendarView;
use crate::views::dashboard::DashboardView;
use crate::views::review::{ReviewView, SaveReviewPayload};
use crate::views::stats::StatsView;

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

#[function_component(App)]
pub fn app() -> Html {
    let firebase_configured = *use_memo((), |_| firebase::is_configured());

    let data = use_state(load_local_snapshot);
    let data_ref = use_mut_ref(load_local_snapshot);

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
    let is_online = use_state(firebase::is_online);
    let has_pending_writes = use_state(|| false);
    let local_draft_count = use_state(|| 0usize);
    let current_ms = use_state(now_ms);

    // Navigation & modals
    let active_tab = use_state(|| TabId::Dashboard);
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

                let d_shifts = data.clone();
                let dr_shifts = data_ref.clone();

                let d_locks = data.clone();
                let dr_locks = data_ref.clone();

                let d_reviews = data.clone();
                let dr_reviews = data_ref.clone();

                let d_metrics = data.clone();
                let dr_metrics = data_ref.clone();

                let d_active = data.clone();
                let dr_active = data_ref.clone();

                let d_settings = data.clone();
                let dr_settings = data_ref.clone();

                let d_pending = has_pending_writes.clone();

                let cbs = FirebaseCallbacks {
                    on_auth: Box::new(move |json| {
                        if let Ok(evt) = serde_json::from_str::<AuthEvent>(&json) {
                            *d_auth_user_ref.borrow_mut() = evt.user.clone();
                            let signed_in = evt.user.is_some();
                            d_auth_user.set(evt.user);
                            d_auth_ready.set(evt.ready);
                            if signed_in {
                                d_auth_err.set(None);
                                let local = load_local_snapshot();
                                let count = local.shifts.len()
                                    + local.reviews.len()
                                    + local.custom_metrics.len();
                                d_draft.set(count);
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

    // Helper: update React/Yew state + ref + localStorage mirror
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
        let local_mode = local_mode.clone();
        let data = data.clone();
        let data_ref = data_ref.clone();
        Callback::from(move |_: ()| {
            let user = user.clone();
            let user_ref = user_ref.clone();
            let local_mode = local_mode.clone();
            let data = data.clone();
            let data_ref = data_ref.clone();
            spawn_local(async move {
                let _ = firebase::sign_out().await;
                *user_ref.borrow_mut() = None;
                user.set(None);
                local_mode.set(true);
                save_local_mode_chosen(true);
                let local = load_local_snapshot();
                *data_ref.borrow_mut() = local.clone();
                data.set(local);
            });
        })
    };

    // Active Shift actions
    let on_start_shift = {
        let data_ref = data_ref.clone();
        let user_ref = user_ref.clone();
        let commit_local = commit_local.clone();
        Callback::from(move |(dept, objective): (DepartmentId, String)| {
            let ts = now_ms();
            let active = ActiveShift {
                id: generate_id("shift"),
                department_id: dept,
                objective: crate::storage::truncate_chars(objective.trim(), 240),
                started_at: ts,
                accumulated_paused_ms: 0,
                paused_at: None,
                is_paused: false,
                updated_at: ts,
            };
            let mut next = data_ref.borrow().clone();
            next.active_shift = Some(active.clone());
            commit_local(next);
            if let Some(uid) = user_ref.borrow().as_ref().map(|u| u.uid.clone()) {
                spawn_local(async move {
                    let _ = firebase::set_doc(&["users", &uid, "activeShift", "current"], &active).await;
                });
            }
        })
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
                let paused_span = current
                    .paused_at
                    .map(|p| (ts - p).max(0))
                    .unwrap_or(0);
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
                    let _ = firebase::set_doc(&["users", &uid, "activeShift", "current"], &updated).await;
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
            let duration_ms = (end_ms - current.started_at - current.accumulated_paused_ms - paused_extra).max(0);
            let shift = Shift {
                id: current.id,
                department_id: current.department_id,
                objective: current.objective,
                started_at: current.started_at,
                ended_at: end_ms,
                duration_ms,
                date_key: to_date_key(end_ms),
                outcome: payload.outcome,
                wrap_note: crate::storage::truncate_chars(payload.wrap_note.trim(), 500),
                output_metric_id: payload.output_metric_id.clone(),
                output_value: payload.output_value,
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
                    let _ = firebase::apply_batch(&ops).await;
                });
            }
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
                    let _ = firebase::set_doc(&["users", &uid, "weeklyLocks", &lock.week_key], &lock).await;
                });
            }
        })
    };

    let on_toggle_friday_shipped = {
        let data_ref = data_ref.clone();
        let on_save_lock = on_save_lock.clone();
        Callback::from(move |week_key: String| {
            let existing = data_ref.borrow().weekly_locks.get(&week_key).cloned();
            let next_shipped = !existing.as_ref().map(|l| l.shipped).unwrap_or(false);
            let ts = now_ms();
            on_save_lock.emit(WeeklyLock {
                week_key,
                title: existing.as_ref().map(|l| l.title.clone()).unwrap_or_default(),
                note: existing.as_ref().map(|l| l.note.clone()).unwrap_or_default(),
                shipped: next_shipped,
                shipped_at: if next_shipped { Some(ts) } else { None },
                updated_at: ts,
            });
        })
    };

    // Sunday Reviews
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
                shipped: crate::storage::truncate_chars(payload.shipped.trim(), 2000),
                stalled: crate::storage::truncate_chars(payload.stalled.trim(), 2000),
                next_friday_lock: crate::storage::truncate_chars(
                    payload.next_friday_lock.trim(),
                    240,
                ),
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
                    title: crate::storage::truncate_chars(&review.next_friday_lock, 160),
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
                    let _ = firebase::set_doc(&["users", &uid, "customMetrics", &metric.id], &metric).await;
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
                    let _ = firebase::set_doc(&["users", &uid, "customMetrics", &updated.id], &updated).await;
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
                    let _ = firebase::delete_doc(&["users", &uid, "customMetrics", &metric_id]).await;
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
                    let _ = firebase::set_doc(&["users", &uid, "settings", "preferences"], &clean).await;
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

    let on_select_tab = {
        let active_tab = active_tab.clone();
        Callback::from(move |tab: TabId| active_tab.set(tab))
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
                            now_ms={*current_ms}
                            on_start_dept_shift={open_clock_in_dept}
                            on_edit_dept_target={on_edit_dept_target}
                            on_edit_hours_card={on_edit_hours_card}
                            on_edit_friday_lock={on_edit_friday_lock}
                            on_toggle_friday_shipped={on_toggle_friday_shipped}
                            on_open_settings={on_open_settings.clone()}
                            on_add_custom_metric={on_add_custom_metric}
                            on_open_custom_metric={on_open_custom_metric}
                            on_select_heatmap_date={on_select_heatmap_date}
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
                    TabId::Review => html! {
                        <ReviewView
                            reviews={data.reviews.clone()}
                            now_ms={*current_ms}
                            on_save_review={on_save_review}
                            on_delete_review={on_delete_review}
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
                on_close={{
                    let s = settings_open.clone();
                    Callback::from(move |_: ()| s.set(false))
                }}
                on_save_goal_targets={on_save_goal_targets}
                on_export_backup={on_export_backup}
                on_import_backup={on_import_backup}
                on_sign_in={on_sign_in}
                on_sign_out={on_sign_out}
                on_import_local_to_cloud={on_import_local_to_cloud}
            />
        </div>
    }
}
