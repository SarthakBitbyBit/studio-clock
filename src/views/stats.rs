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
    pub now_ms: i64,
    pub on_open_settings: Callback<()>,
}

#[function_component(StatsView)]
pub fn stats_view(props: &StatsViewProps) -> Html {
    let range = use_state(|| StatsRange::Week);
    let data = &props.data;
    let now_ms = props.now_ms;

    let filtered = filter_shifts_by_range(&data.shifts, *range, now_ms);
    let total_ms = sum_duration_ms(&filtered);
    let weekly_goal_ms = (data.settings.weekly_goal_hours.max(0.5)) * 3_600_000.0;
    let week_shifts = filter_shifts_by_range(&data.shifts, StatsRange::Week, now_ms);
    let week_ms = sum_duration_ms(&week_shifts);
    let week_goal_pct = ((week_ms as f64 / weekly_goal_ms) * 100.0)
        .round()
        .clamp(0.0, 100.0) as u32;

    let goal_mult = if *range == StatsRange::Last30Days {
        30.0 / 7.0
    } else {
        1.0
    };
    let splits = compute_department_splits(&filtered, &data.settings, goal_mult);
    let outcomes = compute_outcome_summary(&filtered);

    let target_ratios = splits
        .iter()
        .map(|s| format_number_compact(s.target_pct))
        .collect::<Vec<_>>()
        .join(" / ");

    let ranges = [
        StatsRange::Week,
        StatsRange::Last7Days,
        StatsRange::Last30Days,
        StatsRange::All,
    ];

    let on_edit_targets = {
        let cb = props.on_open_settings.clone();
        Callback::from(move |_: MouseEvent| cb.emit(()))
    };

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
                                r#type="button"
                                class={classes!("range-pill", active.then_some("active"))}
                                {onclick}
                            >
                                { opt.label() }
                            </button>
                        }
                    })}
                </div>

                <button r#type="button" class="oled-btn-ghost" onclick={on_edit_targets}>
                    {"Edit targets"}
                </button>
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
                    <div class="field-label" style="margin:0;">{"This Week vs Goal"}</div>
                    <div class="hero-number-row" style="margin-top:12px;padding-right:0;">
                        <span class="hero-number metric tabular-nums">{ format_hours_number(week_ms) }</span>
                        <span class="hero-unit sm tabular-nums">
                            { format!("/ {} hrs", format_number_compact(data.settings.weekly_goal_hours)) }
                        </span>
                    </div>
                    <div class="progress-track">
                        <div class="progress-fill" style={format!("width:{week_goal_pct}%;")} />
                    </div>
                </div>
            </div>

            // Department split actual vs target bars
            <section class="bento-card panel-pad">
                <div style="display:flex;flex-wrap:wrap;align-items:flex-end;justify-content:space-between;gap:8px;margin-bottom:20px;">
                    <div>
                        <h2 class="cal-title">{"Department Split"}</h2>
                        <p class="muted" style="margin:2px 0 0;font-size:13px;">
                            {"Actual share vs. target split (white bar = actual, vertical marker = target)"}
                        </p>
                    </div>
                    <span class="dim tabular-nums text-xs">{ target_ratios }</span>
                </div>

                {if filtered.is_empty() {
                    html! {
                        <div class="empty-dashed">
                            <p class="text-soft fw-600" style="margin:0;font-size:14px;">
                                {"No shifts in this timeframe"}
                            </p>
                            <p class="dim" style="margin:4px 0 0;font-size:12.5px;">
                                {"Log your first shift to compare actual time against your department targets."}
                            </p>
                        </div>
                    }
                } else {
                    html! {
                        <div class="form-stack">
                            {for splits.iter().map(|split| {
                                let actual_r = split.actual_pct.round() as i64;
                                let delta_r = split.delta_pct.round() as i64;
                                let delta_str = if delta_r > 0 {
                                    format!("+{delta_r}%")
                                } else {
                                    format!("{delta_r}%")
                                };
                                let fill_w = split.actual_pct.clamp(0.0, 100.0);
                                let marker_l = split.target_pct.clamp(0.0, 100.0);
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
                                                <span class="muted" style="margin-left:6px;font-size:12.5px;">
                                                    { format!("/ {}% ({delta_str})", format_number_compact(split.target_pct)) }
                                                </span>
                                            </div>
                                        </div>

                                        <div class="split-bar-track">
                                            <div class="split-bar-fill" style={format!("width:{fill_w:.2}%;")} />
                                            <div
                                                class="split-bar-marker"
                                                style={format!("left:calc({marker_l:.2}% - 1px);")}
                                                aria-hidden="true"
                                            />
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
