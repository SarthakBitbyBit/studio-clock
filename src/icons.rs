use yew::prelude::*;

pub fn sliders_horizontal(size: u32, stroke_width: f32) -> Html {
    let s = size.to_string();
    let sw = stroke_width.to_string();
    html! {
        <svg width={s.clone()} height={s} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width={sw} stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <line x1="21" x2="14" y1="4" y2="4" />
            <line x1="10" x2="3" y1="4" y2="4" />
            <line x1="21" x2="12" y1="12" y2="12" />
            <line x1="8" x2="3" y1="12" y2="12" />
            <line x1="21" x2="16" y1="20" y2="20" />
            <line x1="12" x2="3" y1="20" y2="20" />
            <line x1="14" x2="14" y1="2" y2="6" />
            <line x1="8" x2="8" y1="10" y2="14" />
            <line x1="16" x2="16" y1="18" y2="22" />
        </svg>
    }
}

pub fn plus(size: u32, stroke_width: f32) -> Html {
    let s = size.to_string();
    let sw = stroke_width.to_string();
    html! {
        <svg width={s.clone()} height={s} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width={sw} stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M5 12h14" />
            <path d="M12 5v14" />
        </svg>
    }
}

pub fn minus(size: u32, stroke_width: f32) -> Html {
    let s = size.to_string();
    let sw = stroke_width.to_string();
    html! {
        <svg width={s.clone()} height={s} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width={sw} stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M5 12h14" />
        </svg>
    }
}

pub fn layout_grid(size: u32, stroke_width: f32) -> Html {
    let s = size.to_string();
    let sw = stroke_width.to_string();
    html! {
        <svg width={s.clone()} height={s} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width={sw} stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <rect width="7" height="7" x="3" y="3" rx="1.2" />
            <rect width="7" height="7" x="14" y="3" rx="1.2" />
            <rect width="7" height="7" x="14" y="14" rx="1.2" />
            <rect width="7" height="7" x="3" y="14" rx="1.2" />
        </svg>
    }
}

pub fn calendar(size: u32, stroke_width: f32) -> Html {
    let s = size.to_string();
    let sw = stroke_width.to_string();
    html! {
        <svg width={s.clone()} height={s} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width={sw} stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M8 2v4" />
            <path d="M16 2v4" />
            <rect width="18" height="18" x="3" y="4" rx="2" />
            <path d="M3 10h18" />
        </svg>
    }
}

pub fn bar_chart_3(size: u32, stroke_width: f32) -> Html {
    let s = size.to_string();
    let sw = stroke_width.to_string();
    html! {
        <svg width={s.clone()} height={s} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width={sw} stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M3 3v18h18" />
            <path d="M18 17V9" />
            <path d="M13 17V5" />
            <path d="M8 17v-3" />
        </svg>
    }
}

pub fn message_square(size: u32, stroke_width: f32) -> Html {
    let s = size.to_string();
    let sw = stroke_width.to_string();
    html! {
        <svg width={s.clone()} height={s} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width={sw} stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z" />
        </svg>
    }
}

pub fn check(size: u32, stroke_width: f32) -> Html {
    let s = size.to_string();
    let sw = stroke_width.to_string();
    html! {
        <svg width={s.clone()} height={s} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width={sw} stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M20 6 9 17l-5-5" />
        </svg>
    }
}

pub fn close_x(size: u32, stroke_width: f32) -> Html {
    let s = size.to_string();
    let sw = stroke_width.to_string();
    html! {
        <svg width={s.clone()} height={s} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width={sw} stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M18 6 6 18" />
            <path d="m6 6 12 12" />
        </svg>
    }
}

pub fn play(size: u32) -> Html {
    let s = size.to_string();
    html! {
        <svg width={s.clone()} height={s} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" style="transform: translateX(0.5px)">
            <polygon points="6 3 20 12 6 21 6 3" />
        </svg>
    }
}

pub fn pause(size: u32) -> Html {
    let s = size.to_string();
    html! {
        <svg width={s.clone()} height={s} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <rect x="14" y="4" width="4" height="16" rx="1" />
            <rect x="6" y="4" width="4" height="16" rx="1" />
        </svg>
    }
}

pub fn stop_square(size: u32) -> Html {
    let s = size.to_string();
    html! {
        <svg width={s.clone()} height={s} viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
            <rect x="4" y="4" width="16" height="16" rx="2" />
        </svg>
    }
}

pub fn chevron_left(size: u32) -> Html {
    let s = size.to_string();
    html! {
        <svg width={s.clone()} height={s} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="m15 18-6-6 6-6" />
        </svg>
    }
}

pub fn chevron_right(size: u32) -> Html {
    let s = size.to_string();
    html! {
        <svg width={s.clone()} height={s} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="m9 18 6-6-6-6" />
        </svg>
    }
}

pub fn edit_pencil(size: u32) -> Html {
    let s = size.to_string();
    html! {
        <svg width={s.clone()} height={s} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M12 20h9" />
            <path d="M16.376 3.622a1 1 0 0 1 3.002 3.002L7.368 18.635a2 2 0 0 1-.855.506l-2.872.838a.5.5 0 0 1-.62-.62l.838-2.872a2 2 0 0 1 .506-.854z" />
        </svg>
    }
}

pub fn trash(size: u32) -> Html {
    let s = size.to_string();
    html! {
        <svg width={s.clone()} height={s} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M3 6h18" />
            <path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6" />
            <path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2" />
        </svg>
    }
}

