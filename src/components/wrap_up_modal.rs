use web_sys::{HtmlInputElement, HtmlSelectElement};
use yew::prelude::*;

use crate::components::modal::Modal;
use crate::date::{format_elapsed_clock, now_ms};
use crate::stats::get_elapsed_ms;
use crate::types::{ActiveShift, CustomMetric, ShiftOutcome};

#[derive(Debug, Clone, PartialEq)]
pub struct ClockOutPayload {
    pub outcome: ShiftOutcome,
    pub wrap_note: String,
    pub output_metric_id: Option<String>,
    pub output_value: Option<f64>,
    pub ended_at: i64,
}

#[derive(Properties, PartialEq)]
pub struct WrapUpModalProps {
    pub open: bool,
    pub shift: Option<ActiveShift>,
    pub custom_metrics: Vec<CustomMetric>,
    pub on_close: Callback<()>,
    pub on_save: Callback<ClockOutPayload>,
    pub on_discard: Callback<()>,
}

#[function_component(WrapUpModal)]
pub fn wrap_up_modal(props: &WrapUpModalProps) -> Html {
    let outcome = use_state(|| ShiftOutcome::Yes);
    let wrap_note = use_state(String::new);
    let metric_id = use_state(String::new);
    let metric_value = use_state(String::new);
    let confirm_discard = use_state(|| false);
    let frozen_ended_at = use_state(now_ms);

    let shift_id = props.shift.as_ref().map(|s| s.id.clone());
    let shift_dept = props.shift.as_ref().map(|s| s.department_id);
    let metrics_snapshot = props.custom_metrics.clone();

    {
        let outcome = outcome.clone();
        let wrap_note = wrap_note.clone();
        let metric_id = metric_id.clone();
        let metric_value = metric_value.clone();
        let confirm_discard = confirm_discard.clone();
        let frozen_ended_at = frozen_ended_at.clone();

        use_effect_with((props.open, shift_id), move |(open, sid)| {
            if *open && sid.is_some() {
                outcome.set(ShiftOutcome::Yes);
                wrap_note.set(String::new());
                let linked = shift_dept.and_then(|d| {
                    metrics_snapshot
                        .iter()
                        .find(|m| m.department_id == Some(d))
                        .map(|m| m.id.clone())
                });
                metric_id.set(linked.unwrap_or_default());
                metric_value.set(String::new());
                confirm_discard.set(false);
                frozen_ended_at.set(now_ms());
            }
            || ()
        });
    }

    let Some(ref shift) = props.shift else {
        return html! {};
    };

    let elapsed_ms = get_elapsed_ms(shift, *frozen_ended_at);
    let subtitle = format!(
        "{} · {}",
        shift.department_id.name(),
        format_elapsed_clock(elapsed_ms)
    );
    let selected_metric = props
        .custom_metrics
        .iter()
        .find(|m| m.id == *metric_id);

    let on_note = {
        let wrap_note = wrap_note.clone();
        Callback::from(move |e: InputEvent| {
            let el: HtmlInputElement = e.target_unchecked_into();
            wrap_note.set(el.value());
        })
    };

    let on_metric_select = {
        let metric_id = metric_id.clone();
        Callback::from(move |e: Event| {
            let el: HtmlSelectElement = e.target_unchecked_into();
            metric_id.set(el.value());
        })
    };

    let on_metric_val = {
        let metric_value = metric_value.clone();
        Callback::from(move |e: InputEvent| {
            let el: HtmlInputElement = e.target_unchecked_into();
            metric_value.set(el.value());
        })
    };

    let on_discard_click = {
        let confirm_discard = confirm_discard.clone();
        let on_discard = props.on_discard.clone();
        let on_close = props.on_close.clone();
        Callback::from(move |_: MouseEvent| {
            if !*confirm_discard {
                confirm_discard.set(true);
                return;
            }
            on_discard.emit(());
            on_close.emit(());
        })
    };

    let on_submit = {
        let outcome = outcome.clone();
        let wrap_note = wrap_note.clone();
        let metric_id = metric_id.clone();
        let metric_value = metric_value.clone();
        let frozen_ended_at = frozen_ended_at.clone();
        let on_save = props.on_save.clone();
        let on_close = props.on_close.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let parsed_val = metric_value
                .trim()
                .parse::<f64>()
                .ok()
                .filter(|v| v.is_finite());
            let chosen_id = if !metric_id.is_empty() && parsed_val.is_some() {
                Some((*metric_id).clone())
            } else {
                None
            };
            let chosen_val = if chosen_id.is_some() { parsed_val } else { None };
            on_save.emit(ClockOutPayload {
                outcome: *outcome,
                wrap_note: wrap_note.trim().to_string(),
                output_metric_id: chosen_id,
                output_value: chosen_val,
                ended_at: *frozen_ended_at,
            });
            on_close.emit(());
        })
    };

    let outcomes = [ShiftOutcome::Yes, ShiftOutcome::Partial, ShiftOutcome::No];
    let val_placeholder = selected_metric
        .map(|m| {
            if m.unit.is_empty() {
                "+ qty".to_string()
            } else {
                format!("+ {}", m.unit)
            }
        })
        .unwrap_or_else(|| "+ qty".to_string());

    html! {
        <Modal
            open={props.open}
            title="Wrap Up"
            subtitle={Some(AttrValue::from(subtitle))}
            on_close={props.on_close.clone()}
        >
            <form class="form-stack" onsubmit={on_submit}>
                <div class="inset-box">
                    <div class="field-label" style="margin-bottom:4px;font-size:11px;">{"Objective"}</div>
                    <div style="font-size:14.5px;font-weight:500;">{ &shift.objective }</div>
                </div>

                <div>
                    <span class="field-label">{"Objective completed?"}</span>
                    <div class="segmented-3">
                        {for outcomes.iter().map(|&opt| {
                            let active = *outcome == opt;
                            let outcome = outcome.clone();
                            let onclick = Callback::from(move |_: MouseEvent| outcome.set(opt));
                            let cls = classes!("seg-btn", active.then_some("active"));
                            html! {
                                <button r#type="button" class={cls} {onclick}>
                                    { opt.button_label() }
                                </button>
                            }
                        })}
                    </div>
                </div>

                <div>
                    <label class="field-label" r#for="wrap-note">{"1-line wrap note"}</label>
                    <input
                        id="wrap-note"
                        r#type="text"
                        class="oled-input"
                        maxlength="500"
                        placeholder="What moved forward or where to pick up next?"
                        value={(*wrap_note).clone()}
                        oninput={on_note}
                    />
                </div>

                {if !props.custom_metrics.is_empty() {
                    html! {
                        <div>
                            <label class="field-label" r#for="wrap-metric">{"Output metric (optional)"}</label>
                            <div class="form-grid-metric">
                                <select
                                    id="wrap-metric"
                                    class="oled-input"
                                    value={(*metric_id).clone()}
                                    onchange={on_metric_select}
                                >
                                    <option value="" selected={metric_id.is_empty()}>{"None"}</option>
                                    {for props.custom_metrics.iter().map(|m| {
                                        let unit = if m.unit.is_empty() { "count" } else { m.unit.as_str() };
                                        let label = format!("{} ({unit})", m.name);
                                        let is_sel = *metric_id == m.id;
                                        html! {
                                            <option key={m.id.clone()} value={m.id.clone()} selected={is_sel}>
                                                { label }
                                            </option>
                                        }
                                    })}
                                </select>
                                <input
                                    r#type="number"
                                    step="any"
                                    inputmode="decimal"
                                    class="oled-input tabular-nums"
                                    disabled={metric_id.is_empty()}
                                    placeholder={val_placeholder}
                                    value={(*metric_value).clone()}
                                    oninput={on_metric_val}
                                />
                            </div>
                        </div>
                    }
                } else {
                    html! {}
                }}

                <div class="modal-footer">
                    <button
                        r#type="button"
                        class={classes!("discard-btn", (*confirm_discard).then_some("confirm"))}
                        onclick={on_discard_click}
                    >
                        {if *confirm_discard { "Tap again to discard" } else { "Discard shift" }}
                    </button>

                    <button r#type="submit" class="oled-btn-primary">
                        {"Save Shift"}
                    </button>
                </div>
            </form>
        </Modal>
    }
}
