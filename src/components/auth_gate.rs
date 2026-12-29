use yew::prelude::*;

use crate::icons;

#[derive(Properties, PartialEq)]
pub struct AuthGateProps {
    pub auth_error: Option<String>,
    pub on_sign_in: Callback<()>,
    pub on_continue_locally: Callback<()>,
}

#[function_component(AuthGate)]
pub fn auth_gate(props: &AuthGateProps) -> Html {
    let busy = use_state(|| false);

    let on_google = {
        let cb = props.on_sign_in.clone();
        let busy = busy.clone();
        Callback::from(move |_: MouseEvent| {
            if *busy {
                return;
            }
            busy.set(true);
            cb.emit(());
            let busy_reset = busy.clone();
            gloo_timers::callback::Timeout::new(6000, move || {
                busy_reset.set(false);
            })
            .forget();
        })
    };

    let on_local = {
        let cb = props.on_continue_locally.clone();
        Callback::from(move |_: MouseEvent| cb.emit(()))
    };

    html! {
        <div class="auth-screen">
            <div class="bento-card auth-card">
                <div class="auth-logo">
                    { icons::studio_mark(34) }
                </div>

                <h1 class="page-title" style="margin-bottom:8px;">{"Studio"}</h1>
                <p class="text-sm muted" style="line-height:1.5;margin:0;">
                    {"Offline-first shift clock for writing, directing, acting, and shipping Friday Locks."}
                </p>

                {if let Some(ref err) = props.auth_error {
                    html! {
                        <p class="notice-box strong" style="margin-top:16px;">{ err }</p>
                    }
                } else {
                    html! {}
                }}

                <div class="form-stack tight" style="margin-top:28px;">
                    <button
                        r#type="button"
                        class="oled-btn-primary"
                        style="width:100%;padding:12px 20px;"
                        disabled={*busy}
                        onclick={on_google}
                    >
                        { icons::log_in(16) }
                        {if *busy { "Signing in…" } else { "Sign in with Google" }}
                    </button>

                    <button
                        r#type="button"
                        class="oled-btn-ghost"
                        style="width:100%;"
                        onclick={on_local}
                    >
                        {"Continue offline on this device"}
                    </button>
                </div>
            </div>
        </div>
    }
}
