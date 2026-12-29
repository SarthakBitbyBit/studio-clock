use yew::prelude::*;

use crate::date::format_elapsed_clock;
use crate::icons;
use crate::stats::get_elapsed_ms;
use crate::types::ActiveShift;

#[derive(Properties, PartialEq)]
pub struct ActiveShiftBannerProps {
    pub shift: ActiveShift,
    pub now_ms: i64,
    pub on_toggle_pause: Callback<()>,
    pub on_clock_out: Callback<()>,
}

#[function_component(ActiveShiftBanner)]
pub fn active_shift_banner(props: &ActiveShiftBannerProps) -> Html {
    let shift = &props.shift;
    let elapsed_ms = get_elapsed_ms(shift, props.now_ms);
    let status_text = if shift.is_paused { "Paused" } else { "In shift" };
    let dot_class = classes!("live-dot", shift.is_paused.then_some("paused"));

    let on_pause = {
        let cb = props.on_toggle_pause.clone();
        Callback::from(move |_: MouseEvent| cb.emit(()))
    };

    let on_clock_out = {
        let cb = props.on_clock_out.clone();
        Callback::from(move |_: MouseEvent| cb.emit(()))
    };

    html! {
        <div role="region" aria-label="Active shift timer" class="bento-card active-banner">
            <div class="active-banner-inner">
                <div style="min-width:0;flex:1;">
                    <div class="active-status-row">
                        <span class={dot_class} aria-hidden="true" />
                        <span class="active-dept">
                            { format!("{} · {status_text}", shift.department_id.name()) }
                        </span>
                    </div>
                    <p class="active-objective">{ &shift.objective }</p>
                </div>

                <div class="active-controls">
                    <span class="active-clock tabular-nums">
                        { format_elapsed_clock(elapsed_ms) }
                    </span>

                    <div class="btn-group">
                        <button
                            r#type="button"
                            class="pause-circle-btn"
                            aria-label={if shift.is_paused { "Resume shift" } else { "Pause shift" }}
                            title={if shift.is_paused { "Resume" } else { "Pause" }}
                            onclick={on_pause}
                        >
                            {if shift.is_paused { icons::play(16) } else { icons::pause(16) }}
                        </button>

                        <button
                            r#type="button"
                            class="oled-btn-primary compact"
                            onclick={on_clock_out}
                        >
                            { icons::stop_square(11) }
                            {"Clock Out"}
                        </button>
                    </div>
                </div>
            </div>
        </div>
    }
}
