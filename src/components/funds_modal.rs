use web_sys::{HtmlInputElement, HtmlSelectElement};
use yew::prelude::*;

use crate::components::modal::Modal;
use crate::date::{now_ms, to_date_key};
use crate::roadmap_engine::format_inr;
use crate::types::{FinanceEntry, ProjectTag};

#[derive(Properties, PartialEq)]
pub struct FundsModalProps {
    pub open: bool,
    pub total_secured_inr: f64,
    pub funds_goal_inr: f64,
    pub on_close: Callback<()>,
    pub on_save_goal: Callback<f64>,
    pub on_log_funds: Callback<FinanceEntry>,
    pub on_open_finance: Callback<()>,
}

#[function_component(FundsModal)]
pub fn funds_modal(props: &FundsModalProps) -> Html {
    let goal_str = use_state(|| format!("{}", props.funds_goal_inr.round() as i64));
    let amt_str = use_state(String::new);
    let desc_str = use_state(String::new);
    let tag = use_state(|| ProjectTag::Fyeo);
    let status_msg = use_state(|| None::<String>);

    let init_goal = props.funds_goal_inr;
    {
        let goal_str = goal_str.clone();
        let amt_str = amt_str.clone();
        let desc_str = desc_str.clone();
        let status_msg = status_msg.clone();
        use_effect_with((props.open, init_goal as i64), move |(open, g)| {
            if *open {
                goal_str.set(format!("{g}"));
                amt_str.set(String::new());
                desc_str.set(String::new());
                status_msg.set(None);
            }
            || ()
        });
    }

    let on_save_goal_submit = {
        let goal_str = goal_str.clone();
        let on_save = props.on_save_goal.clone();
        let status_msg = status_msg.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            if let Ok(v) = goal_str.trim().parse::<f64>() {
                if v.is_finite() && v >= 100.0 {
                    on_save.emit(v.round());
                    status_msg.set(Some("Funds target updated.".to_string()));
                }
            }
        })
    };

    let on_log_submit = {
        let amt_str = amt_str.clone();
        let desc_str = desc_str.clone();
        let tag = tag.clone();
        let on_log = props.on_log_funds.clone();
        let on_close = props.on_close.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let Ok(amt) = amt_str.trim().parse::<f64>() else {
                return;
            };
            if !amt.is_finite() || amt <= 0.0 || desc_str.trim().is_empty() {
                return;
            }
            let ts = now_ms();
            on_log.emit(FinanceEntry {
                id: crate::storage::generate_id("fin"),
                date_key: to_date_key(ts),
                project_tag: *tag,
                description: desc_str.trim().to_string(),
                amount_inr: amt.round(),
                r#type: "income".to_string(),
                created_at: ts,
                updated_at: ts,
            });
            on_close.emit(());
        })
    };

    let on_open_ledger = {
        let on_close = props.on_close.clone();
        let on_open = props.on_open_finance.clone();
        Callback::from(move |_: MouseEvent| {
            on_close.emit(());
            on_open.emit(());
        })
    };

    let on_cancel = {
        let on_close = props.on_close.clone();
        Callback::from(move |_: MouseEvent| on_close.emit(()))
    };

    let subtitle = format!(
        "Secured ₹{} of ₹{} target",
        format_inr(props.total_secured_inr),
        format_inr(props.funds_goal_inr)
    );

    html! {
        <Modal
            open={props.open}
            title="Funds Secured"
            subtitle={Some(AttrValue::from(subtitle))}
            on_close={props.on_close.clone()}
        >
            <div class="form-stack">
                <form class="form-stack tight" onsubmit={on_log_submit}>
                    <span class="field-label" style="margin:0;">{"Log Funds Secured"}</span>
                    <div class="form-grid-2">
                        <input
                            type="number"
                            min="1"
                            step="1"
                            inputmode="numeric"
                            class="oled-input tabular-nums"
                            placeholder="₹ Amount"
                            value={(*amt_str).clone()}
                            oninput={{
                                let s = amt_str.clone();
                                Callback::from(move |e: InputEvent| s.set(e.target_unchecked_into::<HtmlInputElement>().value()))
                            }}
                        />
                        <select
                            class="oled-input"
                            value={tag.as_str()}
                            onchange={{
                                let s = tag.clone();
                                Callback::from(move |e: Event| {
                                    if let Some(t) = ProjectTag::from_str(&e.target_unchecked_into::<HtmlSelectElement>().value()) {
                                        s.set(t);
                                    }
                                })
                            }}
                        >
                            {for ProjectTag::ALL.iter().map(|&t| {
                                html! { <option value={t.as_str()} selected={*tag == t}>{ t.as_str() }</option> }
                            })}
                        </select>
                    </div>
                    <input
                        type="text"
                        class="oled-input"
                        maxlength="160"
                        placeholder="Source (e.g., Grant, Crowd fund, Producer, Prize)"
                        value={(*desc_str).clone()}
                        oninput={{
                            let s = desc_str.clone();
                            Callback::from(move |e: InputEvent| s.set(e.target_unchecked_into::<HtmlInputElement>().value()))
                        }}
                    />
                    <div style="display:flex;justify-content:flex-end;">
                        <button
                            type="submit"
                            class="oled-btn-primary compact"
                            disabled={amt_str.trim().parse::<f64>().map(|v| v <= 0.0).unwrap_or(true) || desc_str.trim().is_empty()}
                        >
                            {"Add Funds"}
                        </button>
                    </div>
                </form>

                <form class="form-stack tight section-divider" onsubmit={on_save_goal_submit}>
                    <label class="field-label" for="funds-goal-input">{"Funds Goal (₹)"}</label>
                    <div style="display:flex;align-items:center;gap:10px;">
                        <input
                            id="funds-goal-input"
                            type="number"
                            min="100"
                            step="500"
                            inputmode="numeric"
                            class="oled-input tabular-nums"
                            value={(*goal_str).clone()}
                            oninput={{
                                let s = goal_str.clone();
                                Callback::from(move |e: InputEvent| s.set(e.target_unchecked_into::<HtmlInputElement>().value()))
                            }}
                        />
                        <button type="submit" class="oled-btn-secondary compact">{"Save Goal"}</button>
                    </div>
                    {if let Some(ref msg) = *status_msg {
                        html! { <p class="notice-box" role="status">{ msg }</p> }
                    } else {
                        html! {}
                    }}
                </form>

                <div class="modal-footer-border">
                    <button type="button" class="oled-btn-ghost" onclick={on_open_ledger}>
                        {"Open Finance ₹ ledger…"}
                    </button>
                    <button type="button" class="oled-btn-secondary compact" onclick={on_cancel}>
                        {"Close"}
                    </button>
                </div>
            </div>
        </Modal>
    }
}
