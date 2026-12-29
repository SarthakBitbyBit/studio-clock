use yew::prelude::*;

use crate::constants::MONTHLY_BUDGET_CAP_INR;
use crate::icons;
use crate::roadmap_engine::{
    format_inr, DailyTaskQueue, DueReviewsStatus, RoadmapStatus, TaskBucket,
};
use crate::types::{CapacityTier, DepartmentId, RoadmapWeek, RoadmapWeekProgress};

#[derive(Properties, PartialEq)]
pub struct TodaysMissionCardProps {
    pub week: RoadmapWeek,
    pub status: RoadmapStatus,
    pub progress: Option<RoadmapWeekProgress>,
    pub queue: DailyTaskQueue,
    pub due_reviews: DueReviewsStatus,
    pub month_expense_inr: f64,
    pub has_active_shift: bool,
    pub on_start_task_shift: Callback<(DepartmentId, String, String)>,
    pub on_toggle_task: Callback<(String, String, Option<bool>)>,
    pub on_skip_task: Callback<(String, String)>,
    pub on_select_tier: Callback<(String, CapacityTier)>,
    pub on_collapse_fallback: Callback<String>,
    pub on_open_review: Callback<()>,
    pub on_open_roadmap: Callback<()>,
    pub on_open_finance: Callback<()>,
}

