use std::collections::BTreeMap;
use yew::prelude::*;

use crate::date::{
    format_duration_short, format_month_year, format_number_compact, format_short_date,
    get_month_calendar_cells, now_ms, parse_date_key, shift_year_month, to_date_key, WEEKDAY_SHORT,
};
use crate::icons;
use crate::stats::build_daily_shift_map;
use crate::types::{CustomMetric, Shift};

#[derive(Properties, PartialEq)]
pub struct CalendarViewProps {
    pub shifts: Vec<Shift>,
    pub custom_metrics: Vec<CustomMetric>,
    pub initial_selected_date: Option<String>,
    pub on_clear_initial_date: Callback<()>,
    pub on_edit_shift: Callback<Shift>,
    pub on_add_manual_shift: Callback<String>,
}

#[function_component(CalendarView)]
pub fn calendar_view(props: &CalendarViewProps) -> Html {
    let today_key = to_date_key(now_ms());
    let selected_date = use_state(|| {
        props
            .initial_selected_date
            .clone()
            .unwrap_or_else(|| today_key.clone())
    });
    let view_month = use_state(|| {
        let base = props
            .initial_selected_date
            .as_deref()
            .unwrap_or(today_key.as_str());
        let (y, m, _) = parse_date_key(base).unwrap_or((2026, 1, 1));
        (y, m)
    });

    {
        let selected_date = selected_date.clone();
        let view_month = view_month.clone();
        let on_clear = props.on_clear_initial_date.clone();
        use_effect_with(props.initial_selected_date.clone(), move |init| {
            if let Some(ref key) = init {
                if let Some((y, m, _)) = parse_date_key(key) {
                    selected_date.set(key.clone());
                    view_month.set((y, m));
                }
                on_clear.emit(());
            }
            || ()
        });
    }

    let daily_map = build_daily_shift_map(&props.shifts);
    let cells = get_month_calendar_cells(view_month.0, view_month.1, &today_key);
    let metric_map: BTreeMap<&str, &CustomMetric> = props
        .custom_metrics
        .iter()
        .map(|m| (m.id.as_str(), m))
        .collect();

    let day_summary = daily_map.get(&*selected_date);
    let day_shifts = day_summary.map(|s| s.shifts.as_slice()).unwrap_or(&[]);

    let on_today = {
        let view_month = view_month.clone();
        let selected_date = selected_date.clone();
        let today = today_key.clone();
        Callback::from(move |_: MouseEvent| {
            if let Some((y, m, _)) = parse_date_key(&today) {
                view_month.set((y, m));
            }
            selected_date.set(today.clone());
        })
    };

    let on_prev = {
        let view_month = view_month.clone();
        Callback::from(move |_: MouseEvent| {
            view_month.set(shift_year_month(view_month.0, view_month.1, -1));
        })
    };

    let on_next = {
        let view_month = view_month.clone();
        Callback::from(move |_: MouseEvent| {
            view_month.set(shift_year_month(view_month.0, view_month.1, 1));
        })
    };

    let on_log_shift = {
        let cb = props.on_add_manual_shift.clone();
        let key = (*selected_date).clone();
        Callback::from(move |_: MouseEvent| cb.emit(key.clone()))
    };

    let day_heading = if *selected_date == today_key {
        "Today".to_string()
    } else {
        format_short_date(&selected_date)
    };
    let day_sub = match day_summary {
        Some(s) if s.count > 0 => {
            let word = if s.count == 1 { "shift" } else { "shifts" };
            format!("{} {word} · {}", s.count, format_duration_short(s.total_ms))
        }
        _ => "No shifts logged".to_string(),
    };

    html! {
        <div class="calendar-layout">
            // Month calendar card
            <section class="bento-card panel-pad">
                <div class="cal-header">
                    <h2 class="cal-title">{ format_month_year(view_month.0, view_month.1) }</h2>
                    <div class="btn-group">
                        <button r#type="button" class="oled-btn-ghost" style="padding:4px 10px;font-size:12px;" onclick={on_today}>
                            {"Today"}
                        </button>
                        <button r#type="button" class="cal-nav-btn" aria-label="Previous month" onclick={on_prev}>
                            { icons::chevron_left(16) }
                        </button>
                        <button r#type="button" class="cal-nav-btn" aria-label="Next month" onclick={on_next}>
                            { icons::chevron_right(16) }
                        </button>
                    </div>
                </div>

                <div class="cal-weekdays">
                    {for WEEKDAY_SHORT.iter().map(|&wd| {
                        html! { <span class="cal-weekday">{ wd }</span> }
                    })}
                </div>

                <div class="cal-grid">
                    {for cells.iter().map(|cell| {
                        let has_shift = daily_map
                            .get(&cell.date_key)
                            .map(|s| s.count > 0)
                            .unwrap_or(false);
                        let is_selected = *selected_date == cell.date_key;
                        let key_clone = cell.date_key.clone();
                        let selected_date = selected_date.clone();
                        let view_month = view_month.clone();
                        let in_curr = cell.in_current_month;
                        let onclick = Callback::from(move |_: MouseEvent| {
                            selected_date.set(key_clone.clone());
                            if !in_curr {
                                if let Some((y, m, _)) = parse_date_key(&key_clone) {
                                    view_month.set((y, m));
                                }
                            }
                        });
                        let cls = classes!(
                            "cal-day-btn",
                            "tabular-nums",
                            (!in_curr && !is_selected).then_some("muted"),
                            (cell.is_today && !is_selected).then_some("today"),
                            is_selected.then_some("selected"),
                        );

                        html! {
                            <button key={cell.date_key.clone()} r#type="button" class={cls} {onclick}>
                                <span>{ cell.day }</span>
                                {if has_shift {
                                    html! { <span class="cal-dot" aria-hidden="true" /> }
                                } else {
                                    html! {}
                                }}
                            </button>
                        }
                    })}
                </div>
            </section>

            // Selected day shift list
            <section class="bento-card panel-pad" style="display:flex;flex-direction:column;">
                <div class="cal-header" style="align-items:flex-start;margin-bottom:16px;">
                    <div>
                        <h2 class="cal-title">{ day_heading }</h2>
                        <p class="muted tabular-nums" style="margin:2px 0 0;font-size:13px;">{ day_sub }</p>
                    </div>
                    <button r#type="button" class="oled-btn-secondary compact" onclick={on_log_shift}>
                        { icons::plus(14, 2.0) }
                        {"Log shift"}
                    </button>
                </div>

                {if day_shifts.is_empty() {
                    html! {
                        <div class="empty-dashed" style="flex:1;display:flex;flex-direction:column;justify-content:center;">
                            <p class="text-soft fw-600" style="margin:0;font-size:14px;">
                                { format!("No shifts on {}", format_short_date(&selected_date)) }
                            </p>
                            <p class="dim" style="margin:6px 0 0;font-size:12.5px;">
                                {"Start a live timer from Studio or log a completed shift manually."}
                            </p>
                        </div>
                    }
                } else {
                    html! {
                        <div class="form-stack tight">
                            {for day_shifts.iter().map(|shift| {
                                let shift_clone = shift.clone();
                                let on_edit = props.on_edit_shift.clone();
                                let edit_cb = Callback::from(move |_: MouseEvent| {
                                    on_edit.emit(shift_clone.clone());
                                });
                                let metric_badge = shift.output_metric_id.as_deref()
                                    .and_then(|mid| metric_map.get(mid).copied())
                                    .and_then(|m| shift.output_value.map(|v| (m, v)));

                                html! {
                                    <div key={shift.id.clone()} class="shift-row-card">
                                        <div style="min-width:0;flex:1;">
                                            <div class="muted" style="display:flex;flex-wrap:wrap;gap:6px;font-size:11.5px;">
                                                <span class="text-soft fw-600" style="text-transform:uppercase;letter-spacing:0.06em;">
                                                    { shift.department_id.name() }
                                                </span>
                                                <span>{"·"}</span>
                                                <span class="tabular-nums">{ format_duration_short(shift.duration_ms) }</span>
                                                <span>{"·"}</span>
                                                <span>{ shift.outcome.label() }</span>
                                            </div>
                                            <h3 style="margin:4px 0 0;font-size:15px;font-weight:600;letter-spacing:-0.015em;">
                                                { &shift.objective }
                                            </h3>
                                            {if !shift.wrap_note.is_empty() {
                                                html! {
                                                    <p class="muted" style="margin:4px 0 0;font-size:13px;line-height:1.45;">
                                                        { &shift.wrap_note }
                                                    </p>
                                                }
                                            } else {
                                                html! {}
                                            }}
                                            {if let Some((m, v)) = metric_badge {
                                                let unit = if m.unit.is_empty() { m.name.as_str() } else { m.unit.as_str() };
                                                html! {
                                                    <span class="output-pill tabular-nums">
                                                        { format!("+{} {unit}", format_number_compact(v)) }
                                                    </span>
                                                }
                                            } else {
                                                html! {}
                                            }}
                                        </div>

                                        <button
                                            r#type="button"
                                            class="icon-ghost-btn"
                                            aria-label={format!("Edit {}", shift.objective)}
                                            title="Edit shift"
                                            onclick={edit_cb}
                                        >
                                            { icons::edit_pencil(16) }
                                        </button>
                                    </div>
                                }
                            })}
                        </div>
                    }
                }}
            </section>
        </div>
    }
}
