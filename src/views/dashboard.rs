use yew::prelude::*;

use crate::components::heatmap::Heatmap;
use crate::components::ring::Ring;
use crate::components::todays_mission_card::TodaysMissionCard;
use crate::date::{
    format_hours_number, format_number_compact, format_relative_time, get_friday_due_label,
    get_monday_week_key_from_ms, to_date_key,
};
use crate::icons;
use crate::roadmap_engine::{
    get_current_roadmap_week, get_due_reviews, get_month_key_from_week, get_todays_task_queue,
    summarize_month_finance,
};
use crate::stats::{
    build_daily_shift_map, compute_department_splits, filter_shifts_by_range,
    get_latest_shift_timestamp, sum_duration_ms, DepartmentSplit, StatsRange,
};
use crate::types::{
    CapacityTier, CustomMetric, DepartmentId, RoadmapPack, StudioDataSnapshot,
};

#[derive(Properties, PartialEq)]
pub struct DashboardViewProps {
    pub data: StudioDataSnapshot,
    pub roadmap_pack: Option<RoadmapPack>,
    pub now_ms: i64,
    pub on_start_dept_shift: Callback<DepartmentId>,
    pub on_start_task_shift: Callback<(DepartmentId, String, String)>,
    pub on_toggle_roadmap_task: Callback<(String, String, Option<bool>)>,
    pub on_skip_roadmap_task: Callback<(String, String)>,
    pub on_select_week_tier: Callback<(String, CapacityTier)>,
    pub on_collapse_week_fallback: Callback<String>,
    pub on_edit_dept_target: Callback<DepartmentId>,
    pub on_edit_hours_card: Callback<()>,
    pub on_edit_friday_lock: Callback<()>,
    pub on_toggle_friday_shipped: Callback<String>,
    pub on_open_settings: Callback<()>,
    pub on_open_review: Callback<()>,
    pub on_open_roadmap: Callback<()>,
    pub on_open_finance: Callback<()>,
    pub on_add_custom_metric: Callback<()>,
    pub on_open_custom_metric: Callback<CustomMetric>,
    pub on_select_heatmap_date: Callback<String>,
}

fn render_dept_card(
    split: &DepartmentSplit,
    order_class: &'static str,
    on_start: &Callback<DepartmentId>,
    on_edit_target: &Callback<DepartmentId>,
) -> Html {
    let dept = split.department_id;
    let start_cb = {
        let on_start = on_start.clone();
        Callback::from(move |_: MouseEvent| on_start.emit(dept))
    };
    let edit_cb = {
        let on_edit_target = on_edit_target.clone();
        Callback::from(move |_: MouseEvent| on_edit_target.emit(dept))
    };
    let target_text = format!("Target {}%", format_number_compact(split.target_pct));

    html! {
        <div key={dept.as_str()} class={classes!("bento-card-interactive", "sq-card", order_class)}>
            <button
                r#type="button"
                class="sq-card-btn"
                aria-label={format!("Start {} shift", dept.name())}
                onclick={start_cb}
            >
                <Ring
                    progress={split.progress_ratio}
                    value={AttrValue::from(split.shift_count.to_string())}
                    size={64}
                    stroke_width={4.2}
                />

                <div class="card-meta">
                    <div class="card-title">{ dept.name() }</div>
                    <div class="card-subtitle tabular-nums">{ target_text }</div>
                </div>
            </button>

            <button
                r#type="button"
                class="card-sliders-btn"
                aria-label={format!("Edit {} target", dept.name())}
                title={format!("Edit {} target", dept.name())}
                onclick={edit_cb}
            >
                { icons::sliders_horizontal(17, 1.85) }
            </button>
        </div>
    }
}

