use yew::prelude::*;

use crate::icons;
use crate::types::{SyncStatus, TabId};

#[derive(Properties, PartialEq)]
pub struct NavShellProps {
    pub active_tab: TabId,
    pub on_select_tab: Callback<TabId>,
    pub on_open_settings: Callback<()>,
    pub sync_status: SyncStatus,
}

fn nav_icon(tab: TabId, size: u32, stroke: f32) -> Html {
    match tab {
        TabId::Dashboard => icons::layout_grid(size, stroke),
        TabId::Calendar => icons::calendar(size, stroke),
        TabId::Stats => icons::bar_chart_3(size, stroke),
        TabId::Review => icons::message_square(size, stroke),
    }
}

fn nav_label(tab: TabId) -> &'static str {
    match tab {
        TabId::Dashboard => "Studio",
        TabId::Calendar => "History",
        TabId::Stats => "Stats",
        TabId::Review => "Sunday Review",
    }
}

#[function_component(NavShell)]
pub fn nav_shell(props: &NavShellProps) -> Html {
    let tabs = [TabId::Dashboard, TabId::Calendar, TabId::Stats, TabId::Review];

    let on_logo = {
        let cb = props.on_select_tab.clone();
        Callback::from(move |_: MouseEvent| cb.emit(TabId::Dashboard))
    };

    let on_settings = {
        let cb = props.on_open_settings.clone();
        Callback::from(move |_: MouseEvent| cb.emit(()))
    };

    let dot_class = classes!("sync-dot", "lg", props.sync_status.class_name());
    let dot_title = format!("Status: {}", props.sync_status.label());

    html! {
        <>
            // Desktop slim left vertical icon rail
            <aside class="desktop-rail" aria-label="Primary navigation">
                <button r#type="button" class="rail-logo-btn" aria-label="Studio Clock home" onclick={on_logo}>
                    { icons::studio_mark(22) }
                </button>

                <nav class="rail-nav">
                    {for tabs.iter().map(|&tab| {
                        let active = props.active_tab == tab;
                        let cb = props.on_select_tab.clone();
                        let onclick = Callback::from(move |_: MouseEvent| cb.emit(tab));
                        let cls = classes!("rail-icon-btn", active.then_some("active"));
                        let label = nav_label(tab);
                        let stroke = if active { 2.1 } else { 1.75 };
                        html! {
                            <button
                                r#type="button"
                                class={cls}
                                aria-label={label}
                                aria-current={active.then_some("page")}
                                title={label}
                                {onclick}
                            >
                                { nav_icon(tab, 22, stroke) }
                            </button>
                        }
                    })}
                </nav>

                <div class="rail-footer">
                    <span class={dot_class} title={dot_title.clone()} aria-label={dot_title} />
                    <button
                        r#type="button"
                        class="rail-icon-btn"
                        aria-label="Settings"
                        title="Settings"
                        onclick={on_settings}
                    >
                        { icons::sliders_horizontal(19, 1.75) }
                    </button>
                </div>
            </aside>

            // Mobile fixed bottom navigation bar
            <nav class="mobile-nav" aria-label="Primary navigation">
                <div class="mobile-nav-inner">
                    {for tabs.iter().map(|&tab| {
                        let active = props.active_tab == tab;
                        let cb = props.on_select_tab.clone();
                        let onclick = Callback::from(move |_: MouseEvent| cb.emit(tab));
                        let cls = classes!("mobile-nav-btn", active.then_some("active"));
                        let label = nav_label(tab);
                        let stroke = if active { 2.15 } else { 1.75 };
                        html! {
                            <button
                                r#type="button"
                                class={cls}
                                aria-label={label}
                                aria-current={active.then_some("page")}
                                {onclick}
                            >
                                { nav_icon(tab, 23, stroke) }
                            </button>
                        }
                    })}
                </div>
            </nav>
        </>
    }
}
