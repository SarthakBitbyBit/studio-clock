use std::collections::BTreeMap;
use web_sys::{HtmlInputElement, HtmlTextAreaElement, ScrollBehavior, ScrollToOptions};
use yew::prelude::*;

use crate::constants::{MONTHLY_BUDGET_CAP_INR, MONTHLY_REVIEW_QUESTIONS};
use crate::date::{
    format_hours_number, format_week_label, get_monday_week_key_from_ms, get_next_week_key,
    to_date_key,
};
use crate::icons;
use crate::roadmap_engine::{
    format_inr, get_current_roadmap_week, get_due_reviews, get_todays_task_queue,
    summarize_month_finance,
};
use crate::stats::{filter_shifts_by_range, sum_duration_ms, StatsRange};
use crate::types::{DailyCheckIn, RoadmapPack, StudioDataSnapshot};

#[derive(Debug, Clone, PartialEq)]
pub struct SaveReviewPayload {
    pub id: String,
    pub week_key: String,
    pub shipped: String,
    pub stalled: String,
    pub next_friday_lock: String,
    pub sync_next_lock: bool,
    pub created_at: Option<i64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SaveStructuredReviewPayload {
    pub kind: String,
    pub period_key: String,
    pub title: String,
    pub answers: BTreeMap<String, String>,
    pub spend_inr: Option<f64>,
    pub outcome: String,
}

#[derive(Properties, PartialEq)]
pub struct ReviewViewProps {
    pub data: StudioDataSnapshot,
    pub roadmap_pack: Option<RoadmapPack>,
    pub now_ms: i64,
    pub on_save_review: Callback<SaveReviewPayload>,
    pub on_delete_review: Callback<String>,
    pub on_save_daily_check_in: Callback<DailyCheckIn>,
    pub on_save_structured_review: Callback<SaveStructuredReviewPayload>,
    pub on_save_gate_outcome: Callback<(String, String, String)>, // (week_key, outcome, evidence)
}

#[function_component(ReviewView)]
pub fn review_view(props: &ReviewViewProps) -> Html {
    let data = &props.data;
    let now_ms = props.now_ms;
    let current_week_key = get_monday_week_key_from_ms(now_ms);
    let today_key = to_date_key(now_ms);

    let weeks = props
        .roadmap_pack
        .as_ref()
        .map(|p| p.weeks.as_slice())
        .unwrap_or(&[]);
    let roadmap_week = get_current_roadmap_week(weeks, now_ms).map(|r| r.week);
    let week_prog = roadmap_week
        .as_ref()
        .and_then(|w| data.roadmap_progress.get(&w.week_key));
    let queue = roadmap_week
        .as_ref()
        .map(|w| get_todays_task_queue(w, week_prog, now_ms));
    let due = get_due_reviews(
        roadmap_week.as_ref(),
        week_prog,
        &data.daily_check_ins,
        &data.reviews,
        &data.structured_reviews,
        now_ms,
    );
    let (month_exp, _) = summarize_month_finance(&data.finance_entries, &due.month_key);
    let week_hours = format_hours_number(sum_duration_ms(&filter_shifts_by_range(
        &data.shifts,
        StatsRange::Week,
        now_ms,
    )));

    // Daily Review state
    let existing_daily = data.daily_check_ins.get(&today_key).cloned();
    let default_daily_target = existing_daily
        .as_ref()
        .map(|d| d.top_target.clone())
        .or_else(|| {
            queue
                .as_ref()
                .and_then(|q| q.primary_task.as_ref().map(|p| p.task.title.clone()))
        })
        .or_else(|| roadmap_week.as_ref().map(|w| w.objective.clone()))
        .unwrap_or_default();

    let daily_target = use_state(|| default_daily_target.clone());
    let daily_completed = use_state(|| existing_daily.as_ref().map(|d| d.completed).unwrap_or(false));
    let daily_energy = use_state(|| {
        existing_daily
            .as_ref()
            .map(|d| d.energy.clone())
            .unwrap_or_else(|| "good".to_string())
    });
    let daily_note = use_state(|| {
        existing_daily
            .as_ref()
            .map(|d| d.reflection_note.clone())
            .unwrap_or_default()
    });
    let daily_msg = use_state(|| None::<String>);
    let daily_hydrated = use_mut_ref(|| existing_daily.is_some());
    {
        let daily_target = daily_target.clone();
        let daily_completed = daily_completed.clone();
        let daily_energy = daily_energy.clone();
        let daily_note = daily_note.clone();
        let daily_hydrated = daily_hydrated.clone();
        let fallback_target = default_daily_target.clone();
        use_effect_with(
            (existing_daily.clone(), fallback_target),
            move |(curr, fallback)| {
                if !*daily_hydrated.borrow() {
                    if let Some(ref d) = curr {
                        *daily_hydrated.borrow_mut() = true;
                        daily_target.set(d.top_target.clone());
                        daily_completed.set(d.completed);
                        daily_energy.set(d.energy.clone());
                        daily_note.set(d.reflection_note.clone());
                    } else if daily_target.is_empty() && !fallback.is_empty() {
                        daily_target.set(fallback.clone());
                    }
                }
                || ()
            },
        );
    }

    // Gate state
    let gate_outcome = use_state(|| {
        week_prog
            .and_then(|p| p.gate_outcome.clone())
            .unwrap_or_else(|| "passed".to_string())
    });
    let gate_evidence = use_state(|| {
        week_prog
            .map(|p| p.evidence_path.clone())
            .unwrap_or_default()
    });
    let gate_msg = use_state(|| None::<String>);
    let gate_hydrated = use_mut_ref(|| week_prog.and_then(|p| p.gate_outcome.as_ref()).is_some());
    {
        let gate_outcome = gate_outcome.clone();
        let gate_evidence = gate_evidence.clone();
        let gate_hydrated = gate_hydrated.clone();
        let wp_snap = week_prog.cloned();
        use_effect_with(wp_snap, move |wp| {
            if !*gate_hydrated.borrow() {
                if let Some(ref p) = wp {
                    if let Some(ref o) = p.gate_outcome {
                        *gate_hydrated.borrow_mut() = true;
                        gate_outcome.set(o.clone());
                        gate_evidence.set(p.evidence_path.clone());
                    }
                }
            }
            || ()
        });
    }

    // Monthly 9-Q state
    let existing_monthly = data
        .structured_reviews
        .iter()
        .find(|r| r.kind == "monthly" && r.period_key == due.month_key)
        .cloned();
    let show_monthly = use_state(|| due.monthly_required);
    let monthly_answers = use_state(|| {
        existing_monthly
            .as_ref()
            .map(|r| r.answers.clone())
            .unwrap_or_default()
    });
    let monthly_msg = use_state(|| None::<String>);
    let monthly_hydrated = use_mut_ref(|| existing_monthly.is_some());
    {
        let show_monthly = show_monthly.clone();
        let monthly_answers = monthly_answers.clone();
        let monthly_hydrated = monthly_hydrated.clone();
        let req = due.monthly_required;
        use_effect_with((existing_monthly.clone(), req), move |(curr, required)| {
            if *required {
                show_monthly.set(true);
            }
            if !*monthly_hydrated.borrow() {
                if let Some(ref r) = curr {
                    *monthly_hydrated.borrow_mut() = true;
                    monthly_answers.set(r.answers.clone());
                }
            }
            || ()
        });
    }

    // Quarterly state
    let curr_quarter = roadmap_week
        .as_ref()
        .map(|w| w.quarter.clone())
        .unwrap_or_else(|| "Q1".to_string());
    let existing_q = data
        .structured_reviews
        .iter()
        .find(|r| r.kind == "quarterly" && r.period_key == curr_quarter)
        .cloned();
    let show_quarterly = use_state(|| due.quarterly_required);
    let q_portfolio = use_state(|| {
        existing_q
            .as_ref()
            .and_then(|r| r.answers.get("portfolio").cloned())
            .unwrap_or_default()
    });
    let q_writing = use_state(|| {
        existing_q
            .as_ref()
            .and_then(|r| r.answers.get("writing").cloned())
            .unwrap_or_default()
    });
    let q_directing = use_state(|| {
        existing_q
            .as_ref()
            .and_then(|r| r.answers.get("directing").cloned())
            .unwrap_or_default()
    });
    let q_sustain = use_state(|| {
        existing_q
            .as_ref()
            .and_then(|r| r.answers.get("sustainability").cloned())
            .unwrap_or_default()
    });
    let q_msg = use_state(|| None::<String>);
    let q_hydrated = use_mut_ref(|| existing_q.is_some());
    {
        let show_quarterly = show_quarterly.clone();
        let q_portfolio = q_portfolio.clone();
        let q_writing = q_writing.clone();
        let q_directing = q_directing.clone();
        let q_sustain = q_sustain.clone();
        let q_hydrated = q_hydrated.clone();
        let req = due.quarterly_required;
        use_effect_with((existing_q.clone(), req), move |(curr, required)| {
            if *required {
                show_quarterly.set(true);
            }
            if !*q_hydrated.borrow() {
                if let Some(ref r) = curr {
                    *q_hydrated.borrow_mut() = true;
                    q_portfolio.set(r.answers.get("portfolio").cloned().unwrap_or_default());
                    q_writing.set(r.answers.get("writing").cloned().unwrap_or_default());
                    q_directing.set(r.answers.get("directing").cloned().unwrap_or_default());
                    q_sustain.set(r.answers.get("sustainability").cloned().unwrap_or_default());
                }
            }
            || ()
        });
    }

    // Weekly Sunday Review state
    let existing_current = data
        .reviews
        .iter()
        .find(|r| r.week_key == current_week_key)
        .cloned();
    let editing_id = use_state(|| existing_current.as_ref().map(|r| r.id.clone()));
    let week_key = use_state(|| current_week_key.clone());
    let shipped = use_state(|| {
        existing_current
            .as_ref()
            .map(|r| r.shipped.clone())
            .unwrap_or_default()
    });
    let stalled = use_state(|| {
        existing_current
            .as_ref()
            .map(|r| r.stalled.clone())
            .unwrap_or_default()
    });
    let next_lock = use_state(|| {
        existing_current
            .as_ref()
            .map(|r| r.next_friday_lock.clone())
            .unwrap_or_default()
    });
    let sync_next_lock = use_state(|| true);
    let saved_msg = use_state(|| None::<String>);
    let confirm_delete_id = use_state(|| None::<String>);

    {
        let editing_id = editing_id.clone();
        let shipped = shipped.clone();
        let stalled = stalled.clone();
        let next_lock = next_lock.clone();
        let wk_now = current_week_key.clone();
        let wk_state = (*week_key).clone();
        let edit_state = (*editing_id).clone();
        use_effect_with(existing_current.clone(), move |curr| {
            if edit_state.is_none() && wk_state == wk_now {
                if let Some(ref r) = curr {
                    editing_id.set(Some(r.id.clone()));
                    shipped.set(r.shipped.clone());
                    stalled.set(r.stalled.clone());
                    next_lock.set(r.next_friday_lock.clone());
                }
            }
            || ()
        });
    }

    let on_daily_submit = {
        let daily_target = daily_target.clone();
        let daily_completed = daily_completed.clone();
        let daily_energy = daily_energy.clone();
        let daily_note = daily_note.clone();
        let daily_msg = daily_msg.clone();
        let daily_hydrated = daily_hydrated.clone();
        let dk = today_key.clone();
        let cb = props.on_save_daily_check_in.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            *daily_hydrated.borrow_mut() = true;
            cb.emit(DailyCheckIn {
                date_key: dk.clone(),
                top_target: (*daily_target).clone(),
                completed: *daily_completed,
                reflection_note: (*daily_note).clone(),
                energy: (*daily_energy).clone(),
                updated_at: now_ms,
            });
            daily_msg.set(Some("Daily review saved.".to_string()));
        })
    };

    let on_toggle_monthly = {
        let s = show_monthly.clone();
        Callback::from(move |_: MouseEvent| s.set(!*s))
    };
    let on_toggle_q = {
        let s = show_quarterly.clone();
        Callback::from(move |_: MouseEvent| s.set(!*s))
    };

    let on_monthly_submit = {
        let answers = monthly_answers.clone();
        let msg = monthly_msg.clone();
        let monthly_hydrated = monthly_hydrated.clone();
        let mk = due.month_key.clone();
        let cb = props.on_save_structured_review.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            *monthly_hydrated.borrow_mut() = true;
            cb.emit(SaveStructuredReviewPayload {
                kind: "monthly".to_string(),
                period_key: mk.clone(),
                title: format!("Monthly Review · {mk}"),
                answers: (*answers).clone(),
                spend_inr: Some(month_exp),
                outcome: String::new(),
            });
            msg.set(Some(format!("Monthly 9-point audit saved for {mk}.")));
        })
    };

    let on_quarterly_submit = {
        let q_portfolio = q_portfolio.clone();
        let q_writing = q_writing.clone();
        let q_directing = q_directing.clone();
        let q_sustain = q_sustain.clone();
        let q_msg = q_msg.clone();
        let q_hydrated = q_hydrated.clone();
        let quarter = curr_quarter.clone();
        let milestone = roadmap_week
            .as_ref()
            .map(|w| w.quarter_milestone.clone())
            .unwrap_or_default();
        let cb = props.on_save_structured_review.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            *q_hydrated.borrow_mut() = true;
            let mut ans = BTreeMap::new();
            ans.insert("milestone".to_string(), milestone.clone());
            ans.insert("portfolio".to_string(), (*q_portfolio).clone());
            ans.insert("writing".to_string(), (*q_writing).clone());
            ans.insert("directing".to_string(), (*q_directing).clone());
            ans.insert("sustainability".to_string(), (*q_sustain).clone());
            cb.emit(SaveStructuredReviewPayload {
                kind: "quarterly".to_string(),
                period_key: quarter.clone(),
                title: format!("{quarter} Scorecard"),
                answers: ans,
                spend_inr: None,
                outcome: String::new(),
            });
            q_msg.set(Some(format!("{quarter} Scorecard saved.")));
        })
    };

    let on_weekly_submit = {
        let editing_id = editing_id.clone();
        let week_key = week_key.clone();
        let shipped = shipped.clone();
        let stalled = stalled.clone();
        let next_lock = next_lock.clone();
        let sync_next_lock = sync_next_lock.clone();
        let saved_msg = saved_msg.clone();
        let reviews = data.reviews.clone();
        let cb = props.on_save_review.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            if shipped.trim().is_empty()
                && stalled.trim().is_empty()
                && next_lock.trim().is_empty()
            {
                return;
            }
            let id = (*editing_id)
                .clone()
                .unwrap_or_else(|| (*week_key).clone());
            let created_at = reviews.iter().find(|r| r.id == id).map(|r| r.created_at);
            let msg = if *sync_next_lock && !next_lock.trim().is_empty() {
                format!(
                    "Saved · Next Friday Lock set for {}",
                    format_week_label(&get_next_week_key(&week_key))
                )
            } else {
                "Weekly Review saved.".to_string()
            };
            cb.emit(SaveReviewPayload {
                id,
                week_key: (*week_key).clone(),
                shipped: (*shipped).clone(),
                stalled: (*stalled).clone(),
                next_friday_lock: (*next_lock).clone(),
                sync_next_lock: *sync_next_lock,
                created_at,
            });
            saved_msg.set(Some(msg));
        })
    };

    let on_reset_week = {
        let editing_id = editing_id.clone();
        let week_key = week_key.clone();
        let shipped = shipped.clone();
        let stalled = stalled.clone();
        let next_lock = next_lock.clone();
        let saved_msg = saved_msg.clone();
        let wk = current_week_key.clone();
        let ex = existing_current.clone();
        Callback::from(move |_: MouseEvent| {
            editing_id.set(ex.as_ref().map(|r| r.id.clone()));
            week_key.set(wk.clone());
            shipped.set(ex.as_ref().map(|r| r.shipped.clone()).unwrap_or_default());
            stalled.set(ex.as_ref().map(|r| r.stalled.clone()).unwrap_or_default());
            next_lock.set(
                ex.as_ref()
                    .map(|r| r.next_friday_lock.clone())
                    .unwrap_or_default(),
            );
            saved_msg.set(None);
        })
    };

    let banner_week_label = match roadmap_week {
        Some(ref w) => {
            let num = if w.week_number == 0 {
                "Preflight".to_string()
            } else {
                format!("W{:02}", w.week_number)
            };
            format!("{num} · {}", w.quarter)
        }
        None => format!("Week of {}", format_week_label(&current_week_key)),
    };
    let tier_hours_label = match queue {
        Some(ref q) => format!("{week_hours}h / {}h ({})", q.target_hours, q.tier.as_str()),
        None => format!("{week_hours}h / {}h", data.settings.weekly_goal_hours),
    };
    let can_weekly_submit =
        !shipped.trim().is_empty() || !stalled.trim().is_empty() || !next_lock.trim().is_empty();
    let total_archive = data.reviews.len() + data.structured_reviews.len();

    html! {
        <div class="stats-stack">
            // Status Banner
            <div class="bento-card status-banner">
                <div class="badge-row" style="font-size:12.5px;">
                    <span class="fw-600">{ banner_week_label }</span>
                    <span class="dim">{"·"}</span>
                    <span class="tabular-nums" style="color:#aeaeb2;">{ tier_hours_label }</span>
                    <span class="dim">{"·"}</span>
                    <span class="tabular-nums" style="color:#aeaeb2;">
                        { format!("₹{}/₹{} mo", format_inr(month_exp), format_inr(MONTHLY_BUDGET_CAP_INR as f64)) }
                    </span>
                </div>
                <div class="btn-group">
                    <button r#type="button" class="oled-btn-ghost" style="padding:4px 10px;font-size:12px;" onclick={on_toggle_monthly}>
                        { format!("{} Monthly 9-Q", if *show_monthly { "Hide" } else { "Open" }) }
                    </button>
                    <button r#type="button" class="oled-btn-ghost" style="padding:4px 10px;font-size:12px;" onclick={on_toggle_q}>
                        { format!("{} {curr_quarter} Scorecard", if *show_quarterly { "Hide" } else { "Open" }) }
                    </button>
                </div>
            </div>

            // 1. Daily Review
            <section class="bento-card panel-pad">
                <div class="cal-header" style="align-items:flex-start;margin-bottom:14px;">
                    <div>
                        <h2 class="cal-title">{ format!("Daily Review ({today_key})") }</h2>
                        {if let Some(ref w) = roadmap_week {
                            html! {
                                <p class="muted" style="margin:2px 0 0;font-size:12.5px;">
                                    { format!("Reflection prompt: {}", w.reflection_prompt) }
                                </p>
                            }
                        } else {
                            html! {}
                        }}
                    </div>
                    {if existing_daily.is_some() {
                        html! {
                            <span class="tag-badge">
                                { icons::check(12, 2.5) }
                                {"Logged"}
                            </span>
                        }
                    } else {
                        html! {}
                    }}
                </div>

                <form class="form-stack tight" onsubmit={on_daily_submit}>
                    <div>
                        <label r#for="daily-target" class="fw-600" style="display:block;margin-bottom:4px;font-size:12px;">
                            {"Today's Priority Target"}
                        </label>
                        <input
                            id="daily-target"
                            r#type="text"
                            class="oled-input"
                            maxlength="240"
                            value={(*daily_target).clone()}
                            oninput={{
                                let s = daily_target.clone();
                                Callback::from(move |e: InputEvent| {
                                    let el: HtmlInputElement = e.target_unchecked_into();
                                    s.set(el.value());
                                })
                            }}
                        />
                    </div>

                    <div style="display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:12px;">
                        <label class="checkbox-row" style="margin:0;color:#fff;font-size:13px;">
                            <input
                                r#type="checkbox"
                                checked={*daily_completed}
                                onchange={{
                                    let s = daily_completed.clone();
                                    Callback::from(move |e: Event| {
                                        let el: HtmlInputElement = e.target_unchecked_into();
                                        s.set(el.checked());
                                    })
                                }}
                            />
                            {"Completed today's target"}
                        </label>

                        <div class="btn-group">
                            <span class="muted" style="font-size:12px;">{"Load & sleep:"}</span>
                            {for ["good", "tight", "drained"].iter().map(|&lvl| {
                                let active = daily_energy.as_str() == lvl;
                                let s = daily_energy.clone();
                                let onclick = Callback::from(move |_: MouseEvent| s.set(lvl.to_string()));
                                html! {
                                    <button
                                        r#type="button"
                                        class={classes!("pill-filter-btn", active.then_some("active"))}
                                        style="text-transform:capitalize;font-size:11.5px;"
                                        {onclick}
                                    >
                                        { lvl }
                                    </button>
                                }
                            })}
                        </div>
                    </div>

                    <textarea
                        rows="2"
                        class="oled-input"
                        maxlength="1000"
                        placeholder="1–2 lines answering today's craft reflection or blocker…"
                        value={(*daily_note).clone()}
                        oninput={{
                            let s = daily_note.clone();
                            Callback::from(move |e: InputEvent| {
                                let el: HtmlTextAreaElement = e.target_unchecked_into();
                                s.set(el.value());
                            })
                        }}
                    />

                    <div class="modal-footer">
                        <span class="text-soft" style="font-size:12px;">
                            { daily_msg.as_deref().unwrap_or("") }
                        </span>
                        <button r#type="submit" class="oled-btn-primary compact">{"Save Daily Review"}</button>
                    </div>
                </form>
            </section>

            // 2. Decision Gate
            {if let Some(ref w) = roadmap_week {
                if let Some(ref gate) = w.gate {
                    let on_gate_submit = {
                        let outcome = gate_outcome.clone();
                        let evidence = gate_evidence.clone();
                        let msg = gate_msg.clone();
                        let gate_hydrated = gate_hydrated.clone();
                        let wk = w.week_key.clone();
                        let gate_id = gate.id.clone();
                        let gate_title = gate.title.clone();
                        let pass_crit = gate.pass_criteria.clone();
                        let cb_gate = props.on_save_gate_outcome.clone();
                        let cb_sr = props.on_save_structured_review.clone();
                        Callback::from(move |e: SubmitEvent| {
                            e.prevent_default();
                            *gate_hydrated.borrow_mut() = true;
                            cb_gate.emit((wk.clone(), (*outcome).clone(), (*evidence).clone()));
                            let mut ans = BTreeMap::new();
                            ans.insert("passCriteria".to_string(), pass_crit.clone());
                            ans.insert("evidence".to_string(), (*evidence).clone());
                            cb_sr.emit(SaveStructuredReviewPayload {
                                kind: "gate".to_string(),
                                period_key: gate_id.clone(),
                                title: gate_title.clone(),
                                answers: ans,
                                spend_inr: None,
                                outcome: (*outcome).clone(),
                            });
                            msg.set(Some(format!("Gate marked \"{}\".", *outcome)));
                        })
                    };
                    html! {
                        <section class="bento-card panel-pad" style="border-color:rgba(255,255,255,0.2);">
                            <div style="display:flex;align-items:center;gap:8px;margin-bottom:10px;">
                                { icons::alert_triangle(19) }
                                <h2 class="cal-title">{ format!("{} ({})", gate.title, gate.date) }</h2>
                            </div>
                            <p class="text-soft" style="margin:0;font-size:13px;">
                                <strong>{"Pass requires: "}</strong>{ &gate.pass_criteria }
                            </p>
                            <p class="muted" style="margin:4px 0 0;font-size:12.5px;">
                                <strong>{"If it fails: "}</strong>{ &gate.fail_action }
                            </p>
                            <form class="form-stack tight" style="margin-top:14px;" onsubmit={on_gate_submit}>
                                <div class="segmented-3">
                                    {for ["passed", "failed", "deferred"].iter().map(|&st| {
                                        let active = gate_outcome.as_str() == st;
                                        let s = gate_outcome.clone();
                                        let onclick = Callback::from(move |_: MouseEvent| s.set(st.to_string()));
                                        html! {
                                            <button r#type="button" class={classes!("seg-btn", active.then_some("active"))} style="text-transform:capitalize;" {onclick}>
                                                { st }
                                            </button>
                                        }
                                    })}
                                </div>
                                <input
                                    r#type="text"
                                    class="oled-input"
                                    maxlength="300"
                                    placeholder="Evidence link / decision note…"
                                    value={(*gate_evidence).clone()}
                                    oninput={{
                                        let s = gate_evidence.clone();
                                        Callback::from(move |e: InputEvent| {
                                            let el: HtmlInputElement = e.target_unchecked_into();
                                            s.set(el.value());
                                        })
                                    }}
                                />
                                <div class="modal-footer">
                                    <span class="text-soft" style="font-size:12px;">
                                        { gate_msg.as_deref().unwrap_or("") }
                                    </span>
                                    <button r#type="submit" class="oled-btn-primary compact">{"Sign Gate Decision"}</button>
                                </div>
                            </form>
                        </section>
                    }
                } else {
                    html! {}
                }
            } else {
                html! {}
            }}

            // 3. Monthly 9-Q Audit
            {if *show_monthly {
                html! {
                    <section class="bento-card panel-pad">
                        <h2 class="cal-title">{ format!("Month-End Audit ({})", due.month_key) }</h2>
                        <p class="muted tabular-nums" style="margin:2px 0 14px;font-size:12.5px;">
                            { format!("9-question review · Logged spend: ₹{} / ₹{}", format_inr(month_exp), format_inr(MONTHLY_BUDGET_CAP_INR as f64)) }
                        </p>
                        <form class="form-stack tight" onsubmit={on_monthly_submit}>
                            {for MONTHLY_REVIEW_QUESTIONS.iter().map(|&(qid, qlabel)| {
                                let val = monthly_answers.get(qid).cloned().unwrap_or_default();
                                let answers = monthly_answers.clone();
                                let oninput = Callback::from(move |e: InputEvent| {
                                    let el: HtmlInputElement = e.target_unchecked_into();
                                    let mut next = (*answers).clone();
                                    next.insert(qid.to_string(), el.value());
                                    answers.set(next);
                                });
                                html! {
                                    <div key={qid}>
                                        <label class="fw-600" style="display:block;margin-bottom:4px;font-size:12px;">{ qlabel }</label>
                                        <input r#type="text" class="oled-input" maxlength="1500" value={val} {oninput} />
                                    </div>
                                }
                            })}
                            <div class="modal-footer">
                                <span class="text-soft" style="font-size:12px;">
                                    { monthly_msg.as_deref().unwrap_or("") }
                                </span>
                                <button r#type="submit" class="oled-btn-primary compact">{"Save Monthly Audit"}</button>
                            </div>
                        </form>
                    </section>
                }
            } else {
                html! {}
            }}

            // 4. Quarterly Scorecard
            {if *show_quarterly {
                html! {
                    <section class="bento-card panel-pad">
                        <h2 class="cal-title">{ format!("{curr_quarter} Scorecard & Go/No-Go") }</h2>
                        {if let Some(ref w) = roadmap_week {
                            html! {
                                <p class="muted" style="margin:2px 0 14px;font-size:12.5px;">
                                    { format!("Target milestone: {}", w.quarter_milestone) }
                                </p>
                            }
                        } else {
                            html! {}
                        }}
                        <form class="form-stack tight" onsubmit={on_quarterly_submit}>
                            <input r#type="text" class="oled-input" placeholder="Portfolio evidence gained" value={(*q_portfolio).clone()} oninput={{
                                let s = q_portfolio.clone();
                                Callback::from(move |e: InputEvent| s.set(e.target_unchecked_into::<HtmlInputElement>().value()))
                            }} />
                            <input r#type="text" class="oled-input" placeholder="Writing evidence (scripts locked, pages drafted)" value={(*q_writing).clone()} oninput={{
                                let s = q_writing.clone();
                                Callback::from(move |e: InputEvent| s.set(e.target_unchecked_into::<HtmlInputElement>().value()))
                            }} />
                            <input r#type="text" class="oled-input" placeholder="Directing / Production evidence" value={(*q_directing).clone()} oninput={{
                                let s = q_directing.clone();
                                Callback::from(move |e: InputEvent| s.set(e.target_unchecked_into::<HtmlInputElement>().value()))
                            }} />
                            <input r#type="text" class="oled-input" placeholder="CSE grades, sleep, rest days & MOSAIC check" value={(*q_sustain).clone()} oninput={{
                                let s = q_sustain.clone();
                                Callback::from(move |e: InputEvent| s.set(e.target_unchecked_into::<HtmlInputElement>().value()))
                            }} />
                            <div class="modal-footer">
                                <span class="text-soft" style="font-size:12px;">
                                    { q_msg.as_deref().unwrap_or("") }
                                </span>
                                <button r#type="submit" class="oled-btn-primary compact">
                                    { format!("Save {curr_quarter} Scorecard") }
                                </button>
                            </div>
                        </form>
                    </section>
                }
            } else {
                html! {}
            }}

            // 5. Weekly Sunday Review
            <section class="bento-card panel-pad">
                <div class="cal-header" style="align-items:flex-start;margin-bottom:14px;">
                    <div>
                        <h2 class="cal-title" style="font-size:19px;">{"Weekly Sunday Review"}</h2>
                        <p class="muted" style="margin:2px 0 0;font-size:13px;">
                            { format!("Week of {}", format_week_label(&week_key)) }
                        </p>
                        {if let Some(ref w) = roadmap_week {
                            html! {
                                <p class="dim" style="margin:2px 0 0;font-size:12px;">
                                    { format!("Done test: {}", w.done_when) }
                                </p>
                            }
                        } else {
                            html! {}
                        }}
                    </div>
                    {if *week_key != current_week_key {
                        html! {
                            <button r#type="button" class="oled-btn-ghost" onclick={on_reset_week}>
                                {"Back to this week"}
                            </button>
                        }
                    } else {
                        html! {}
                    }}
                </div>

                <form class="form-stack tight" onsubmit={on_weekly_submit}>
                    <div>
                        <label r#for="review-shipped" class="fw-600" style="display:block;margin-bottom:6px;font-size:13px;">
                            {"1. What shipped?"}
                        </label>
                        <textarea
                            id="review-shipped"
                            rows="3"
                            class="oled-input"
                            maxlength="2000"
                            placeholder="Pages locked, reels cut, auditions submitted, concrete wins…"
                            value={(*shipped).clone()}
                            oninput={{
                                let s = shipped.clone();
                                Callback::from(move |e: InputEvent| s.set(e.target_unchecked_into::<HtmlTextAreaElement>().value()))
                            }}
                        />
                    </div>
                    <div>
                        <label r#for="review-stalled" class="fw-600" style="display:block;margin-bottom:6px;font-size:13px;">
                            {"2. Where did I stall?"}
                        </label>
                        <textarea
                            id="review-stalled"
                            rows="3"
                            class="oled-input"
                            maxlength="2000"
                            placeholder="Friction points, avoidance loops, over-scoping…"
                            value={(*stalled).clone()}
                            oninput={{
                                let s = stalled.clone();
                                Callback::from(move |e: InputEvent| s.set(e.target_unchecked_into::<HtmlTextAreaElement>().value()))
                            }}
                        />
                    </div>
                    <div>
                        <label r#for="review-next-lock" class="fw-600" style="display:block;margin-bottom:6px;font-size:13px;">
                            {"3. Next week's Friday Lock"}
                        </label>
                        <input
                            id="review-next-lock"
                            r#type="text"
                            class="oled-input"
                            maxlength="240"
                            placeholder="One crisp deliverable due next Friday"
                            value={(*next_lock).clone()}
                            oninput={{
                                let s = next_lock.clone();
                                Callback::from(move |e: InputEvent| s.set(e.target_unchecked_into::<HtmlInputElement>().value()))
                            }}
                        />
                        <label class="checkbox-row">
                            <input
                                r#type="checkbox"
                                checked={*sync_next_lock}
                                onchange={{
                                    let s = sync_next_lock.clone();
                                    Callback::from(move |e: Event| s.set(e.target_unchecked_into::<HtmlInputElement>().checked()))
                                }}
                            />
                            {"Automatically pin this as next week's Friday Lock card"}
                        </label>
                    </div>
                    <div class="modal-footer">
                        <span class="text-soft" style="font-size:12.5px;" role="status">
                            { saved_msg.as_deref().unwrap_or("") }
                        </span>
                        <button r#type="submit" class="oled-btn-primary" disabled={!can_weekly_submit}>
                            {if existing_current.is_some() && *week_key == current_week_key { "Update Review" } else { "Save Review" }}
                        </button>
                    </div>
                </form>
            </section>

            // Archive
            <section class="review-archive-list">
                <div style="display:flex;align-items:center;justify-content:space-between;padding:0 4px;">
                    <h3 class="field-label" style="margin:0;font-size:14px;">{"Review Archive"}</h3>
                    <span class="dim tabular-nums text-xs">{ format!("{total_archive} entries") }</span>
                </div>

                {for data.structured_reviews.iter().map(|sr| {
                    let badge = if sr.outcome.is_empty() {
                        sr.kind.clone()
                    } else {
                        format!("{} · {}", sr.kind, sr.outcome)
                    };
                    html! {
                        <article key={sr.id.clone()} class="bento-card" style="padding:20px;">
                            <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;">
                                <h4 style="margin:0;font-size:15px;font-weight:600;">{ &sr.title }</h4>
                                <span class="tag-badge" style="text-transform:uppercase;">{ badge }</span>
                            </div>
                            <div style="margin-top:8px;font-size:12.5px;color:#aeaeb2;">
                                {for sr.answers.iter().filter(|(_, v)| !v.trim().is_empty()).map(|(k, v)| {
                                    html! {
                                        <p key={k.clone()} style="margin:3px 0;">
                                            <span class="dim">{ format!("{k}: ") }</span>
                                            { v }
                                        </p>
                                    }
                                })}
                            </div>
                        </article>
                    }
                })}

                {if data.reviews.is_empty() && data.structured_reviews.is_empty() {
                    html! {
                        <div class="bento-card" style="padding:40px 20px;text-align:center;">
                            <p class="text-soft fw-600" style="margin:0;font-size:14px;">{"No reviews archived yet"}</p>
                            <p class="dim" style="margin:4px 0 0;font-size:12.5px;">
                                {"Save your daily, weekly, monthly, or gate reviews above to build your career log."}
                            </p>
                        </div>
                    }
                } else {
                    html! {
                        <div class="review-archive-list">
                            {for data.reviews.iter().map(|review| {
                                let r_edit = review.clone();
                                let r_del_id = review.id.clone();
                                let is_confirming = (*confirm_delete_id).as_deref() == Some(review.id.as_str());
                                let on_edit = {
                                    let editing_id = editing_id.clone();
                                    let week_key = week_key.clone();
                                    let shipped = shipped.clone();
                                    let stalled = stalled.clone();
                                    let next_lock = next_lock.clone();
                                    let saved_msg = saved_msg.clone();
                                    Callback::from(move |_: MouseEvent| {
                                        editing_id.set(Some(r_edit.id.clone()));
                                        week_key.set(r_edit.week_key.clone());
                                        shipped.set(r_edit.shipped.clone());
                                        stalled.set(r_edit.stalled.clone());
                                        next_lock.set(r_edit.next_friday_lock.clone());
                                        saved_msg.set(None);
                                        if let Some(win) = web_sys::window() {
                                            #[allow(unused_mut)]
                                            let mut opts = ScrollToOptions::new();
                                            opts.set_top(0.0);
                                            opts.set_behavior(ScrollBehavior::Smooth);
                                            win.scroll_to_with_scroll_to_options(&opts);
                                        }
                                    })
                                };
                                let on_del = {
                                    let confirm_delete_id = confirm_delete_id.clone();
                                    let cb = props.on_delete_review.clone();
                                    Callback::from(move |_: MouseEvent| {
                                        if (*confirm_delete_id).as_deref() != Some(r_del_id.as_str()) {
                                            confirm_delete_id.set(Some(r_del_id.clone()));
                                            return;
                                        }
                                        cb.emit(r_del_id.clone());
                                        confirm_delete_id.set(None);
                                    })
                                };
                                html! {
                                    <article key={review.id.clone()} class="bento-card" style="padding:20px;">
                                        <div style="display:flex;align-items:center;justify-content:space-between;gap:12px;">
                                            <h4 style="margin:0;font-size:15.5px;font-weight:600;">
                                                { format!("Week of {}", format_week_label(&review.week_key)) }
                                            </h4>
                                            <div class="btn-group" style="gap:4px;">
                                                <button r#type="button" class="oled-btn-ghost" style="padding:4px 10px;font-size:12px;" onclick={on_edit}>{"Edit"}</button>
                                                <button r#type="button" class="oled-btn-ghost" style="padding:4px 10px;font-size:12px;" onclick={on_del}>
                                                    { icons::trash(14) }
                                                    {if is_confirming { "Confirm" } else { "Delete" }}
                                                </button>
                                            </div>
                                        </div>
                                        <dl class="review-dl">
                                            {if !review.shipped.is_empty() {
                                                html! { <div><dt>{"Shipped"}</dt><dd class="pre-wrap" style="color:#e5e5ea;">{ &review.shipped }</dd></div> }
                                            } else { html! {} }}
                                            {if !review.stalled.is_empty() {
                                                html! { <div><dt>{"Stalled"}</dt><dd class="pre-wrap" style="color:#aeaeb2;">{ &review.stalled }</dd></div> }
                                            } else { html! {} }}
                                            {if !review.next_friday_lock.is_empty() {
                                                html! { <div><dt>{"Next Friday Lock"}</dt><dd class="fw-600" style="color:#fff;">{ &review.next_friday_lock }</dd></div> }
                                            } else { html! {} }}
                                        </dl>
                                    </article>
                                }
                            })}
                        </div>
                    }
                }}
            </section>
        </div>
    }
}