#[function_component(DashboardView)]
pub fn dashboard_view(props: &DashboardViewProps) -> Html {
    let data = &props.data;
    let now_ms = props.now_ms;
    let week_key = get_monday_week_key_from_ms(now_ms);
    let current_lock = data.weekly_locks.get(&week_key);

    let roadmap_resolution = props
        .roadmap_pack
        .as_ref()
        .and_then(|pack| get_current_roadmap_week(&pack.weeks, now_ms));

    let week_shifts = filter_shifts_by_range(&data.shifts, StatsRange::Week, now_ms);
    let last_7_shifts = filter_shifts_by_range(&data.shifts, StatsRange::Last7Days, now_ms);
    let hours_range = data.settings.hours_card_range;
    let hours_shifts = filter_shifts_by_range(
        &data.shifts,
        StatsRange::from_hours_range(hours_range),
        now_ms,
    );

    let hours_ms = sum_duration_ms(&hours_shifts);
    let week_ms = sum_duration_ms(&week_shifts);
    let last_7_ms = sum_duration_ms(&last_7_shifts);

    let (mission_html, effective_goal_hours, goal_title, suggested_deliverable) =
        match roadmap_resolution {
            Some(res) => {
                let wk_prog = data.roadmap_progress.get(&res.week.week_key).cloned();
                let queue = get_todays_task_queue(&res.week, wk_prog.as_ref(), now_ms);
                let due_reviews = get_due_reviews(
                    Some(&res.week),
                    wk_prog.as_ref(),
                    &data.daily_check_ins,
                    &data.reviews,
                    &data.structured_reviews,
                    now_ms,
                );
                let today_key = to_date_key(now_ms);
                let month_key = if today_key.len() >= 7 {
                    today_key[..7].to_string()
                } else {
                    get_month_key_from_week(&res.week)
                };
                let (month_exp, _) = summarize_month_finance(&data.finance_entries, &month_key);
                let eff_goal = if queue.target_hours > 0.0 {
                    queue.target_hours
                } else {
                    data.settings.weekly_goal_hours
                };
                let title = format!("Weekly goal ({})", queue.tier.as_str());
                let deliverable = res.week.deliverable.clone();

                let card = html! {
                    <TodaysMissionCard
                        week={res.week}
                        status={res.status}
                        progress={wk_prog}
                        queue={queue}
                        due_reviews={due_reviews}
                        month_expense_inr={month_exp}
                        has_active_shift={data.active_shift.is_some()}
                        on_start_task_shift={props.on_start_task_shift.clone()}
                        on_toggle_task={props.on_toggle_roadmap_task.clone()}
                        on_skip_task={props.on_skip_roadmap_task.clone()}
                        on_select_tier={props.on_select_week_tier.clone()}
                        on_collapse_fallback={props.on_collapse_week_fallback.clone()}
                        on_open_review={props.on_open_review.clone()}
                        on_open_roadmap={props.on_open_roadmap.clone()}
                        on_open_finance={props.on_open_finance.clone()}
                    />
                };
                (card, eff_goal, title, Some(deliverable))
            }
            None => {
                let on_import = {
                    let cb = props.on_open_settings.clone();
                    Callback::from(move |_: MouseEvent| cb.emit(()))
                };
                let card = html! {
                    <section class="bento-card mission-card" aria-label="Private roadmap status">
                        <div style="display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:14px;">
                            <div style="min-width:0;flex:1;">
                                <div class="field-label" style="margin:0;display:inline-flex;align-items:center;gap:6px;color:#d1d1d6;">
                                    { icons::lock_icon(13) }
                                    {"Private Roadmap Not Loaded"}
                                </div>
                                <p class="muted" style="margin:6px 0 0;font-size:13px;line-height:1.45;">
                                    {"Personal tasks are linked exclusively to your Google account. Sign in or import your private roadmap JSON in Settings to unlock Today's Mission, 104-Week Plan, and Career Hub seeds."}
                                </p>
                            </div>
                            <button r#type="button" class="oled-btn-primary compact" onclick={on_import}>
                                { icons::upload(14) }
                                {"Import Roadmap JSON"}
                            </button>
                        </div>
                    </section>
                };
                (card, data.settings.weekly_goal_hours, "Weekly goal".to_string(), None)
            }
        };

    let weekly_goal_ms = (effective_goal_hours.max(0.5)) * 3_600_000.0;
    let weekly_goal_pct = ((week_ms as f64 / weekly_goal_ms) * 100.0)
        .round()
        .clamp(0.0, 100.0) as u32;
    let latest_shift_at = get_latest_shift_timestamp(&data.shifts);
    let daily_map = build_daily_shift_map(&data.shifts);

    let week_splits = compute_department_splits(&week_shifts, &data.settings, 1.0);
    let writers_split = &week_splits[0];
    let other_splits = &week_splits[1..];
    let order_classes = ["order-5", "order-6", "order-7"];

    let is_shipped = current_lock.map(|l| l.shipped).unwrap_or(false);
    let shipped_at = current_lock.and_then(|l| l.shipped_at);
    let friday_title = current_lock
        .map(|l| l.title.trim())
        .filter(|t| !t.is_empty())
        .map(|t| t.to_string())
        .or(suggested_deliverable)
        .unwrap_or_else(|| "Friday Lock".to_string());
    let friday_subtitle = get_friday_due_label(&week_key, is_shipped, shipped_at, now_ms);
    let week_progress_ratio = if is_shipped {
        1.0
    } else {
        (week_ms as f64 / weekly_goal_ms).clamp(0.0, 1.0)
    };

    let on_hours_click = {
        let cb = props.on_edit_hours_card.clone();
        Callback::from(move |_: MouseEvent| cb.emit(()))
    };
    let on_hours_sliders = on_hours_click.clone();
    let on_toggle_shipped = {
        let cb = props.on_toggle_friday_shipped.clone();
        let wk = week_key.clone();
        Callback::from(move |_: MouseEvent| cb.emit(wk.clone()))
    };
    let on_toggle_shipped_btn = on_toggle_shipped.clone();
    let on_edit_lock = {
        let cb = props.on_edit_friday_lock.clone();
        Callback::from(move |_: MouseEvent| cb.emit(()))
    };
    let on_edit_lock_btn = on_edit_lock.clone();
    let on_goal_settings = {
        let cb = props.on_open_settings.clone();
        Callback::from(move |_: MouseEvent| cb.emit(()))
    };
    let on_add_metric = {
        let cb = props.on_add_custom_metric.clone();
        Callback::from(move |_: MouseEvent| cb.emit(()))
    };

    let fill_style = format!("width:{weekly_goal_pct}%;");
    let fill_class = classes!(
        "goal-card-fill",
        (weekly_goal_pct > 0 && weekly_goal_pct < 100).then_some("has-edge"),
    );

    html! {
        <div class="dashboard-stack">
            { mission_html }

            <div class="dashboard-grid">
                // Row 1, Card 1: Writers' Room
                { render_dept_card(writers_split, "order-1", &props.on_start_dept_shift, &props.on_edit_dept_target) }

                // Row 1, Card 2: Hours logged
                <div class="bento-card-interactive sq-card order-2">
                    <button
                        r#type="button"
                        class="sq-card-btn"
                        aria-label="Change hours logged timeframe"
                        onclick={on_hours_click}
                    >
                        <div class="hero-number-row">
                            <span class="hero-number tabular-nums">{ format_hours_number(hours_ms) }</span>
                            <span class="hero-unit">{"hrs"}</span>
                        </div>

                        <div class="card-meta">
                            <div class="card-title">{ hours_range.label() }</div>
                            <div class="card-subtitle">{ format_relative_time(latest_shift_at, now_ms) }</div>
                        </div>
                    </button>

                    <button
                        r#type="button"
                        class="card-sliders-btn"
                        aria-label="Configure hours logged card"
                        title="Configure hours logged"
                        onclick={on_hours_sliders}
                    >
                        { icons::sliders_horizontal(17, 1.85) }
                    </button>
                </div>

                // Row 2: Full-width Hero Card (3-Month Heatmap + Friday Lock)
                <section class="bento-card hero-card order-3 span-2" aria-label="Consistency heatmap and Friday Lock">
                    <Heatmap
                        daily_map={daily_map}
                        now_ms={now_ms}
                        on_select_date={props.on_select_heatmap_date.clone()}
                    />

                    <div class="friday-lock-row">
                        <div class="friday-lock-left">
                            <button
                                r#type="button"
                                class="friday-ring-btn"
                                aria-label={if is_shipped { "Mark Friday Lock as unshipped" } else { "Mark Friday Lock as shipped" }}
                                title={if is_shipped { "Shipped (tap to undo)" } else { "Tap to mark shipped" }}
                                onclick={on_toggle_shipped}
                            >
                                <Ring
                                    progress={week_progress_ratio}
                                    value={AttrValue::from(week_shifts.len().to_string())}
                                    size={48}
                                    stroke_width={3.8}
                                />
                            </button>

                            <button r#type="button" class="friday-text-btn" onclick={on_edit_lock}>
                                <div class="card-title">{ friday_title }</div>
                                <div class="card-subtitle">{ friday_subtitle }</div>
                            </button>
                        </div>

                        <div class="friday-actions">
                            <button
                                r#type="button"
                                class={classes!("ship-toggle-btn", is_shipped.then_some("shipped"))}
                                aria-label={if is_shipped { "Shipped" } else { "Toggle shipped" }}
                                title={if is_shipped { "Shipped" } else { "Mark shipped" }}
                                onclick={on_toggle_shipped_btn}
                            >
                                { icons::check(16, 2.5) }
                            </button>

                            <button
                                r#type="button"
                                class="icon-ghost-btn"
                                aria-label="Edit Friday Lock"
                                title="Edit Friday Lock"
                                onclick={on_edit_lock_btn}
                            >
                                { icons::sliders_horizontal(17, 1.85) }
                            </button>
                        </div>
                    </div>
                </section>

                // Row 3: Split two-tone horizontal Weekly Goal progress card
                <div class="order-4 weekly-goal-wrap">
                    <div class="goal-card">
                        <div class={fill_class} style={fill_style} aria-hidden="true" />
                        <div class="goal-card-inner">
                            <div style="min-width:0;">
                                <div class="card-title">{ goal_title }</div>
                                <div class="card-subtitle tabular-nums">
                                    { format!(
                                        "This week · {weekly_goal_pct}% of {} hrs (7d: {}h)",
                                        format_number_compact(effective_goal_hours),
                                        format_hours_number(last_7_ms)
                                    ) }
                                </div>
                            </div>

                            <div class="goal-right">
                                <div class="goal-readout">
                                    <span class="goal-number tabular-nums">{ format_hours_number(week_ms) }</span>
                                    <span class="hero-unit sm">{"hrs"}</span>
                                </div>

                                <button
                                    r#type="button"
                                    class="icon-ghost-btn"
                                    aria-label="Edit weekly hour goal"
                                    title="Edit weekly hour goal"
                                    onclick={on_goal_settings}
                                >
                                    { icons::sliders_horizontal(17, 1.85) }
                                </button>
                            </div>
                        </div>
                    </div>
                </div>

                // Row 4: Remaining department ring cards
                {for other_splits.iter().enumerate().map(|(idx, split)| {
                    let order = order_classes.get(idx).copied().unwrap_or("order-7");
                    render_dept_card(split, order, &props.on_start_dept_shift, &props.on_edit_dept_target)
                })}

                // Custom tracked counters
                {for data.custom_metrics.iter().map(|metric| {
                    let m_open = metric.clone();
                    let m_edit = metric.clone();
                    let open_cb = {
                        let cb = props.on_open_custom_metric.clone();
                        Callback::from(move |_: MouseEvent| cb.emit(m_open.clone()))
                    };
                    let edit_cb = {
                        let cb = props.on_open_custom_metric.clone();
                        Callback::from(move |_: MouseEvent| cb.emit(m_edit.clone()))
                    };
                    let sub = if metric.updated_at > 0 {
                        format_relative_time(Some(metric.updated_at), now_ms)
                    } else {
                        "Tap to log".to_string()
                    };

                    html! {
                        <div key={metric.id.clone()} class="bento-card-interactive sq-card order-8">
                            <button
                                r#type="button"
                                class="sq-card-btn"
                                aria-label={format!("Log {}", metric.name)}
                                onclick={open_cb}
                            >
                                <div class="hero-number-row">
                                    <span class="hero-number metric tabular-nums">
                                        { format_number_compact(metric.value) }
                                    </span>
                                    {if !metric.unit.is_empty() {
                                        html! { <span class="hero-unit sm">{ &metric.unit }</span> }
                                    } else {
                                        html! {}
                                    }}
                                </div>

                                <div class="card-meta">
                                    <div class="card-title">{ &metric.name }</div>
                                    <div class="card-subtitle">{ sub }</div>
                                </div>
                            </button>

                            <button
                                r#type="button"
                                class="card-sliders-btn"
                                aria-label={format!("Edit {}", metric.name)}
                                title={format!("Edit {}", metric.name)}
                                onclick={edit_cb}
                            >
                                { icons::sliders_horizontal(17, 1.85) }
                            </button>
                        </div>
                    }
                })}

                // Dark square "+" tile to add custom tracked counters
                <button
                    r#type="button"
                    class="bento-add-tile order-9"
                    aria-label="Add custom counter"
                    title="Add custom counter"
                    onclick={on_add_metric}
                >
                    { icons::plus(56, 1.3) }
                </button>
            </div>
        </div>
    }
}
