use web_sys::HtmlInputElement;
use yew::prelude::*;

use crate::components::modal::Modal;
use crate::types::DepartmentId;

#[derive(Properties, PartialEq)]
pub struct ClockInModalProps {
    pub open: bool,
    pub initial_department: DepartmentId,
    pub has_active_shift: bool,
    pub on_close: Callback<()>,
    pub on_start: Callback<(DepartmentId, String)>,
}

#[function_component(ClockInModal)]
pub fn clock_in_modal(props: &ClockInModalProps) -> Html {
    let department = use_state(|| props.initial_department);
    let objective = use_state(String::new);

    {
        let department = department.clone();
        let objective = objective.clone();
        let init_dept = props.initial_department;
        use_effect_with((props.open, init_dept), move |(open, dept)| {
            if *open {
                department.set(*dept);
                objective.set(String::new());
            }
            || ()
        });
    }

    let on_input = {
        let objective = objective.clone();
        Callback::from(move |e: InputEvent| {
            let input: HtmlInputElement = e.target_unchecked_into();
            objective.set(input.value());
        })
    };

    let on_submit = {
        let department = department.clone();
        let objective = objective.clone();
        let on_start = props.on_start.clone();
        let on_close = props.on_close.clone();
        let has_active = props.has_active_shift;
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let trimmed = objective.trim().to_string();
            if trimmed.is_empty() || has_active {
                return;
            }
            on_start.emit((*department, trimmed));
            on_close.emit(());
        })
    };

    let on_cancel = {
        let on_close = props.on_close.clone();
        Callback::from(move |_: MouseEvent| on_close.emit(()))
    };

    let can_submit = !objective.trim().is_empty() && !props.has_active_shift;

    html! {
        <Modal
            open={props.open}
            title="Start Shift"
            subtitle={Some(AttrValue::from("Pick one department and define one concrete objective."))}
            on_close={props.on_close.clone()}
        >
            <form class="form-stack" onsubmit={on_submit}>
                {if props.has_active_shift {
                    html! {
                        <p class="notice-box">
                            {"A shift is already running. Clock out first before starting a new one."}
                        </p>
                    }
                } else {
                    html! {}
                }}

                <div>
                    <span class="field-label">{"Department"}</span>
                    <div class="form-grid-2">
                        {for DepartmentId::ALL.iter().map(|&dept| {
                            let selected = *department == dept;
                            let department = department.clone();
                            let onclick = Callback::from(move |_: MouseEvent| department.set(dept));
                            let cls = classes!("dept-choice", selected.then_some("selected"));
                            html! {
                                <button r#type="button" class={cls} {onclick}>
                                    <div class="dept-choice-title">{ dept.name() }</div>
                                    <div class="dept-choice-sub">{ dept.short_name() }</div>
                                </button>
                            }
                        })}
                    </div>
                </div>

                <div>
                    <label class="field-label" r#for="shift-objective">{"Shift Objective"}</label>
                    <input
                        id="shift-objective"
                        r#type="text"
                        class="oled-input"
                        maxlength="240"
                        placeholder="e.g., Draft scene 14–16 dialogue pass"
                        value={(*objective).clone()}
                        oninput={on_input}
                        required={true}
                    />
                </div>

                <div class="modal-footer end">
                    <button r#type="button" class="oled-btn-secondary" onclick={on_cancel}>
                        {"Cancel"}
                    </button>
                    <button r#type="submit" class="oled-btn-primary" disabled={!can_submit}>
                        {"Start Shift"}
                    </button>
                </div>
            </form>
        </Modal>
    }
}
