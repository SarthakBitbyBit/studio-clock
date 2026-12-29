use yew::prelude::*;

use crate::components::modal::Modal;
use crate::icons;
use crate::types::HoursCardRange;

#[derive(Properties, PartialEq)]
pub struct HoursCardModalProps {
    pub open: bool,
    pub range: HoursCardRange,
    pub on_close: Callback<()>,
    pub on_select_range: Callback<HoursCardRange>,
    pub on_open_settings: Callback<()>,
}

#[function_component(HoursCardModal)]
pub fn hours_card_modal(props: &HoursCardModalProps) -> Html {
    let options = [
        (HoursCardRange::Week, "This week", "Monday through Sunday total"),
        (HoursCardRange::Last7Days, "Last 7 days", "Rolling 7-day window"),
        (HoursCardRange::All, "All time", "Cumulative logged studio hours"),
    ];

    let on_full = {
        let on_close = props.on_close.clone();
        let on_open_settings = props.on_open_settings.clone();
        Callback::from(move |_: MouseEvent| {
            on_close.emit(());
            on_open_settings.emit(());
        })
    };

    let on_done = {
        let on_close = props.on_close.clone();
        Callback::from(move |_: MouseEvent| on_close.emit(()))
    };

    html! {
        <Modal
            open={props.open}
            title="Hours Display"
            subtitle={Some(AttrValue::from("Choose the timeframe shown on the Hours logged card."))}
            on_close={props.on_close.clone()}
        >
            <div class="form-stack tight">
                {for options.iter().map(|&(opt, title, desc)| {
                    let selected = props.range == opt;
                    let on_select = props.on_select_range.clone();
                    let on_close = props.on_close.clone();
                    let onclick = Callback::from(move |_: MouseEvent| {
                        on_select.emit(opt);
                        on_close.emit(());
                    });
                    html! {
                        <button
                            r#type="button"
                            class={classes!("option-row", selected.then_some("selected"))}
                            {onclick}
                        >
                            <div>
                                <div class="fw-600" style="font-size:14.5px;">{ title }</div>
                                <div class="muted" style="font-size:12.5px;margin-top:2px;">{ desc }</div>
                            </div>
                            {if selected { icons::check(16, 2.5) } else { html! {} }}
                        </button>
                    }
                })}
            </div>

            <div class="modal-footer-border" style="margin-top:20px;">
                <button r#type="button" class="oled-btn-ghost" onclick={on_full}>
                    {"Edit weekly goal…"}
                </button>
                <button r#type="button" class="oled-btn-secondary compact" onclick={on_done}>
                    {"Done"}
                </button>
            </div>
        </Modal>
    }
}
