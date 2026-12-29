use yew::prelude::*;

use crate::icons;
use crate::roadmap_engine::{DailyTaskQueue, RoadmapStatus, TaskBucket};
use crate::types::{CapacityTier, DepartmentId, RoadmapWeek, RoadmapWeekProgress};

#[derive(Properties, PartialEq)]
pub struct TodaysMissionCardProps {
    pub week: RoadmapWeek,
    pub status: RoadmapStatus,
    pub progress: Option<RoadmapWeekProgress>,
    pub queue: DailyTaskQueue,
    pub has_active_shift: bool,
    pub on_start_task_shift: Callback<(DepartmentId, String, String)>,
    pub on_toggle_task: Callback<(String, String, Option<bool>)>,
    pub on_skip_task: Callback<(String, String)>,
    pub on_select_tier: Callback<(String, CapacityTier)>,
    pub on_collapse_fallback: Callback<String>,
    pub on_open_review: Callback<()>,
    pub on_open_roadmap: Callback<()>,
}

#[function_component(TodaysMissionCard)]
pub fn todays_mission_card(props: &TodaysMissionCardProps) -> Html {
    let expanded = use_state(|| false);
    let week = &props.week;
    let queue = &props.queue;
    let primary = queue.primary_task.as_ref();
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
        <section class="bento-card mission-card" aria-label="Today's Mission">
            <div class="mission-top-strip">
                <div class="badge-row">
                    <button type="button" class="chip-btn" onclick={on_open_roadmap}>
                        <span>{ week_badge }</span>
                        <span class="dim">{"·"}</span>
                        <span style="color:#aeaeb2;">{ &week.quarter }</span>
                        <span class="dim">{"·"}</span>
                        <span class="text-soft">{ queue.load.badge() }</span>
                    </button>

                    {if props.status == RoadmapStatus::PreflightEarly {
                        html! {
                            <span class="tag-badge subtle">{"Starts 30 Dec"}</span>
                        }
                    } else {
                        html! {}
                    }}

                    {if gate_pending {
                        let gate_title = week.gate.as_ref().map(|g| g.title.as_str()).unwrap_or("Gate");
                        html! {
                            <button type="button" class="chip-btn solid" onclick={on_open_review}>
                                { icons::alert_triangle(12) }
                                { gate_title }
                            </button>
                        }
                    } else {
                        html! {}
                    }}
                </div>

                <div class="tier-group" role="group" aria-label="Weekly capacity tier">
                    {for tiers.iter().map(|&tier| {
                        let active = queue.tier == tier;
                        let wk = week.week_key.clone();
                        let cb = props.on_select_tier.clone();
                        let onclick = Callback::from(move |_: MouseEvent| cb.emit((wk.clone(), tier)));
                        html! {
                            <button
                                type="button"
                                class={classes!("tier-pill", active.then_some("active"))}
                                {onclick}
                            >
                                { format!("{} ({}h)", tier.short_label(), week.hours.for_tier(tier)) }
                            </button>
                        }
                    })}
                </div>
            </div>

            <div class="field-label" style="margin:16px 0 0;font-size:11px;letter-spacing:0.08em;">
                {"Today's Mission"}
            </div>

            {match primary {
                Some(item) => {
                    let task = &item.task;
                    let day_text = match item.bucket {
                        TaskBucket::Backlog => format!("Due · {}", item.day_label),
                        TaskBucket::Today => format!("Today · {}", item.day_label),
                        TaskBucket::Upcoming => item.day_label.to_string(),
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
                        <div class="mission-spotlight" style="margin-top:8px;">
                            <div style="min-width:0;flex:1;">
                                <div class="badge-row" style="gap:8px;align-items:center;">
                                    <span class="tag-badge outline" style="text-transform:none;letter-spacing:0;font-size:11.5px;color:#ffffff;">
                                        { task.department_id.name() }
                                    </span>
                                    <span class={classes!(
                                        "tag-badge",
                                        if item.bucket == TaskBucket::Backlog { "inverted" } else { "subtle" }
                                    )} style="font-size:11px;">
                                        { day_text }
                                    </span>
                                    <span class="muted tabular-nums" style="display:inline-flex;align-items:center;gap:4px;font-size:11.5px;">
                                        { icons::clock_icon(12) }
                                        { format!("{}m", task.estimated_minutes) }
                                    </span>
                                </div>

                                <h2 class="mission-title">{ &task.title }</h2>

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
                                    type="button"
                                    class="oled-btn-primary"
                                    disabled={props.has_active_shift}
                                    onclick={on_start}
                                >
                                    { icons::play(14) }
                                    {if props.has_active_shift { "Shift Running" } else { "Start Shift" }}
                                </button>
                                <button type="button" class="oled-btn-secondary compact" onclick={on_done}>
                                    { icons::check(14, 2.2) }
                                    {"Done"}
                                </button>
                                <button
                                    type="button"
                                    class="skip-circle-btn"
                                    aria-label="Defer task"
                                    title="Defer task"
                                    onclick={on_skip}
                                >
                                    { icons::skip_forward(14) }
                                </button>
                            </div>
                        </div>
                    }
                }
                None => html! {
                    <div class="inset-box" style="margin-top:8px;text-align:center;padding:20px;">
                        <p class="fw-600" style="margin:0;font-size:15px;">
                            { format!("All {} tasks for this week are cleared.", queue.tier.as_str()) }
                        </p>
                        <div style="margin-top:12px;">
                            <button type="button" class="oled-btn-primary compact" onclick={on_open_review_2}>
                                {"Open Review"}
                            </button>
                        </div>
                    </div>
                },
            }}

            <div class="queue-footer">
                <button
                    type="button"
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

                {if queue.tier != CapacityTier::Low {
                    html! {
                        <button
                            type="button"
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
            </div>

            {if *expanded {
                html! {
                    <div class="section-divider form-stack tight" style="margin-top:14px;padding-top:14px;">
                        {for combined_queue.iter().map(|item| {
                            let task = &item.task;
                            let bucket_txt = match item.bucket {
                                TaskBucket::Backlog => format!("Due · {}", item.day_label),
                                TaskBucket::Today => format!("Today · {}", item.day_label),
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
                                            type="button"
                                            class="queue-check-btn"
                                            aria-label={format!("Mark {} complete", task.title)}
                                            onclick={on_done}
                                        >
                                            { icons::check(12, 2.5) }
                                        </button>
                                        <div style="min-width:0;">
                                            <div class="muted" style="display:flex;flex-wrap:wrap;gap:6px;font-size:11px;align-items:center;">
                                                <span style="color:#d1d1d6;font-weight:600;">{ task.department_id.name() }</span>
                                                <span class="dim">{"·"}</span>
                                                <span>{ bucket_txt }</span>
                                                <span class="dim">{"·"}</span>
                                                <span>{ format!("{}m", task.estimated_minutes) }</span>
                                            </div>
                                            <p style="margin:3px 0 0;font-size:13.5px;font-weight:500;">{ &task.title }</p>
                                        </div>
                                    </div>

                                    <button
                                        type="button"
                                        class="oled-btn-secondary compact"
                                        disabled={props.has_active_shift}
                                        onclick={on_start}
                                    >
                                        { icons::play(12) }
                                        {"Start Shift"}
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
                                                    <button type="button" class="dim" style="font-size:11px;flex-shrink:0;" onclick={on_undo}>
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