#[function_component(TodaysMissionCard)]
pub fn todays_mission_card(props: &TodaysMissionCardProps) -> Html {
    let expanded = use_state(|| false);
    let week = &props.week;
    let queue = &props.queue;
    let primary = queue.primary_task.as_ref();
    let over_budget = props.month_expense_inr > MONTHLY_BUDGET_CAP_INR as f64;
    let tiers = [CapacityTier::Low, CapacityTier::Standard, CapacityTier::Stretch];

    let week_badge = if week.week_number == 0 {
        "Preflight".to_string()
    } else {
        format!("W{:02}", week.week_number)
    };

    let on_open_roadmap = {
        let cb = props.on_open_roadmap.clone();
        Callback::from(move |_: MouseEvent| cb.emit(()))
    };
    let on_open_review = {
        let cb = props.on_open_review.clone();
        Callback::from(move |_: MouseEvent| cb.emit(()))
    };
    let on_open_review_2 = on_open_review.clone();
    let on_open_review_3 = on_open_review.clone();
    let on_open_finance = {
        let cb = props.on_open_finance.clone();
        Callback::from(move |_: MouseEvent| cb.emit(()))
    };
    let on_toggle_expand = {
        let expanded = expanded.clone();
        Callback::from(move |_: MouseEvent| expanded.set(!*expanded))
    };
    let on_collapse = {
        let cb = props.on_collapse_fallback.clone();
        let wk = week.week_key.clone();
        Callback::from(move |_: MouseEvent| cb.emit(wk.clone()))
    };

    let gate_pending = week.gate.is_some()
        && props
            .progress
            .as_ref()
            .and_then(|p| p.gate_outcome.as_deref())
            .is_none();

    let remaining_total = queue.active_queue.len() + queue.upcoming_queue.len();
    let mut combined_queue = queue.active_queue.clone();
    combined_queue.extend(queue.upcoming_queue.clone());

    html! {
        <section class="bento-card mission-card" aria-label="Today's Assigned Tasks">
            <div class="mission-top-strip">
                <div class="badge-row">
                    <button r#type="button" class="chip-btn" onclick={on_open_roadmap}>
                        <span>{ week_badge }</span>
                        <span class="dim">{"·"}</span>
                        <span style="color:#aeaeb2;">{ &week.quarter }</span>
                        <span class="dim">{"·"}</span>
                        <span class="text-soft">{ queue.load.badge() }</span>
                    </button>

                    {if props.status == RoadmapStatus::PreflightEarly {
                        html! {
                            <span class="tag-badge subtle">{"Starts 30 Dec (ready early)"}</span>
                        }
                    } else {
                        html! {}
                    }}

                    {if gate_pending {
                        let gate_title = week.gate.as_ref().map(|g| g.title.as_str()).unwrap_or("Gate");
                        html! {
                            <button r#type="button" class="chip-btn solid" onclick={on_open_review}>
                                { icons::alert_triangle(12) }
                                { gate_title }
                            </button>
                        }
                    } else {
                        html! {}
                    }}

                    {if props.due_reviews.pending_count > 0 {
                        let suffix = if props.due_reviews.pending_count == 1 { "" } else { "s" };
                        html! {
                            <button r#type="button" class="chip-btn" onclick={on_open_review_2}>
                                { format!("{} review{suffix} due", props.due_reviews.pending_count) }
                                { icons::arrow_right(12) }
                            </button>
                        }
                    } else {
                        html! {}
                    }}

                    <button
                        r#type="button"
                        class={classes!("chip-btn", "tabular-nums", if over_budget { "over" } else { "muted-pill" })}
                        onclick={on_open_finance}
                    >
                        { format!("₹{} / ₹{} mo", format_inr(props.month_expense_inr), format_inr(MONTHLY_BUDGET_CAP_INR as f64)) }
                    </button>
                </div>

                <div class="tier-group" role="group" aria-label="Weekly capacity tier">
                    {for tiers.iter().map(|&tier| {
                        let active = queue.tier == tier;
                        let wk = week.week_key.clone();
                        let cb = props.on_select_tier.clone();
                        let onclick = Callback::from(move |_: MouseEvent| cb.emit((wk.clone(), tier)));
                        html! {
                            <button
                                r#type="button"
                                class={classes!("tier-pill", active.then_some("active"))}
                                {onclick}
                            >
                                { format!("{} ({}h)", tier.short_label(), week.hours.for_tier(tier)) }
                            </button>
                        }
                    })}
                </div>
            </div>

            <div style="margin-top:16px;display:flex;flex-wrap:wrap;align-items:baseline;justify-content:space-between;gap:8px;">
                <div style="min-width:0;flex:1;">
                    <div class="field-label" style="margin:0;font-size:11px;letter-spacing:0.08em;">
                        { format!(
                            "Today's Mission · {}/{} done this week",
                            queue.completed_tasks.len(),
                            queue.total_tier_tasks
                        ) }
                    </div>
                    <p style="margin:4px 0 0;font-size:13.5px;color:#aeaeb2;">{ &week.objective }</p>
                </div>
                {if queue.backlog_count > 0 {
                    html! {
                        <span class="tag-badge subtle tabular-nums">
                            { format!("{} backlog in priority order", queue.backlog_count) }
                        </span>
                    }
                } else {
                    html! {}
                }}
            </div>

            {match primary {
                Some(item) => {
                    let task = &item.task;
                    let bucket_label = match item.bucket {
                        TaskBucket::Backlog => format!("Backlog · {}", item.day_label),
                        TaskBucket::Today => format!("Today · {}", item.day_label),
                        TaskBucket::Upcoming => format!("Up Next · {}", item.day_label),
                    };
                    let on_start = {
                        let cb = props.on_start_task_shift.clone();
                        let dept = task.department_id;
                        let obj = format!("[{}] {}", task.project_tag.as_str(), task.title);
                        let tid = task.id.clone();
                        Callback::from(move |_: MouseEvent| cb.emit((dept, obj.clone(), tid.clone())))
                    };
                    let on_done = {
                        let cb = props.on_toggle_task.clone();
                        let wk = week.week_key.clone();
                        let tid = task.id.clone();
                        Callback::from(move |_: MouseEvent| cb.emit((wk.clone(), tid.clone(), Some(true))))
                    };
                    let on_skip = {
                        let cb = props.on_skip_task.clone();
                        let wk = week.week_key.clone();
                        let tid = task.id.clone();
                        Callback::from(move |_: MouseEvent| cb.emit((wk.clone(), tid.clone())))
                    };

                    html! {
                        <div class="mission-spotlight">
                            <div style="min-width:0;flex:1;">
                                <div class="badge-row" style="gap:6px;">
                                    <span class="tag-badge inverted">{ format!("P{}", task.priority) }</span>
                                    <span class="tag-badge outline">{ bucket_label }</span>
                                    <span class="tag-badge subtle">{ format!("[{}]", task.project_tag.as_str()) }</span>
                                    <span class="muted" style="font-size:11.5px;">{ task.department_id.name() }</span>
                                    <span class="muted" style="display:inline-flex;align-items:center;gap:4px;font-size:11.5px;">
                                        { icons::clock_icon(12) }
                                        { format!("{}m", task.estimated_minutes) }
                                    </span>
                                </div>

                                <h2 class="mission-title">{ &task.title }</h2>

                                {if let Some(ref dw) = task.done_when {
                                    html! {
                                        <p class="muted" style="margin:4px 0 0;font-size:12.5px;">
                                            {"Done when: "}
                                            <span style="color:#c7c7cc;">{ dw }</span>
                                        </p>
                                    }
                                } else {
                                    html! {}
                                }}

                                {if let Some(ref url) = task.resource_url {
                                    html! {
                                        <a href={url.clone()} target="_blank" rel="noopener noreferrer" class="task-link">
                                            {"Open resource"}
                                            { icons::external_link(12) }
                                        </a>
                                    }
                                } else {
                                    html! {}
                                }}
                            </div>

                            <div class="btn-group" style="flex-shrink:0;">
                                <button
                                    r#type="button"
                                    class="oled-btn-primary"
                                    disabled={props.has_active_shift}
                                    onclick={on_start}
                                >
                                    { icons::play(14) }
                                    {if props.has_active_shift { "Shift Running" } else { "Start Shift" }}
                                </button>
                                <button r#type="button" class="oled-btn-secondary compact" onclick={on_done}>
                                    { icons::check(14, 2.2) }
                                    {"Done"}
                                </button>
                                <button
                                    r#type="button"
                                    class="skip-circle-btn"
                                    aria-label="Skip task for this week"
                                    title="Defer / skip"
                                    onclick={on_skip}
                                >
                                    { icons::skip_forward(14) }
                                </button>
                            </div>
                        </div>
                    }
                }
                None => html! {
                    <div class="inset-box" style="margin-top:16px;text-align:center;padding:20px;">
                        <p class="fw-600" style="margin:0;font-size:15px;">
                            { format!("All {} tasks for this week are cleared.", queue.tier.as_str()) }
                        </p>
                        <p class="muted" style="margin:4px 0 0;font-size:12.5px;">
                            { format!("Deliverable: {}. Log your review or protect your rest.", week.deliverable) }
                        </p>
                        <div style="margin-top:12px;">
                            <button r#type="button" class="oled-btn-primary compact" onclick={on_open_review_3}>
                                {"Open Review"}
                            </button>
                        </div>
                    </div>
                },
            }}

            <div class="queue-footer">
                <button
                    r#type="button"
                    class="oled-btn-ghost"
                    style="padding:4px 8px;font-size:12px;color:#aeaeb2;"
                    onclick={on_toggle_expand}
                >
                    {if *expanded { icons::chevron_up(14) } else { icons::chevron_down(14) }}
                    { format!(
                        "{} full week queue ({remaining_total} remaining)",
                        if *expanded { "Hide" } else { "Show" }
                    ) }
                </button>

                <div class="btn-group" style="gap:12px;">
                    {if queue.tier != CapacityTier::Low {
                        html! {
                            <button
                                r#type="button"
                                class="task-link"
                                style="margin:0;color:#8e8e93;"
                                title={week.fallback.clone()}
                                onclick={on_collapse}
                            >
                                {"Week collapsing? Switch to fallback"}
                            </button>
                        }
                    } else {
                        html! {}
                    }}
                    <span class="dim" style="font-size:11.5px;">
                        {"College 9am–4:30pm · CSE 2h · 9–11pm protected"}
                    </span>
                </div>
            </div>

            {if *expanded {
                html! {
                    <div class="section-divider form-stack tight" style="margin-top:14px;padding-top:14px;">
                        {for combined_queue.iter().map(|item| {
                            let task = &item.task;
                            let bucket_txt = match item.bucket {
                                TaskBucket::Backlog => format!("Backlog ({})", item.day_label),
                                TaskBucket::Today => format!("Today ({})", item.day_label),
                                TaskBucket::Upcoming => item.day_label.to_string(),
                            };
                            let on_done = {
                                let cb = props.on_toggle_task.clone();
                                let wk = week.week_key.clone();
                                let tid = task.id.clone();
                                Callback::from(move |_: MouseEvent| cb.emit((wk.clone(), tid.clone(), Some(true))))
                            };
                            let on_start = {
                                let cb = props.on_start_task_shift.clone();
                                let dept = task.department_id;
                                let obj = format!("[{}] {}", task.project_tag.as_str(), task.title);
                                let tid = task.id.clone();
                                Callback::from(move |_: MouseEvent| cb.emit((dept, obj.clone(), tid.clone())))
                            };
                            html! {
                                <div key={task.id.clone()} class="queue-row">
                                    <div style="display:flex;align-items:flex-start;gap:10px;min-width:0;flex:1;">
                                        <button
                                            r#type="button"
                                            class="queue-check-btn"
                                            aria-label={format!("Mark {} complete", task.title)}
                                            onclick={on_done}
                                        >
                                            { icons::check(12, 2.5) }
                                        </button>
                                        <div style="min-width:0;">
                                            <div class="muted" style="display:flex;flex-wrap:wrap;gap:6px;font-size:11px;align-items:center;">
                                                <span class="tag-badge">{ format!("P{}", task.priority) }</span>
                                                <span>{ bucket_txt }</span>
                                                <span class="dim">{"·"}</span>
                                                <span style="color:#aeaeb2;">{ format!("[{}]", task.project_tag.as_str()) }</span>
                                                <span class="dim">{"·"}</span>
                                                <span>{ format!("{} · {}m", task.department_id.short_name(), task.estimated_minutes) }</span>
                                            </div>
                                            <p style="margin:3px 0 0;font-size:13.5px;font-weight:500;">{ &task.title }</p>
                                        </div>
                                    </div>

                                    <button
                                        r#type="button"
                                        class="oled-btn-secondary compact"
                                        disabled={props.has_active_shift}
                                        onclick={on_start}
                                    >
                                        { icons::play(12) }
                                        {"Start"}
                                    </button>
                                </div>
                            }
                        })}

                        {if !queue.completed_tasks.is_empty() {
                            html! {
                                <div style="padding-top:4px;">
                                    <div class="field-label" style="margin-bottom:6px;font-size:11px;color:#6e6e73;">
                                        { format!("Completed this week ({})", queue.completed_tasks.len()) }
                                    </div>
                                    <div class="form-stack" style="gap:6px;">
                                        {for queue.completed_tasks.iter().map(|task| {
                                            let on_undo = {
                                                let cb = props.on_toggle_task.clone();
                                                let wk = week.week_key.clone();
                                                let tid = task.id.clone();
                                                Callback::from(move |_: MouseEvent| cb.emit((wk.clone(), tid.clone(), Some(false))))
                                            };
                                            html! {
                                                <div key={task.id.clone()} class="inset-box" style="padding:8px 12px;display:flex;align-items:center;justify-content:space-between;gap:8px;background:#0b0b0d;">
                                                    <div style="display:flex;align-items:center;gap:8px;min-width:0;">
                                                        { icons::check(13, 2.5) }
                                                        <span class="truncate line-through" style="font-size:12.5px;">{ &task.title }</span>
                                                    </div>
                                                    <button r#type="button" class="dim" style="font-size:11px;flex-shrink:0;" onclick={on_undo}>
                                                        {"Undo"}
                                                    </button>
                                                </div>
                                            }
                                        })}
                                    </div>
                                </div>
                            }
                        } else {
                            html! {}
                        }}

                        <div class="inset-box muted" style="font-size:12px;padding:10px 14px;background:#0d0d10;">
                            <strong class="text-soft">{"Collapse Fallback: "}</strong>
                            { &week.fallback }
                        </div>
                    </div>
                }
            } else {
                html! {}
            }}
        </section>
    }
}
