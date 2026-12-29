use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct RingProps {
    pub progress: f64,
    pub value: AttrValue,
    #[prop_or(64)]
    pub size: u32,
    #[prop_or(4.0)]
    pub stroke_width: f64,
}

#[function_component(Ring)]
pub fn ring(props: &RingProps) -> Html {
    let clamped = if props.progress.is_finite() {
        props.progress.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let s = props.size as f64;
    let sw = props.stroke_width;
    let radius = (s - sw) / 2.0;
    let circumference = 2.0 * std::f64::consts::PI * radius;
    let dash_offset = circumference * (1.0 - clamped);
    let center = s / 2.0;
    let base_fs = if props.size >= 60 {
        22
    } else if props.size >= 46 {
        17
    } else {
        13
    };
    let char_len = props.value.chars().count();
    let font_size = if props.size >= 60 {
        if char_len >= 6 {
            13
        } else if char_len >= 4 {
            15
        } else {
            base_fs
        }
    } else {
        base_fs
    };

    let size_px = format!("width:{}px;height:{}px;", props.size, props.size);
    let size_attr = props.size.to_string();
    let view_box = format!("0 0 {} {}", props.size, props.size);
    let c_str = format!("{center:.3}");
    let r_str = format!("{radius:.3}");
    let sw_str = format!("{sw:.2}");
    let circ_str = format!("{circumference:.3}");
    let off_str = format!("{dash_offset:.3}");
    let fs_style = format!("font-size:{font_size}px;");

    html! {
        <div class="ring-wrap" style={size_px}>
            <svg
                class="ring-svg"
                width={size_attr.clone()}
                height={size_attr}
                viewBox={view_box}
                aria-hidden="true"
            >
                <circle
                    cx={c_str.clone()}
                    cy={c_str.clone()}
                    r={r_str.clone()}
                    fill="none"
                    stroke="#2C2C30"
                    stroke-width={sw_str.clone()}
                />
                {if clamped > 0.0 {
                    html! {
                        <circle
                            class="ring-arc"
                            cx={c_str.clone()}
                            cy={c_str}
                            r={r_str}
                            fill="none"
                            stroke="#FFFFFF"
                            stroke-width={sw_str}
                            stroke-linecap="round"
                            stroke-dasharray={circ_str}
                            stroke-dashoffset={off_str}
                        />
                    }
                } else {
                    html! {}
                }}
            </svg>
            <span class="ring-value tabular-nums" style={fs_style}>
                { &props.value }
            </span>
        </div>
    }
}
