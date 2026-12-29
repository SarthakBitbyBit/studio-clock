use web_sys::HtmlInputElement;
use yew::prelude::*;

use crate::components::modal::Modal;
use crate::types::{DepartmentId, DepartmentTargets};

#[derive(Properties, PartialEq)]
pub struct DeptTargetModalProps {
    pub open: bool,
    pub department_id: Option<DepartmentId>,
    pub targets: DepartmentTargets,
    pub weekly_goal_hours: f64,
    pub on_close: Callback<()>,
    pub on_save_target: Callback<(DepartmentId, f64)>,
    pub on_open_settings: Callback<()>,
}

#[function_component(DeptTargetModal)]
pub fn dept_target_modal(props: &DeptTargetModalProps) -> Html {
    let pct_str = use_state(|| "0".to_string());
    let targets = props.targets;

    {
        let pct_str = pct_str.clone();
        use_effect_with((props.open, props.department_id), move |(open, dept)| {
            if *open {
                if let Some(d) = dept {
                    pct_str.set(format!("{}", targets.get(*d)));
                }
            }
            || ()
        });
    }

    let Some(dept) = props.department_id else {
        return html! {};
    };

    let parsed = pct_str
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
        .unwrap_or(0.0)
        .clamp(0.0, 100.0);

    let other_total = props.targets.total() - props.targets.get(dept);
    let total_with_this = ((other_total + parsed) * 10.0).round() / 10.0;
    let implied_hours = (props.weekly_goal_hours * parsed) / 100.0;

    let on_input = {
        let pct_str = pct_str.clone();
        Callback::from(move |e: InputEvent| {
            let el: HtmlInputElement = e.target_unchecked_into();
            pct_str.set(el.value());
        })
    };

    let on_submit = {
        let on_save = props.on_save_target.clone();
        let on_close = props.on_close.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            on_save.emit((dept, parsed));
            on_close.emit(());
        })
    };

    let on_full = {
        let on_close = props.on_close.clone();
        let on_open_settings = props.on_open_settings.clone();
        Callback::from(move |_: MouseEvent| {
            on_close.emit(());
            on_open_settings.emit(());
        })
    };

    let on_cancel = {
        let on_close = props.on_close.clone();
        Callback::from(move |_: MouseEvent| on_close.emit(()))
    };

    let is_balanced = (total_with_this - 100.0).abs() < 0.01;

    html! {
        <Modal
            open={props.open}
            title={dept.name()}
            subtitle={Some(AttrValue::from(dept.description()))}
            on_close={props.on_close.clone()}
        >
            <form class="form-stack" onsubmit={on_submit}>
                <div>
                    <label class="field-label" r#for="dept-target-pct">{"Target Split (%)"}</label>
                    <div style="display:flex;align-items:center;gap:12px;">
                        <input
                            id="dept-target-pct"
                            r#type="number"
                            min="0"
                            max="100"
                            step="1"
                            inputmode="numeric"
                            class="oled-input tabular-nums"
                            style="font-size:18px;font-weight:600;"
                            value={(*pct_str).clone()}
                            oninput={on_input}
                        />
                        <span class="muted tabular-nums" style="flex-shrink:0;font-size:13px;">
                            { format!("≈ {implied_hours:.1} hrs/wk") }
                        </span>
                    </div>
                    <p class="muted" style="margin:8px 0 0;font-size:12px;">
                        {"Combined department split: "}
                        <span
                            class="tabular-nums fw-600"
                            style={if is_balanced { "color:#fff;" } else { "color:#d1d1d6;" }}
                        >
                            { format!("{total_with_this}%") }
                        </span>
                        {if !is_balanced { " (adjust all four in Settings to balance to 100%)" } else { "" }}
                    </p>
                </div>

                <div class="modal-footer">
                    <button r#type="button" class="oled-btn-ghost" onclick={on_full}>
                        {"Edit all targets…"}
                    </button>
                    <div class="btn-group">
                        <button r#type="button" class="oled-btn-secondary" onclick={on_cancel}>
                            {"Cancel"}
                        </button>
                        <button r#type="submit" class="oled-btn-primary">
                            {"Save"}
                        </button>
                    </div>
                </div>
            </form>
        </Modal>
    }
}
