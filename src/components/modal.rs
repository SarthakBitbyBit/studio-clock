use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use web_sys::KeyboardEvent;
use yew::prelude::*;

use crate::icons;

#[derive(Properties, PartialEq)]
pub struct ModalProps {
    pub open: bool,
    pub title: AttrValue,
    #[prop_or_default]
    pub subtitle: Option<AttrValue>,
    #[prop_or(false)]
    pub wide: bool,
    pub on_close: Callback<()>,
    pub children: Children,
}

#[function_component(Modal)]
pub fn modal(props: &ModalProps) -> Html {
    let open = props.open;
    let on_close_ref = use_mut_ref(|| props.on_close.clone());
    *on_close_ref.borrow_mut() = props.on_close.clone();

    use_effect_with(open, move |is_open| {
        let mut cleanup_listener: Option<(web_sys::Document, Closure<dyn FnMut(KeyboardEvent)>)> =
            None;
        let mut restore_overflow: Option<(web_sys::HtmlElement, String)> = None;

        if *is_open {
            if let Some(window) = web_sys::window() {
                if let Some(doc) = window.document() {
                    if let Some(body) = doc.body() {
                        let style = body.style();
                        let prev = style.get_property_value("overflow").unwrap_or_default();
                        let _ = style.set_property("overflow", "hidden");
                        restore_overflow = Some((body, prev));
                    }

                    let cb_ref = on_close_ref.clone();
                    let listener = Closure::<dyn FnMut(KeyboardEvent)>::wrap(Box::new(
                        move |e: KeyboardEvent| {
                            if e.key() == "Escape" {
                                cb_ref.borrow().emit(());
                            }
                        },
                    ));
                    let _ = doc.add_event_listener_with_callback(
                        "keydown",
                        listener.as_ref().unchecked_ref(),
                    );
                    cleanup_listener = Some((doc, listener));
                }
            }
        }

        move || {
            if let Some((doc, listener)) = cleanup_listener {
                let _ = doc.remove_event_listener_with_callback(
                    "keydown",
                    listener.as_ref().unchecked_ref(),
                );
            }
            if let Some((body, prev)) = restore_overflow {
                let _ = body.style().set_property("overflow", &prev);
            }
        }
    });

    if !props.open {
        return html! {};
    }

    let on_backdrop = {
        let cb = props.on_close.clone();
        Callback::from(move |_: MouseEvent| cb.emit(()))
    };

    let stop_prop = Callback::from(|e: MouseEvent| {
        e.stop_propagation();
    });

    let on_close_btn = {
        let cb = props.on_close.clone();
        Callback::from(move |_: MouseEvent| cb.emit(()))
    };

    let panel_class = classes!("modal-panel", props.wide.then_some("wide"));

    html! {
        <div
            class="modal-backdrop"
            role="dialog"
            aria-modal="true"
            aria-label={props.title.clone()}
            onclick={on_backdrop}
        >
            <div class={panel_class} onclick={stop_prop}>
                <div class="modal-header">
                    <div style="min-width:0;">
                        <h2 class="modal-title">{ &props.title }</h2>
                        {if let Some(ref sub) = props.subtitle {
                            html! { <p class="modal-subtitle">{ sub }</p> }
                        } else {
                            html! {}
                        }}
                    </div>
                    <button
                        r#type="button"
                        class="modal-close-btn"
                        aria-label="Close modal"
                        onclick={on_close_btn}
                    >
                        { icons::close_x(16, 2.0) }
                    </button>
                </div>

                { for props.children.iter() }
            </div>
        </div>
    }
}
