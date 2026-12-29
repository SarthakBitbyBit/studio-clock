use web_sys::{HtmlInputElement, HtmlSelectElement};
use yew::prelude::*;

use crate::components::modal::Modal;
use crate::date::{date_key_to_noon_ms, now_ms, to_date_key};
use crate::icons;
use crate::types::{CustomMetric, DepartmentId, Shift, ShiftOutcome};

#[derive(Properties, PartialEq)]
pub struct ShiftEditModalProps {
    pub open: bool,
    pub shift: Option<Shift>,
    pub default_date_key: Option<String>,
    pub custom_metrics: Vec<CustomMetric>,
    pub on_close: Callback<()>,
    pub on_save: Callback<Shift>,
    pub on_delete: Callback<String>,
}

#[function_component(ShiftEditModal)]
pub fn shift_edit_modal(props: &ShiftEditModalProps) -> Html {
    let department = use_state(|| DepartmentId::WritersRoom);
    let objective = use_state(String::new);
    let date_key = use_state(|| to_date_key(now_ms()));
    let duration_min = use_state(|| "60".to_string());
    let outcome = use_state(|| ShiftOutcome::Yes);
    let wrap_note = use_state(String::new);
    let metric_id = use_state(String::new);
    let metric_val = use_state(String::new);
    let confirm_delete = use_state(|| false);

    let shift_id = props.shift.as_ref().map(|s| s.id.clone());
    let shift_snapshot = props.shift.clone();
    let default_date = props.default_date_key.clone();

    {
        let department = department.clone();
        let objective = objective.clone();
        let date_key = date_key.clone();
        let duration_min = duration_min.clone();
        let outcome = outcome.clone();
        let wrap_note = wrap_note.clone();
        let metric_id = metric_id.clone();
        let metric_val = metric_val.clone();
        let confirm_delete = confirm_delete.clone();

        use_effect_with(
            (props.open, shift_id, default_date),
            move |(open, _, def_date)| {
                if *open {
                    match shift_snapshot {
                        Some(ref s) => {
                            department.set(s.department_id);
                            objective.set(s.objective.clone());
                            date_key.set(s.date_key.clone());
                            let mins = ((s.duration_ms as f64) / 60_000.0).round().max(0.0) as i64;
                            duration_min.set(mins.to_string());
                            outcome.set(s.outcome);
                            wrap_note.set(s.wrap_note.clone());
                            metric_id.set(s.output_metric_id.clone().unwrap_or_default());
                            metric_val.set(
                                s.output_value
                                    .map(|v| format!("{v}"))
                                    .unwrap_or_default(),
                            );
                        }
                        None => {
                            department.set(DepartmentId::WritersRoom);
                            objective.set(String::new());
                            date_key.set(
                                def_date
                                    .clone()
                                    .unwrap_or_else(|| to_date_key(now_ms())),
                            );
                            duration_min.set("60".to_string());
                            outcome.set(ShiftOutcome::Yes);
                            wrap_note.set(String::new());
                            metric_id.set(String::new());
                            metric_val.set(String::new());
                        }
                    }
                    confirm_delete.set(false);
                }
                || ()
            },
        );
    }

    let is_editing = props.shift.is_some();

    let on_dept = {
        let department = department.clone();
        Callback::from(move |e: Event| {
            let el: HtmlSelectElement = e.target_unchecked_into();
            if let Some(d) = DepartmentId::from_str(&el.value()) {
                department.set(d);
            }
        })
    };

    let on_obj = {
        let objective = objective.clone();
        Callback::from(move |e: InputEvent| {
            let el: HtmlInputElement = e.target_unchecked_into();
            objective.set(el.value());
        })
    };

    let on_date = {
        let date_key = date_key.clone();
        Callback::from(move |e: Event| {
            let el: HtmlInputElement = e.target_unchecked_into();
            date_key.set(el.value());
        })
    };

    let on_dur = {
        let duration_min = duration_min.clone();
        Callback::from(move |e: InputEvent| {
            let el: HtmlInputElement = e.target_unchecked_into();
            duration_min.set(el.value());
        })
    };

    let on_note = {
        let wrap_note = wrap_note.clone();
        Callback::from(move |e: InputEvent| {
            let el: HtmlInputElement = e.target_unchecked_into();
            wrap_note.set(el.value());
        })
    };

    let on_metric_sel = {
        let metric_id = metric_id.clone();
        Callback::from(move |e: Event| {
            let el: HtmlSelectElement = e.target_unchecked_into();
            metric_id.set(el.value());
        })
    };

    let on_metric_val = {
        let metric_val = metric_val.clone();
        Callback::from(move |e: InputEvent| {
            let el: HtmlInputElement = e.target_unchecked_into();
            metric_val.set(el.value());
        })
    };

    let on_delete = {
        let shift = props.shift.clone();
        let confirm_delete = confirm_delete.clone();
        let on_delete = props.on_delete.clone();
        let on_close = props.on_close.clone();
        Callback::from(move |_: MouseEvent| {
            let Some(ref s) = shift else { return };
            if !*confirm_delete {
                confirm_delete.set(true);
                return;
            }
            on_delete.emit(s.id.clone());
            on_close.emit(());
        })
    };

    let on_submit = {
        let department = department.clone();
        let objective = objective.clone();
        let date_key = date_key.clone();
        let duration_min = duration_min.clone();
        let outcome = outcome.clone();
        let wrap_note = wrap_note.clone();
        let metric_id = metric_id.clone();
        let metric_val = metric_val.clone();
        let existing = props.shift.clone();
        let on_save = props.on_save.clone();
        let on_close = props.on_close.clone();

        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let obj_trimmed = objective.trim().to_string();
            if obj_trimmed.is_empty() {
                return;
            }
            let mins = duration_min
                .trim()
                .parse::<f64>()
                .ok()
                .filter(|v| v.is_finite())
                .unwrap_or(0.0)
                .clamp(0.0, 1440.0);
            let dur_ms = (mins * 60_000.0).round() as i64;
            let key = if date_key.trim().is_empty() {
                to_date_key(now_ms())
            } else {
                (*date_key).clone()
            };
            let base_noon = date_key_to_noon_ms(&key);
            let started_at = match existing {
                Some(ref s) if s.date_key == key => s.started_at,
                _ => (base_noon - dur_ms).max(0),
            };
            let ended_at = (started_at + dur_ms).max(started_at);
            let now = now_ms();
            let created_at = existing
                .as_ref()
                .map(|s| s.created_at)
                .unwrap_or(now);
            let updated_at = now.max(created_at);

            let parsed_out = metric_val
                .trim()
                .parse::<f64>()
                .ok()
                .filter(|v| v.is_finite());
            let (out_id, out_val) = if !metric_id.is_empty() && parsed_out.is_some() {
                (Some((*metric_id).clone()), parsed_out)
            } else {
                (None, None)
            };

            on_save.emit(Shift {
                id: existing
                    .as_ref()
                    .map(|s| s.id.clone())
                    .unwrap_or_else(|| crate::storage::generate_id("shift")),
                department_id: *department,
                objective: obj_trimmed,
                started_at,
                ended_at,
                duration_ms: dur_ms,
                date_key: key,
                outcome: *outcome,
                wrap_note: wrap_note.trim().to_string(),
                output_metric_id: out_id,
                output_value: out_val,
                roadmap_task_id: existing.as_ref().and_then(|s| s.roadmap_task_id.clone()),
                created_at,
                updated_at,
            });
            on_close.emit(());
        })
    };

    let on_cancel = {
        let on_close = props.on_close.clone();
        Callback::from(move |_: MouseEvent| on_close.emit(()))
    };

    let outcomes = [ShiftOutcome::Yes, ShiftOutcome::Partial, ShiftOutcome::No];

    html! {
        <Modal
            open={props.open}
            title={if is_editing { "Edit Shift" } else { "Log Shift" }}
            subtitle={Some(AttrValue::from(if is_editing {
                "Update details or remove this shift."
            } else {
                "Add a manual shift entry."
            }))}
            on_close={props.on_close.clone()}
        >
            <form class="form-stack tight" onsubmit={on_submit}>
                <div>
                    <label class="field-label" r#for="edit-shift-dept">{"Department"}</label>
                    <select
                        id="edit-shift-dept"
                        class="oled-input"
                        value={department.as_str()}
                        onchange={on_dept}
                    >
                        {for DepartmentId::ALL.iter().map(|&d| {
                            html! {
                                <option value={d.as_str()} selected={*department == d}>{ d.name() }</option>
                            }
                        })}
                    </select>
                </div>

                <div>
                    <label class="field-label" r#for="edit-shift-objective">{"Objective"}</label>
                    <input
                        id="edit-shift-objective"
                        r#type="text"
                        class="oled-input"
                        required={true}
                        maxlength="240"
                        placeholder="What was the single focus?"
                        value={(*objective).clone()}
                        oninput={on_obj}
                    />
                </div>

                <div class="form-grid-2">
                    <div>
                        <label class="field-label" r#for="edit-shift-date">{"Date"}</label>
                        <input
                            id="edit-shift-date"
                            r#type="date"
                            class="oled-input tabular-nums"
                            required={true}
                            value={(*date_key).clone()}
                            onchange={on_date}
                        />
                    </div>
                    <div>
                        <label class="field-label" r#for="edit-shift-duration">{"Duration (min)"}</label>
                        <input
                            id="edit-shift-duration"
                            r#type="number"
                            min="0"
                            max="1440"
                            step="1"
                            inputmode="numeric"
                            class="oled-input tabular-nums"
                            required={true}
                            value={(*duration_min).clone()}
                            oninput={on_dur}
                        />
                    </div>
                </div>

                <div>
                    <span class="field-label">{"Outcome"}</span>
                    <div class="segmented-3">
                        {for outcomes.iter().map(|&opt| {
                            let active = *outcome == opt;
                            let outcome = outcome.clone();
                            let onclick = Callback::from(move |_: MouseEvent| outcome.set(opt));
                            html! {
                                <button
                                    r#type="button"
                                    class={classes!("seg-btn", active.then_some("active"))}
                                    {onclick}
                                >
                                    { opt.button_label() }
                                </button>
                            }
                        })}
                    </div>
                </div>

                <div>
                    <label class="field-label" r#for="edit-shift-note">{"Wrap note"}</label>
                    <input
                        id="edit-shift-note"
                        r#type="text"
                        class="oled-input"
                        maxlength="500"
                        placeholder="Optional 1-line note"
                        value={(*wrap_note).clone()}
                        oninput={on_note}
                    />
                </div>

                {if !props.custom_metrics.is_empty() {
                    html! {
                        <div class="form-grid-metric">
                            <select
                                class="oled-input"
                                aria-label="Linked counter"
                                value={(*metric_id).clone()}
                                onchange={on_metric_sel}
                            >
                                <option value="" selected={metric_id.is_empty()}>{"No linked counter"}</option>
                                {for props.custom_metrics.iter().map(|m| {
                                    let unit = if m.unit.is_empty() { "count" } else { m.unit.as_str() };
                                    html! {
                                        <option
                                            key={m.id.clone()}
                                            value={m.id.clone()}
                                            selected={*metric_id == m.id}
                                        >
                                            { format!("{} ({unit})", m.name) }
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
                                placeholder="qty"
                                value={(*metric_val).clone()}
                                oninput={on_metric_val}
                            />
                        </div>
                    }
                } else {
                    html! {}
                }}

                <div class="modal-footer" style="padding-top:8px;">
                    {if is_editing {
                        html! {
                            <button r#type="button" class="oled-btn-ghost" onclick={on_delete}>
                                { icons::trash(14) }
                                {if *confirm_delete { "Confirm delete" } else { "Delete" }}
                            </button>
                        }
                    } else {
                        html! { <span /> }
                    }}

                    <div class="btn-group">
                        <button r#type="button" class="oled-btn-secondary" onclick={on_cancel}>
                            {"Cancel"}
                        </button>
                        <button
                            r#type="submit"
                            class="oled-btn-primary"
                            disabled={objective.trim().is_empty()}
                        >
                            {if is_editing { "Save Changes" } else { "Add Shift" }}
                        </button>
                    </div>
                </div>
            </form>
        </Modal>
    }
}
