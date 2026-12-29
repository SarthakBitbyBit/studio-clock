use web_sys::{HtmlInputElement, HtmlSelectElement};
use yew::prelude::*;

use crate::components::modal::Modal;
use crate::date::format_number_compact;
use crate::icons;
use crate::types::{CustomMetric, DepartmentId};

#[derive(Debug, Clone, PartialEq)]
pub struct SaveMetricPayload {
    pub id: Option<String>,
    pub name: String,
    pub unit: String,
    pub department_id: Option<DepartmentId>,
    pub value: f64,
    pub created_at: Option<i64>,
}

#[derive(Properties, PartialEq)]
pub struct CustomMetricModalProps {
    pub open: bool,
    pub metric: Option<CustomMetric>,
    pub on_close: Callback<()>,
    pub on_save: Callback<SaveMetricPayload>,
    pub on_adjust: Callback<(String, f64)>,
    pub on_delete: Callback<String>,
}

const PRESETS: [(&str, &str, DepartmentId); 3] = [
    ("Pages written", "pages", DepartmentId::WritersRoom),
    ("Monologue takes", "takes", DepartmentId::ActorsGym),
    ("Scenes broken down", "scenes", DepartmentId::DirectorsChair),
];

#[function_component(CustomMetricModal)]
pub fn custom_metric_modal(props: &CustomMetricModalProps) -> Html {
    let name = use_state(String::new);
    let unit = use_state(String::new);
    let dept_str = use_state(String::new);
    let value_str = use_state(|| "0".to_string());
    let delta_str = use_state(|| "1".to_string());
    let confirm_delete = use_state(|| false);
    let show_edit = use_state(|| true);

    let metric_id = props.metric.as_ref().map(|m| m.id.clone());
    let metric_snapshot = props.metric.clone();

    {
        let name = name.clone();
        let unit = unit.clone();
        let dept_str = dept_str.clone();
        let value_str = value_str.clone();
        let delta_str = delta_str.clone();
        let confirm_delete = confirm_delete.clone();
        let show_edit = show_edit.clone();

        use_effect_with((props.open, metric_id), move |(open, _)| {
            if *open {
                match metric_snapshot {
                    Some(ref m) => {
                        name.set(m.name.clone());
                        unit.set(m.unit.clone());
                        dept_str.set(
                            m.department_id
                                .map(|d| d.as_str().to_string())
                                .unwrap_or_default(),
                        );
                        value_str.set(format!("{}", m.value));
                        show_edit.set(false);
                    }
                    None => {
                        name.set(String::new());
                        unit.set(String::new());
                        dept_str.set(String::new());
                        value_str.set("0".to_string());
                        show_edit.set(true);
                    }
                }
                delta_str.set("1".to_string());
                confirm_delete.set(false);
            }
            || ()
        });
    }

    let is_editing = props.metric.is_some();
    let title = props
        .metric
        .as_ref()
        .map(|m| m.name.clone())
        .unwrap_or_else(|| "New Counter".to_string());
    let subtitle = if is_editing {
        "Log output or edit counter settings."
    } else {
        "Track pages written, monologue takes, or any studio output."
    };

    let on_delete = {
        let metric = props.metric.clone();
        let confirm_delete = confirm_delete.clone();
        let on_delete = props.on_delete.clone();
        let on_close = props.on_close.clone();
        Callback::from(move |_: MouseEvent| {
            let Some(ref m) = metric else { return };
            if !*confirm_delete {
                confirm_delete.set(true);
                return;
            }
            on_delete.emit(m.id.clone());
            on_close.emit(());
        })
    };

    let on_save_submit = {
        let name = name.clone();
        let unit = unit.clone();
        let dept_str = dept_str.clone();
        let value_str = value_str.clone();
        let existing = props.metric.clone();
        let on_save = props.on_save.clone();
        let on_close = props.on_close.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let trimmed = name.trim().to_string();
            if trimmed.is_empty() {
                return;
            }
            let val = value_str
                .trim()
                .parse::<f64>()
                .ok()
                .filter(|v| v.is_finite())
                .unwrap_or(0.0);
            on_save.emit(SaveMetricPayload {
                id: existing.as_ref().map(|m| m.id.clone()),
                name: trimmed,
                unit: unit.trim().to_string(),
                department_id: DepartmentId::from_str(dept_str.as_str()),
                value: val,
                created_at: existing.as_ref().map(|m| m.created_at),
            });
            on_close.emit(());
        })
    };

    let on_done = {
        let on_close = props.on_close.clone();
        Callback::from(move |_: MouseEvent| on_close.emit(()))
    };

    html! {
        <Modal
            open={props.open}
            title={title}
            subtitle={Some(AttrValue::from(subtitle))}
            on_close={props.on_close.clone()}
        >
            {if is_editing && !*show_edit {
                let m = props.metric.as_ref().unwrap();
                let m_id_sub = m.id.clone();
                let m_id_add = m.id.clone();
                let on_delta = {
                    let delta_str = delta_str.clone();
                    Callback::from(move |e: InputEvent| {
                        let el: HtmlInputElement = e.target_unchecked_into();
                        delta_str.set(el.value());
                    })
                };
                let on_sub = {
                    let delta_str = delta_str.clone();
                    let on_adjust = props.on_adjust.clone();
                    Callback::from(move |_: MouseEvent| {
                        if let Ok(v) = delta_str.trim().parse::<f64>() {
                            if v.is_finite() && v.abs() > 0.0 {
                                on_adjust.emit((m_id_sub.clone(), -v.abs()));
                            }
                        }
                    })
                };
                let on_add = {
                    let delta_str = delta_str.clone();
                    let on_adjust = props.on_adjust.clone();
                    Callback::from(move |_: MouseEvent| {
                        if let Ok(v) = delta_str.trim().parse::<f64>() {
                            if v.is_finite() && v.abs() > 0.0 {
                                on_adjust.emit((m_id_add.clone(), v.abs()));
                            }
                        }
                    })
                };
                let on_edit_toggle = {
                    let show_edit = show_edit.clone();
                    let name = name.clone();
                    let unit = unit.clone();
                    let dept_str = dept_str.clone();
                    let value_str = value_str.clone();
                    let m_clone = m.clone();
                    Callback::from(move |_: MouseEvent| {
                        name.set(m_clone.name.clone());
                        unit.set(m_clone.unit.clone());
                        dept_str.set(
                            m_clone
                                .department_id
                                .map(|d| d.as_str().to_string())
                                .unwrap_or_default(),
                        );
                        value_str.set(format!("{}", m_clone.value));
                        show_edit.set(true);
                    })
                };
                html! {
                    <div class="form-stack">
                        <div class="metric-big-panel">
                            <span class="hero-number tabular-nums" style="font-size:48px;">
                                { format_number_compact(m.value) }
                            </span>
                            {if !m.unit.is_empty() {
                                html! { <span class="hero-unit">{ &m.unit }</span> }
                            } else {
                                html! {}
                            }}
                        </div>

                        <div class="form-grid-adjust">
                            <input
                                r#type="number"
                                step="any"
                                inputmode="decimal"
                                class="oled-input tabular-nums"
                                aria-label="Adjustment amount"
                                value={(*delta_str).clone()}
                                oninput={on_delta}
                            />
                            <button r#type="button" class="adjust-btn" aria-label="Subtract amount" onclick={on_sub}>
                                { icons::minus(16, 2.0) }
                            </button>
                            <button r#type="button" class="adjust-btn primary" aria-label="Add amount" onclick={on_add}>
                                { icons::plus(16, 2.4) }
                            </button>
                        </div>

                        <div class="btn-group">
                            {for [1.0, 5.0, 10.0].iter().map(|&step| {
                                let mid = m.id.clone();
                                let on_adjust = props.on_adjust.clone();
                                let onclick = Callback::from(move |_: MouseEvent| {
                                    on_adjust.emit((mid.clone(), step));
                                });
                                html! {
                                    <button r#type="button" class="oled-btn-secondary compact tabular-nums" {onclick}>
                                        { format!("+{step}") }
                                    </button>
                                }
                            })}
                        </div>

                        <div class="modal-footer-border">
                            <button r#type="button" class="oled-btn-ghost" onclick={on_delete}>
                                { icons::trash(14) }
                                {if *confirm_delete { "Confirm delete" } else { "Delete" }}
                            </button>
                            <div class="btn-group">
                                <button r#type="button" class="oled-btn-secondary compact" onclick={on_edit_toggle}>
                                    {"Edit details"}
                                </button>
                                <button r#type="button" class="oled-btn-primary compact" onclick={on_done}>
                                    {"Done"}
                                </button>
                            </div>
                        </div>
                    </div>
                }
            } else {
                let on_name = {
                    let name = name.clone();
                    Callback::from(move |e: InputEvent| {
                        let el: HtmlInputElement = e.target_unchecked_into();
                        name.set(el.value());
                    })
                };
                let on_unit = {
                    let unit = unit.clone();
                    Callback::from(move |e: InputEvent| {
                        let el: HtmlInputElement = e.target_unchecked_into();
                        unit.set(el.value());
                    })
                };
                let on_val = {
                    let value_str = value_str.clone();
                    Callback::from(move |e: InputEvent| {
                        let el: HtmlInputElement = e.target_unchecked_into();
                        value_str.set(el.value());
                    })
                };
                let on_dept = {
                    let dept_str = dept_str.clone();
                    Callback::from(move |e: Event| {
                        let el: HtmlSelectElement = e.target_unchecked_into();
                        dept_str.set(el.value());
                    })
                };
                html! {
                    <form class="form-stack tight" onsubmit={on_save_submit}>
                        {if !is_editing {
                            html! {
                                <div>
                                    <span class="field-label">{"Quick presets"}</span>
                                    <div class="preset-row">
                                        {for PRESETS.iter().map(|&(p_name, p_unit, p_dept)| {
                                            let name = name.clone();
                                            let unit = unit.clone();
                                            let dept_str = dept_str.clone();
                                            let onclick = Callback::from(move |_: MouseEvent| {
                                                name.set(p_name.to_string());
                                                unit.set(p_unit.to_string());
                                                dept_str.set(p_dept.as_str().to_string());
                                            });
                                            html! {
                                                <button r#type="button" class="preset-pill" {onclick}>
                                                    { p_name }
                                                </button>
                                            }
                                        })}
                                    </div>
                                </div>
                            }
                        } else {
                            html! {}
                        }}

                        <div>
                            <label class="field-label" r#for="metric-name">{"Name"}</label>
                            <input
                                id="metric-name"
                                r#type="text"
                                class="oled-input"
                                required={true}
                                maxlength="80"
                                placeholder="e.g., Pages written"
                                value={(*name).clone()}
                                oninput={on_name}
                            />
                        </div>

                        <div class="form-grid-2">
                            <div>
                                <label class="field-label" r#for="metric-unit">{"Unit"}</label>
                                <input
                                    id="metric-unit"
                                    r#type="text"
                                    class="oled-input"
                                    maxlength="32"
                                    placeholder="pages"
                                    value={(*unit).clone()}
                                    oninput={on_unit}
                                />
                            </div>
                            <div>
                                <label class="field-label" r#for="metric-value">{"Current value"}</label>
                                <input
                                    id="metric-value"
                                    r#type="number"
                                    step="any"
                                    inputmode="decimal"
                                    class="oled-input tabular-nums"
                                    value={(*value_str).clone()}
                                    oninput={on_val}
                                />
                            </div>
                        </div>

                        <div>
                            <label class="field-label" r#for="metric-dept">{"Default department (optional)"}</label>
                            <select
                                id="metric-dept"
                                class="oled-input"
                                value={(*dept_str).clone()}
                                onchange={on_dept}
                            >
                                <option value="" selected={dept_str.is_empty()}>{"Any department"}</option>
                                {for DepartmentId::ALL.iter().map(|&d| {
                                    let is_sel = dept_str.as_str() == d.as_str();
                                    html! {
                                        <option value={d.as_str()} selected={is_sel}>{ d.name() }</option>
                                    }
                                })}
                            </select>
                        </div>

                        <div class="modal-footer">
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
                                <button r#type="button" class="oled-btn-secondary" onclick={on_done}>
                                    {"Cancel"}
                                </button>
                                <button
                                    r#type="submit"
                                    class="oled-btn-primary"
                                    disabled={name.trim().is_empty()}
                                >
                                    {if is_editing { "Save Changes" } else { "Add Counter" }}
                                </button>
                            </div>
                        </div>
                    </form>
                }
            }}
        </Modal>
    }
}
