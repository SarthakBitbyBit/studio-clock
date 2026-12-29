use web_sys::{HtmlElement, HtmlInputElement, KeyboardEvent};
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct InlineTargetEditorProps {
    pub initial_value: String,
    #[prop_or(200)]
    pub max_length: usize,
    #[prop_or_else(|| AttrValue::from("Target text"))]
    pub aria_label: AttrValue,
    #[prop_or_else(|| AttrValue::from("Edit target text…"))]
    pub placeholder: AttrValue,
    pub on_save: Callback<String>,
    pub on_cancel: Callback<()>,
}

#[function_component(InlineTargetEditor)]
pub fn inline_target_editor(props: &InlineTargetEditorProps) -> Html {
    let draft = use_state(|| props.initial_value.clone());
    let input_ref = use_node_ref();

    {
        let input_ref = input_ref.clone();
        use_effect_with((), move |_| {
            if let Some(el) = input_ref.cast::<HtmlElement>() {
                let _ = el.focus();
            }
            || ()
        });
    }

    let on_input = {
        let draft = draft.clone();
        Callback::from(move |e: InputEvent| {
            let el: HtmlInputElement = e.target_unchecked_into();
            draft.set(el.value());
        })
    };

    let on_keydown = {
        let on_cancel = props.on_cancel.clone();
        Callback::from(move |e: KeyboardEvent| {
            if e.key() == "Escape" {
                e.prevent_default();
                on_cancel.emit(());
            }
        })
    };

    let on_submit = {
        let draft = draft.clone();
        let on_save = props.on_save.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let trimmed = draft.trim().to_string();
            if trimmed.is_empty() {
                return;
            }
            on_save.emit(trimmed);
        })
    };

    let on_cancel = {
        let cb = props.on_cancel.clone();
        Callback::from(move |_: MouseEvent| cb.emit(()))
    };

    let can_save = !draft.trim().is_empty();

    html! {
        <form class="inline-target-form" onsubmit={on_submit}>
            <input
                ref={input_ref}
                type="text"
                class="oled-input"
                maxlength={props.max_length.to_string()}
                aria-label={props.aria_label.clone()}
                placeholder={props.placeholder.clone()}
                value={(*draft).clone()}
                oninput={on_input}
                onkeydown={on_keydown}
                required={true}
            />
            <div class="inline-target-actions">
                <button type="submit" class="oled-btn-primary compact" disabled={!can_save}>
                    {"Save"}
                </button>
                <button type="button" class="oled-btn-secondary compact" onclick={on_cancel}>
                    {"Cancel"}
                </button>
            </div>
        </form>
    }
}