pub fn download(size: u32) -> Html {
    let s = size.to_string();
    html! {
        <svg width={s.clone()} height={s} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" />
            <polyline points="7 10 12 15 17 10" />
            <line x1="12" x2="12" y1="15" y2="3" />
        </svg>
    }
}

pub fn upload(size: u32) -> Html {
    let s = size.to_string();
    html! {
        <svg width={s.clone()} height={s} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" />
            <polyline points="17 8 12 3 7 8" />
            <line x1="12" x2="12" y1="3" y2="15" />
        </svg>
    }
}

pub fn log_in(size: u32) -> Html {
    let s = size.to_string();
    html! {
        <svg width={s.clone()} height={s} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M15 3h4a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2h-4" />
            <polyline points="10 17 15 12 10 7" />
            <line x1="15" x2="3" y1="12" y2="12" />
        </svg>
    }
}

pub fn log_out(size: u32) -> Html {
    let s = size.to_string();
    html! {
        <svg width={s.clone()} height={s} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4" />
            <polyline points="16 17 21 12 16 7" />
            <line x1="21" x2="9" y1="12" y2="12" />
        </svg>
    }
}

pub fn refresh(size: u32) -> Html {
    let s = size.to_string();
    html! {
        <svg width={s.clone()} height={s} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8" />
            <path d="M21 3v5h-5" />
            <path d="M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16" />
            <path d="M8 16H3v5" />
        </svg>
    }
}

pub fn studio_mark(size: u32) -> Html {
    let s = size.to_string();
    html! {
        <svg width={s.clone()} height={s} viewBox="0 0 24 24" fill="none" aria-hidden="true">
            <circle cx="12" cy="12" r="8.2" stroke="#2C2C30" stroke-width="2.4" />
            <path d="M 12 3.8 A 8.2 8.2 0 1 1 4.4 15.1" stroke="#FFFFFF" stroke-width="2.4" stroke-linecap="round" />
            <circle cx="12" cy="12" r="1.6" fill="#FFFFFF" />
        </svg>
    }
}

pub fn compass(size: u32, stroke_width: f32) -> Html {
    let s = size.to_string();
    let sw = stroke_width.to_string();
    html! {
        <svg width={s.clone()} height={s} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width={sw} stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <circle cx="12" cy="12" r="10" />
            <polygon points="16.24 7.76 14.12 14.12 7.76 16.24 9.88 9.88 16.24 7.76" />
        </svg>
    }
}

pub fn briefcase(size: u32, stroke_width: f32) -> Html {
    let s = size.to_string();
    let sw = stroke_width.to_string();
    html! {
        <svg width={s.clone()} height={s} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width={sw} stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M16 20V4a2 2 0 0 0-2-2h-4a2 2 0 0 0-2 2v16" />
            <rect width="20" height="14" x="2" y="6" rx="2" />
        </svg>
    }
}

pub fn alert_triangle(size: u32) -> Html {
    let s = size.to_string();
    html! {
        <svg width={s.clone()} height={s} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3" />
            <path d="M12 9v4" />
            <path d="M12 17h.01" />
        </svg>
    }
}

pub fn arrow_right(size: u32) -> Html {
    let s = size.to_string();
    html! {
        <svg width={s.clone()} height={s} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M5 12h14" />
            <path d="m12 5 7 7-7 7" />
        </svg>
    }
}

pub fn skip_forward(size: u32) -> Html {
    let s = size.to_string();
    html! {
        <svg width={s.clone()} height={s} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <polygon points="5 4 15 12 5 20 5 4" />
            <line x1="19" x2="19" y1="5" y2="19" />
        </svg>
    }
}

pub fn external_link(size: u32) -> Html {
    let s = size.to_string();
    html! {
        <svg width={s.clone()} height={s} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M15 3h6v6" />
            <path d="M10 14 21 3" />
            <path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6" />
        </svg>
    }
}

pub fn clock_icon(size: u32) -> Html {
    let s = size.to_string();
    html! {
        <svg width={s.clone()} height={s} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <circle cx="12" cy="12" r="10" />
            <polyline points="12 6 12 12 16 14" />
        </svg>
    }
}

pub fn search(size: u32) -> Html {
    let s = size.to_string();
    html! {
        <svg width={s.clone()} height={s} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <circle cx="11" cy="11" r="8" />
            <path d="m21 21-4.3-4.3" />
        </svg>
    }
}

pub fn chevron_down(size: u32) -> Html {
    let s = size.to_string();
    html! {
        <svg width={s.clone()} height={s} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="m6 9 6 6 6-6" />
        </svg>
    }
}

pub fn chevron_up(size: u32) -> Html {
    let s = size.to_string();
    html! {
        <svg width={s.clone()} height={s} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="m18 15-6-6-6 6" />
        </svg>
    }
}

#[allow(dead_code)]
pub fn copy_icon(size: u32) -> Html {
    let s = size.to_string();
    html! {
        <svg width={s.clone()} height={s} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <rect width="14" height="14" x="8" y="8" rx="2" ry="2" />
            <path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2" />
        </svg>
    }
}

pub fn lock_icon(size: u32) -> Html {
    let s = size.to_string();
    html! {
        <svg width={s.clone()} height={s} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <rect width="18" height="11" x="3" y="11" rx="2" ry="2" />
            <path d="M7 11V7a5 5 0 0 1 10 0v4" />
        </svg>
    }
}
