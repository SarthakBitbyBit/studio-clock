use yew::prelude::*;

use crate::date::{format_hours_number, format_number_compact};
use crate::stats::{
    compute_department_splits, compute_outcome_summary, filter_shifts_by_range, sum_duration_ms,
    StatsRange,
};
use crate::types::StudioDataSnapshot;

#[derive(Properties, PartialEq)]
pub struct StatsViewProps {
    pub data: StudioDataSnapshot,
    pub active_week_hours: Option<f64>,
    pub now_ms: i64,
}

#[function_component(StatsView)]
pub fn stats_view(props: &StatsViewProps) -> Html {
    let range = use_state(|| StatsRange::Week);
    let data = &props.data;
    let now_ms = props.now_ms;

    let filtered = filter_shifts_by_range(&data.shifts, *range, now_ms);
    let total_ms = sum_duration_ms(&filtered);
    let week_shifts = filter_shifts_by_range(&data.shifts, StatsRange::Week, now_ms);
    let week_ms = sum_duration_ms(&week_shifts);

    let splits = compute_department_splits(&filtered, &data.settings, 1.0);
    let outcomes = compute_outcome_summary(&filtered);

    let ranges = [
        StatsRange::Week,
        StatsRange::Last7Days,
        StatsRange::Last30Days,
        StatsRange::All,
    ];

    let week_pct = props.active_week_hours.filter(|&h| h > 0.0).map(|h| {
        let goal_ms = h * 3_600_000.0;
        (((week_ms as f64 / goal_ms) * 100.0).round().clamp(0.0, 100.0) as u32, h)
    });

    html! {
        <div class="stats-stack">
            <div class="range-bar">
                <div class="range-pills">
                    {for ranges.iter().map(|&opt| {
                        let active = *range == opt;
                        let range = range.clone();
                        let onclick = Callback::from(move |_: MouseEvent| range.set(opt));
                        html! {
                            <button
                                type="button"
                                class={classes!("range-pill", active.then_some("active"))}
                                {onclick}
                            >
                                { opt.label() }
                            </button>
                        }
                    })}
                </div>
            </div>

            <div class="stats-top-grid">
                <div class="bento-card panel-pad">
                    <div class="field-label" style="margin:0;">{"Total Logged"}</div>
                    <div class="hero-number-row" style="margin-top:12px;padding-right:0;">
                        <span class="hero-number metric tabular-nums">{ format_hours_number(total_ms) }</span>
                        <span class="hero-unit sm">{"hrs"}</span>
                    </div>
                    <div class="muted tabular-nums" style="margin-top:8px;font-size:12.5px;">
                        { format!(
                            "{} {}",
                            filtered.len(),
                            if filtered.len() == 1 { "shift" } else { "shifts" }
                        ) }
                    </div>
                </div>

                <div class="bento-card panel-pad">
                    <div class="field-label" style="margin:0;">{"Completion Rate"}</div>
                    <div class="hero-number-row" style="margin-top:12px;padding-right:0;column-gap:3px;">
                        <span class="hero-number metric tabular-nums">
                            { format!("{}", outcomes.completion_rate.round() as i64) }
                        </span>
                        <span class="hero-unit sm">{"%"}</span>
                    </div>
                    <div class="muted tabular-nums" style="margin-top:8px;font-size:12.5px;">
                        { format!("{} yes · {} partial · {} no", outcomes.yes, outcomes.partial, outcomes.no) }
                    </div>
                </div>

                <div class="bento-card panel-pad stats-goal-card">
                    <div class="field-label" style="margin:0;">{"This Week"}</div>
                    <div class="hero-number-row" style="margin-top:12px;padding-right:0;">
                        <span class="hero-number metric tabular-nums">{ format_hours_number(week_ms) }</span>
                        {match week_pct {
                            Some((_, tier_hrs)) => html! {
                                <span class="hero-unit sm tabular-nums">
                                    { format!("/ {} hrs", format_number_compact(tier_hrs)) }
                                </span>
                            },
                            None => html! { <span class="hero-unit sm">{"hrs"}</span> },
                        }}
                    </div>
                    {if let Some((pct, _)) = week_pct {
                        html! {
                            <div class="progress-track">
                                <div class="progress-fill" style={format!("width:{pct}%;")} />
                            </div>
                        }
                    } else {
                        html! {
                            <div class="muted tabular-nums" style="margin-top:8px;font-size:12.5px;">
                                { format!(
                                    "{} {}",
                                    week_shifts.len(),
                                    if week_shifts.len() == 1 { "shift" } else { "shifts" }
                                ) }
                            </div>
                        }
                    }}
                </div>
            </div>

            // Actual time share across the 4 categories
            <section class="bento-card panel-pad">
                <div style="margin-bottom:20px;">
                    <h2 class="cal-title">{"Category Breakdown"}</h2>
                    <p class="muted" style="margin:2px 0 0;font-size:13px;">
                        {"Share of logged studio time across all 4 categories"}
                    </p>
                </div>

                {if filtered.is_empty() {
                    html! {
                        <div class="empty-dashed">
                            <p class="text-soft fw-600" style="margin:0;font-size:14px;">
                                {"No shifts in this timeframe"}
                            </p>
                            <p class="dim" style="margin:4px 0 0;font-size:12.5px;">
                                {"Log your first shift to see your time distribution."}
                            </p>
                        </div>
                    }
                } else {
                    html! {
                        <div class="form-stack">
                            {for splits.iter().map(|split| {
                                let actual_r = split.actual_pct.round() as i64;
                                let fill_w = split.actual_pct.clamp(0.0, 100.0);
                                let shift_word = if split.shift_count == 1 { "shift" } else { "shifts" };

                                html! {
                                    <div key={split.department_id.as_str()}>
                                        <div style="display:flex;align-items:baseline;justify-content:space-between;gap:12px;margin-bottom:8px;">
                                            <div style="min-width:0;">
                                                <span class="fw-600" style="font-size:15px;">
                                                    { split.department_id.name() }
                                                </span>
                                                <span class="muted tabular-nums" style="margin-left:8px;font-size:12.5px;">
                                                    { format!("{} hrs · {} {shift_word}", format_hours_number(split.total_ms), split.shift_count) }
                                                </span>
                                            </div>
                                            <div class="tabular-nums" style="flex-shrink:0;">
                                                <span style="font-size:15px;font-weight:700;">{ format!("{actual_r}%") }</span>
                                            </div>
                                        </div>

                                        <div class="split-bar-track">
                                            <div class="split-bar-fill" style={format!("width:{fill_w:.2}%;")} />
                                        </div>
                                    </div>
                                }
                            })}
                        </div>
                    }
                }}
            </section>

            // Custom output counters summary
            {if !data.custom_metrics.is_empty() {
                html! {
                    <section class="bento-card panel-pad">
                        <h2 class="cal-title" style="margin-bottom:16px;">{"Output Counters"}</h2>
                        <div class="counters-grid">
                            {for data.custom_metrics.iter().map(|m| {
                                html! {
                                    <div key={m.id.clone()} class="inset-box" style="padding:16px;">
                                        <div style="display:flex;align-items:baseline;gap:6px;">
                                            <span class="tabular-nums" style="font-size:28px;font-weight:700;line-height:1;">
                                                { format_number_compact(m.value) }
                                            </span>
                                            {if !m.unit.is_empty() {
                                                html! { <span class="muted" style="font-size:13px;">{ &m.unit }</span> }
                                            } else {
                                                html! {}
                                            }}
                                        </div>
                                        <div class="text-soft truncate" style="margin-top:8px;font-size:13.5px;">
                                            { &m.name }
                                        </div>
                                    </div>
                                }
                            })}
                        </div>
                    </section>
                }
            } else {
                html! {}
            }}
        </div>
    }
}
