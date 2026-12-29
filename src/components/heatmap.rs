use std::collections::BTreeMap;
use yew::prelude::*;

use crate::date::{format_duration_short, format_short_date, get_rolling_3_months, to_date_key};
use crate::roadmap_engine::count_month_active_days;
use crate::stats::DaySummary;

#[derive(Properties, PartialEq)]
pub struct HeatmapProps {
    pub daily_map: BTreeMap<String, DaySummary>,
    pub now_ms: i64,
    pub on_select_date: Callback<String>,
}

#[function_component(Heatmap)]
pub fn heatmap(props: &HeatmapProps) -> Html {
    let active_key = use_state(|| None::<String>);
    let today_key = to_date_key(props.now_ms);
    let (active_month_label, active_days) = count_month_active_days(&props.daily_map, props.now_ms);
    let day_word = if active_days == 1 { "day" } else { "days" };
    let months = use_memo(today_key.clone(), |key| {
        let approx_ms = crate::date::date_key_to_noon_ms(key);
        get_rolling_3_months(approx_ms)
    });

    let on_leave = {
        let active_key = active_key.clone();
        Callback::from(move |_: MouseEvent| {
            active_key.set(None);
        })
    };

    let readout = (*active_key).as_ref().map(|key| {
        let summary = props.daily_map.get(key);
        let text = match summary {
            Some(s) if s.count > 0 => {
                let word = if s.count == 1 { "shift" } else { "shifts" };
                format!(
                    "{} · {} {word} · {}",
                    format_short_date(key),
                    s.count,
                    format_duration_short(s.total_ms)
                )
            }
            _ => format!("{} · No shifts", format_short_date(key)),
        };
        let key_owned = key.clone();
        let on_select = props.on_select_date.clone();
        let onclick = Callback::from(move |e: MouseEvent| {
            e.stop_propagation();
            on_select.emit(key_owned.clone());
        });
        html! {
            <button type="button" class="heatmap-readout-pill tabular-nums" {onclick}>
                { text }
            </button>
        }
    });

    html! {
        <div>
            <div class="heatmap-grid-3" onmouseleave={on_leave}>
                {for months.iter().map(|month| {
                    let month_key = format!("{}-{}", month.year, month.month);
                    html! {
                        <div key={month_key} class="heatmap-month">
                            <span class="heatmap-month-label">{ month.label }</span>
                            <div class="heatmap-matrix">
                                {for month.cells.iter().enumerate().map(|(idx, cell)| {
                                    let Some(ref date_key) = cell.date_key else {
                                        return html! {
                                            <span key={format!("pad-{}-{idx}", month.month)} class="heatmap-pad" aria-hidden="true" />
                                        };
                                    };

                                    let summary = props.daily_map.get(date_key);
                                    let count = summary.map(|s| s.count).unwrap_or(0);
                                    let has_shift = count > 0;
                                    let is_selected = (*active_key).as_deref() == Some(date_key.as_str());
                                    let is_today = date_key == &today_key;

                                    let aria_label = match summary {
                                        Some(s) if s.count > 0 => {
                                            let word = if s.count == 1 { "shift" } else { "shifts" };
                                            format!(
                                                "{}: {} {word}, {}",
                                                format_short_date(date_key),
                                                s.count,
                                                format_duration_short(s.total_ms)
                                            )
                                        }
                                        _ => format!("{}: No shifts", format_short_date(date_key)),
                                    };

                                    let on_enter = {
                                        let active_key = active_key.clone();
                                        let k = date_key.clone();
                                        Callback::from(move |_: MouseEvent| {
                                            active_key.set(Some(k.clone()));
                                        })
                                    };

                                    let on_focus = {
                                        let active_key = active_key.clone();
                                        let k = date_key.clone();
                                        Callback::from(move |_: FocusEvent| {
                                            active_key.set(Some(k.clone()));
                                        })
                                    };

                                    let on_blur = {
                                        let active_key = active_key.clone();
                                        let k = date_key.clone();
                                        Callback::from(move |_: FocusEvent| {
                                            if (*active_key).as_deref() == Some(k.as_str()) {
                                                active_key.set(None);
                                            }
                                        })
                                    };

                                    let on_click = {
                                        let active_key = active_key.clone();
                                        let on_select = props.on_select_date.clone();
                                        let k = date_key.clone();
                                        Callback::from(move |e: MouseEvent| {
                                            e.stop_propagation();
                                            if (*active_key).as_deref() == Some(k.as_str()) {
                                                on_select.emit(k.clone());
                                            } else {
                                                active_key.set(Some(k.clone()));
                                            }
                                        })
                                    };

                                    let dot_class = classes!(
                                        "heatmap-dot",
                                        has_shift.then_some(if count >= 2 { "active-strong" } else { "active" }),
                                        (!has_shift && cell.is_future).then_some("future"),
                                        (!has_shift && is_today).then_some("today-empty"),
                                        is_selected.then_some("selected"),
                                    );

                                    html! {
                                        <button
                                            key={date_key.clone()}
                                            type="button"
                                            class="heatmap-cell"
                                            aria-label={aria_label.clone()}
                                            title={aria_label}
                                            onmouseenter={on_enter}
                                            onfocus={on_focus}
                                            onblur={on_blur}
                                            onclick={on_click}
                                        >
                                            <span class={dot_class} />
                                        </button>
                                    }
                                })}
                            </div>
                        </div>
                    }
                })}
            </div>

            <div class="heatmap-readout-row">
                {match readout {
                    Some(pill) => pill,
                    None => html! {
                        <span class="heatmap-hint tabular-nums">
                            { format!("{active_days} active {day_word} in {active_month_label}") }
                        </span>
                    },
                }}
            </div>
        </div>
    }
}
