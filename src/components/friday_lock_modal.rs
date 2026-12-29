use web_sys::{HtmlInputElement, HtmlTextAreaElement};
use yew::prelude::*;

use crate::components::modal::Modal;
use crate::date::{format_week_label, now_ms};
use crate::icons;
use crate::types::WeeklyLock;

#[derive(Properties, PartialEq)]
pub struct FridayLockModalProps {
    pub open: bool,
    pub week_key: String,
    pub lock: Option<WeeklyLock>,
    #[prop_or_default]
    pub suggested_title: Option<String>,
    #[prop_or_default]
    pub suggested_note: Option<String>,
    pub on_close: Callback<()>,
    pub on_save: Callback<WeeklyLock>,
}

#[function_component(FridayLockModal)]
pub fn friday_lock_modal(props: &FridayLockModalProps) -> Html {
    let title = use_state(String::new);
    let note = use_state(String::new);
    let shipped = use_state(|| false);
    let lock_snapshot = props.lock.clone();
    let sug_title = props.suggested_title.clone();
    let sug_note = props.suggested_note.clone();

    {
        let title = title.clone();
        let note = note.clone();
        let shipped = shipped.clone();
        let wk = props.week_key.clone();
        use_effect_with((props.open, wk), move |(open, _)| {
            if *open {
                let t = lock_snapshot
                    .as_ref()
                    .map(|l| l.title.clone())
                    .filter(|s| !s.is_empty())
                    .or(sug_title)
                    .unwrap_or_default();
                let n = lock_snapshot
                    .as_ref()
                    .map(|l| l.note.clone())
                    .filter(|s| !s.is_empty())
                    .or(sug_note)
                    .unwrap_or_default();
                title.set(t);
                note.set(n);
                shipped.set(lock_snapshot.as_ref().map(|l| l.shipped).unwrap_or(false));
            }
            || ()
        });
    }

    let on_title = {
        let title = title.clone();
        Callback::from(move |e: InputEvent| {
            let el: HtmlInputElement = e.target_unchecked_into();
            title.set(el.value());
        })
    };

    let on_note = {
        let note = note.clone();
        Callback::from(move |e: InputEvent| {
            let el: HtmlTextAreaElement = e.target_unchecked_into();
            note.set(el.value());
        })
    };

    let on_toggle_shipped = {
        let shipped = shipped.clone();
        Callback::from(move |_: MouseEvent| shipped.set(!*shipped))
    };

    let on_submit = {
        let title = title.clone();
        let note = note.clone();
        let shipped = shipped.clone();
        let week_key = props.week_key.clone();
        let prev_shipped_at = props.lock.as_ref().and_then(|l| l.shipped_at);
        let on_save = props.on_save.clone();
        let on_close = props.on_close.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let ts = now_ms();
            let shipped_at = if *shipped {
                Some(prev_shipped_at.unwrap_or(ts))
            } else {
                None
            };
            on_save.emit(WeeklyLock {
                week_key: week_key.clone(),
                title: title.trim().to_string(),
                note: note.trim().to_string(),
                shipped: *shipped,
                shipped_at,
                updated_at: ts,
            });
            on_close.emit(());
        })
    };

    let on_cancel = {
        let on_close = props.on_close.clone();
        Callback::from(move |_: MouseEvent| on_close.emit(()))
    };

    let subtitle = format!("Week of {}", format_week_label(&props.week_key));

    html! {
        <Modal
            open={props.open}
            title="Friday Lock"
            subtitle={Some(AttrValue::from(subtitle))}
            on_close={props.on_close.clone()}
        >
            <form class="form-stack tight" onsubmit={on_submit}>
                <div>
                    <label class="field-label" r#for="friday-lock-title">{"Weekly Deliverable"}</label>
                    <input
                        id="friday-lock-title"
                        r#type="text"
                        class="oled-input"
                        maxlength="160"
                        placeholder="e.g., Lock Act II outline"
                        value={(*title).clone()}
                        oninput={on_title}
                    />
                </div>

                <div>
                    <label class="field-label" r#for="friday-lock-note">{"Definition of Done (optional)"}</label>
                    <textarea
                        id="friday-lock-note"
                        rows="3"
                        class="oled-input"
                        maxlength="500"
                        placeholder="Short note on what makes it shipped."
                        value={(*note).clone()}
                        oninput={on_note}
                    />
                </div>

                <button
                    r#type="button"
                    class={classes!("option-row", (*shipped).then_some("selected"))}
                    onclick={on_toggle_shipped}
                >
                    <span style="font-size:14px;font-weight:500;">
                        {if *shipped { "Marked as shipped" } else { "Mark as shipped" }}
                    </span>
                    <span class={classes!("check-circle", (*shipped).then_some("on"))}>
                        {if *shipped { icons::check(14, 2.75) } else { html! {} }}
                    </span>
                </button>

                <div class="modal-footer end" style="padding-top:8px;">
                    <button r#type="button" class="oled-btn-secondary" onclick={on_cancel}>
                        {"Cancel"}
                    </button>
                    <button r#type="submit" class="oled-btn-primary">
                        {"Save Lock"}
                    </button>
                </div>
            </form>
        </Modal>
    }
}
