use std::collections::{BTreeMap, BTreeSet};
use web_sys::{HtmlInputElement, HtmlSelectElement};
use yew::prelude::*;

use crate::icons;
use crate::roadmap_engine::{
    get_active_tier, get_current_roadmap_week, get_effective_load, WEEKDAY_NAMES,
};
use crate::types::{
    CapacityTier, DepartmentId, RoadmapPack, RoadmapTask, RoadmapWeek, RoadmapWeekProgress,
    WeekLoadType,
};

#[derive(Properties, PartialEq)]
pub struct RoadmapViewProps {
    pub roadmap_pack: Option<RoadmapPack>,
    pub roadmap_progress: BTreeMap<String, RoadmapWeekProgress>,
    pub now_ms: i64,
    pub has_active_shift: bool,
    pub on_select_tier: Callback<(String, CapacityTier)>,
    pub on_set_load_override: Callback<(String, Option<WeekLoadType>)>,
    pub on_toggle_task: Callback<(String, String, Option<bool>)>,
    pub on_start_task_shift: Callback<(DepartmentId, String, String)>,
    pub on_open_settings: Callback<()>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RoadmapBrowseMode {
    ByCategory,
    ByWeek,
}

const QUARTERS: [&str; 11] = [
    "ALL",
    "Preflight",
    "Q1",
    "Q2",
    "Q3",
    "Q4",
    "Q5",
    "Q6",
    "Q7",
    "Q8",
    "GATES",
];

#[function_component(RoadmapView)]
pub fn roadmap_view(props: &RoadmapViewProps) -> Html {
    let weeks = props
        .roadmap_pack
        .as_ref()
        .map(|p| p.weeks.as_slice())
        .unwrap_or(&[]);

    let current_res = get_current_roadmap_week(weeks, props.now_ms);
    let default_quarter = current_res
        .as_ref()
        .map(|r| r.week.quarter.clone())
        .unwrap_or_else(|| "ALL".to_string());
    let default_week_key = current_res
        .as_ref()
        .map(|r| r.week.week_key.clone())
        .unwrap_or_default();

    let browse_mode = use_state(|| RoadmapBrowseMode::ByCategory);
    let quarter_filter = use_state(|| "ALL".to_string());
    let cat_filter = use_state(|| None::<DepartmentId>);
    let search = use_state(String::new);
    let expanded_week = use_state(|| default_week_key.clone());
    let expanded_cats = use_state(|| {
        let mut s = BTreeSet::new();
        s.insert(DepartmentId::WritersRoom);
        s
    });
    let initialized_pack = use_mut_ref(|| !default_week_key.is_empty());

    {
        let expanded_week = expanded_week.clone();
        let initialized_pack = initialized_pack.clone();
        let def_wk = default_week_key.clone();
        use_effect_with(def_wk, move |wk| {
            if !wk.is_empty() && !*initialized_pack.borrow() {
                *initialized_pack.borrow_mut() = true;
                expanded_week.set(wk.clone());
            }
            || ()
        });
    }

    if weeks.is_empty() {
        let on_open = {
            let cb = props.on_open_settings.clone();
            Callback::from(move |_: MouseEvent| cb.emit(()))
        };
        return html! {
            <section class="bento-card panel-pad" style="text-align:center;padding:48px 24px;">
                <div style="display:inline-flex;align-items:center;justify-content:center;width:48px;height:48px;border-radius:16px;border:1px solid rgba(255,255,255,0.08);background:#121216;margin-bottom:16px;">
                    { icons::lock_icon(22) }
                </div>
                <h2 class="cal-title">{"No Private Roadmap Linked"}</h2>
                <p class="muted" style="max-width:420px;margin:8px auto 20px;font-size:13.5px;line-height:1.5;">
                    {"Your roadmap tasks are private to your Google account and never baked into the public site. Sign in or import your private roadmap JSON file from Settings."}
                </p>
                <button type="button" class="oled-btn-primary" onclick={on_open}>
                    { icons::upload(15) }
                    {"Open Settings & Import JSON"}
                </button>
            </section>
        };
    }

    let q_lower = search.trim().to_lowercase();
    let filtered: Vec<&RoadmapWeek> = weeks
        .iter()
        .filter(|w| {
            let qf = quarter_filter.as_str();
            if qf == "GATES" && w.gate.is_none() {
                return false;
            }
            if qf != "ALL" && qf != "GATES" && w.quarter != qf {
                return false;
            }
            if q_lower.is_empty() {
                return true;
            }
            w.objective.to_lowercase().contains(&q_lower)
                || w.deliverable.to_lowercase().contains(&q_lower)
                || w.gate
                    .as_ref()
                    .map(|g| g.title.to_lowercase().contains(&q_lower))
                    .unwrap_or(false)
                || w.tasks.iter().any(|t| {
                    t.title.to_lowercase().contains(&q_lower)
                        || t.project_tag.as_str().to_lowercase().contains(&q_lower)
                        || t.department_id.name().to_lowercase().contains(&q_lower)
                })
        })
        .collect();

    let on_jump_current = {
        let browse_mode = browse_mode.clone();
        let quarter_filter = quarter_filter.clone();
        let expanded_week = expanded_week.clone();
        let search = search.clone();
        let q = default_quarter.clone();
        let wk = default_week_key.clone();
        Callback::from(move |_: MouseEvent| {
            browse_mode.set(RoadmapBrowseMode::ByWeek);
            quarter_filter.set(q.clone());
            expanded_week.set(wk.clone());
            search.set(String::new());
        })
    };

    let on_search = {
        let search = search.clone();
        Callback::from(move |e: InputEvent| {
            let el: HtmlInputElement = e.target_unchecked_into();
            search.set(el.value());
        })
    };

    let jump_label = current_res
        .as_ref()
        .map(|r| {
            if r.week.week_number == 0 {
                "Jump to current (Preflight)".to_string()
            } else {
                format!("Jump to current (W{})", r.week.week_number)
            }
        })
        .unwrap_or_else(|| "Jump to current".to_string());

    let pack_title = props
        .roadmap_pack
        .as_ref()
        .map(|p| p.label.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("104-Week Unified Master Plan");

    // Pre-group every task across filtered weeks into the 4 categories
    let mut by_cat: BTreeMap<DepartmentId, Vec<(&RoadmapWeek, &RoadmapTask, bool)>> =
        BTreeMap::new();
    for &dept in &DepartmentId::ALL {
        by_cat.insert(dept, Vec::new());
    }
    for week in &filtered {
        let done_set: BTreeSet<&str> = props
            .roadmap_progress
            .get(&week.week_key)
            .map(|p| p.completed_task_ids.iter().map(|s| s.as_str()).collect())
            .unwrap_or_default();
        for task in &week.tasks {
            if !q_lower.is_empty()
                && !task.title.to_lowercase().contains(&q_lower)
                && !task.project_tag.as_str().to_lowercase().contains(&q_lower)
                && !task.department_id.name().to_lowercase().contains(&q_lower)
                && !week.objective.to_lowercase().contains(&q_lower)
            {
                continue;
            }
            let done = done_set.contains(task.id.as_str());
            if let Some(bucket) = by_cat.get_mut(&task.department_id) {
                bucket.push((week, task, done));
            }
        }
    }

    let total_tasks: usize = by_cat.values().map(|v| v.len()).sum();

    html! {
        <div class="stats-stack">
            <section class="bento-card panel-pad">
                <div style="display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:12px;">
                    <div>
                        <h2 class="cal-title">{ pack_title }</h2>
                        <p class="muted tabular-nums" style="margin:2px 0 0;font-size:12.5px;">
                            { format!("{} weeks · {} tasks across 4 categories", weeks.len(), total_tasks) }
                        </p>
                    </div>
                    <div class="btn-group">
                        <div class="tier-group" role="group" aria-label="Roadmap view mode">
                            <button
                                type="button"
                                class={classes!("tier-pill", (*browse_mode == RoadmapBrowseMode::ByCategory).then_some("active"))}
                                onclick={{
                                    let m = browse_mode.clone();
                                    Callback::from(move |_: MouseEvent| m.set(RoadmapBrowseMode::ByCategory))
                                }}
                            >
                                {"4 Categories"}
                            </button>
                            <button
                                type="button"
                                class={classes!("tier-pill", (*browse_mode == RoadmapBrowseMode::ByWeek).then_some("active"))}
                                onclick={{
                                    let m = browse_mode.clone();
                                    Callback::from(move |_: MouseEvent| m.set(RoadmapBrowseMode::ByWeek))
                                }}
                            >
                                {"By Week"}
                            </button>
                        </div>
                        <button type="button" class="oled-btn-secondary compact" onclick={on_jump_current}>
                            { jump_label }
                        </button>
                    </div>
                </div>

                {if *browse_mode == RoadmapBrowseMode::ByCategory {
                    html! {
                        <div class="pill-filter-row" style="margin-top:14px;">
                            <button
                                type="button"
                                class={classes!("pill-filter-btn", cat_filter.is_none().then_some("active"))}
                                onclick={{
                                    let cf = cat_filter.clone();
                                    Callback::from(move |_: MouseEvent| cf.set(None))
                                }}
                            >
                                { format!("All 4 ({total_tasks})") }
                            </button>
                            {for DepartmentId::ALL.iter().map(|&dept| {
                                let count = by_cat.get(&dept).map(|v| v.len()).unwrap_or(0);
                                let active = *cat_filter == Some(dept);
                                let cf = cat_filter.clone();
                                let ec = expanded_cats.clone();
                                let onclick = Callback::from(move |_: MouseEvent| {
                                    cf.set(Some(dept));
                                    let mut next = (*ec).clone();
                                    next.insert(dept);
                                    ec.set(next);
                                });
                                html! {
                                    <button
                                        key={dept.as_str()}
                                        type="button"
                                        class={classes!("pill-filter-btn", active.then_some("active"))}
                                        {onclick}
                                    >
                                        { format!("{} ({count})", dept.name()) }
                                    </button>
                                }
                            })}
                        </div>
                    }
                } else {
                    html! {}
                }}

                <div class="pill-filter-row" style="margin-top:10px;">
                    {for QUARTERS.iter().map(|&q| {
                        let active = quarter_filter.as_str() == q;
                        let quarter_filter = quarter_filter.clone();
                        let onclick = Callback::from(move |_: MouseEvent| quarter_filter.set(q.to_string()));
                        let label = if q == "ALL" {
                            format!("All {}", weeks.len())
                        } else if q == "GATES" {
                            "Gates".to_string()
                        } else {
                            q.to_string()
                        };
                        html! {
                            <button
                                type="button"
                                class={classes!("pill-filter-btn", active.then_some("active"))}
                                {onclick}
                            >
                                { label }
                            </button>
                        }
                    })}
                </div>

                <div class="search-wrap">
                    <span class="search-icon">{ icons::search(16) }</span>
                    <input
                        type="text"
                        class="oled-input"
                        placeholder="Search weeks, tasks, categories, tags…"
                        value={(*search).clone()}
                        oninput={on_search}
                    />
                </div>
            </section>

            {if *browse_mode == RoadmapBrowseMode::ByCategory {
                let cats_to_render: Vec<DepartmentId> = match *cat_filter {
                    Some(d) => vec![d],
                    None => DepartmentId::ALL.to_vec(),
                };
                html! {
                    <div class="form-stack tight">
                        {for cats_to_render.into_iter().map(|dept| {
                            let items = by_cat.get(&dept).map(|v| v.as_slice()).unwrap_or(&[]);
                            let done_cnt = items.iter().filter(|(_, _, d)| *d).count();
                            let is_open = expanded_cats.contains(&dept) || !q_lower.is_empty() || cat_filter.is_some();
                            let toggle = {
                                let ec = expanded_cats.clone();
                                Callback::from(move |_: MouseEvent| {
                                    let mut next = (*ec).clone();
                                    if next.contains(&dept) {
                                        next.remove(&dept);
                                    } else {
                                        next.insert(dept);
                                    }
                                    ec.set(next);
                                })
                            };

                            html! {
                                <section key={dept.as_str()} class="bento-card week-card">
                                    <button type="button" class="week-card-head" onclick={toggle}>
                                        <div style="min-width:0;flex:1;">
                                            <h3 style="margin:0;font-size:16px;font-weight:700;letter-spacing:-0.015em;">
                                                { dept.name() }
                                            </h3>
                                            <p class="muted" style="margin:3px 0 0;font-size:12.5px;">
                                                { dept.description() }
                                            </p>
                                        </div>
                                        <div style="display:flex;align-items:center;gap:10px;flex-shrink:0;">
                                            <span class="tabular-nums" style="font-size:12.5px;color:#aeaeb2;font-weight:600;">
                                                { format!("{done_cnt}/{}", items.len()) }
                                            </span>
                                            {if is_open { icons::chevron_up(16) } else { icons::chevron_down(16) }}
                                        </div>
                                    </button>

                                    {if is_open {
                                        html! {
                                            <div class="week-card-body">
                                                {if items.is_empty() {
                                                    html! {
                                                        <p class="muted" style="margin:0;font-size:13px;">
                                                            {"No tasks match this filter."}
                                                        </p>
                                                    }
                                                } else {
                                                    html! {
                                                        <div class="form-stack" style="gap:8px;">
                                                            {for items.iter().map(|&(week, task, checked)| {
                                                                let wk_lbl = if week.week_number == 0 {
                                                                    "Preflight".to_string()
                                                                } else {
                                                                    format!("W{:02}", week.week_number)
                                                                };
                                                                let day_lbl = WEEKDAY_NAMES
                                                                    .get(task.day_offset as usize)
                                                                    .copied()
                                                                    .unwrap_or("Week");
                                                                let on_toggle = {
                                                                    let cb = props.on_toggle_task.clone();
                                                                    let wk = week.week_key.clone();
                                                                    let tid = task.id.clone();
                                                                    Callback::from(move |_: MouseEvent| cb.emit((wk.clone(), tid.clone(), None)))
                                                                };
                                                                let on_start = {
                                                                    let cb = props.on_start_task_shift.clone();
                                                                    let d = task.department_id;
                                                                    let obj = format!("[{}] {}", task.project_tag.as_str(), task.title);
                                                                    let tid = task.id.clone();
                                                                    Callback::from(move |_: MouseEvent| cb.emit((d, obj.clone(), tid.clone())))
                                                                };
                                                                html! {
                                                                    <div key={task.id.clone()} class="queue-row">
                                                                        <div style="display:flex;align-items:flex-start;gap:10px;min-width:0;flex:1;">
                                                                            <button
                                                                                type="button"
                                                                                class={classes!("queue-check-btn", checked.then_some("checked"))}
                                                                                aria-label={format!("Mark {} complete", task.title)}
                                                                                onclick={on_toggle}
                                                                            >
                                                                                { icons::check(12, 2.5) }
                                                                            </button>
                                                                            <div style="min-width:0;">
                                                                                <div class="muted" style="display:flex;flex-wrap:wrap;gap:6px;font-size:11px;align-items:center;">
                                                                                    <span class="tag-badge">{ wk_lbl }</span>
                                                                                    <span>{ day_lbl }</span>
                                                                                    <span class="dim">{"·"}</span>
                                                                                    <span style="display:inline-flex;align-items:center;gap:3px;">
                                                                                        { icons::clock_icon(11) }
                                                                                        { format!("{}m", task.estimated_minutes) }
                                                                                    </span>
                                                                                    <span class="dim">{"·"}</span>
                                                                                    <span>{ format!("[{}]", task.project_tag.as_str()) }</span>
                                                                                </div>
                                                                                <p class={classes!(checked.then_some("line-through"))} style="margin:3px 0 0;font-size:13.5px;font-weight:500;">
                                                                                    { &task.title }
                                                                                </p>
                                                                                {if let Some(ref url) = task.resource_url {
                                                                                    html! {
                                                                                        <a href={url.clone()} target="_blank" rel="noopener noreferrer" class="task-link" style="font-size:11.5px;margin-top:4px;">
                                                                                            {"Open link"}
                                                                                            { icons::external_link(11) }
                                                                                        </a>
                                                                                    }
                                                                                } else {
                                                                                    html! {}
                                                                                }}
                                                                            </div>
                                                                        </div>

                                                                        <button
                                                                            type="button"
                                                                            class="oled-btn-secondary compact"
                                                                            disabled={props.has_active_shift}
                                                                            onclick={on_start}
                                                                        >
                                                                            { icons::play(12) }
                                                                            {"Start Shift"}
                                                                        </button>
                                                                    </div>
                                                                }
                                                            })}
                                                        </div>
                                                    }
                                                }}
                                            </div>
                                        }
                                    } else {
                                        html! {}
                                    }}
                                </section>
                            }
                        })}
                    </div>
                }
            } else {
                html! {
                    <div class="form-stack tight">
                        {for filtered.into_iter().map(|week| {
                            let prog = props.roadmap_progress.get(&week.week_key);
                            let eff_load = get_effective_load(week, prog);
                            let active_tier = get_active_tier(week, prog);
                            let done_set: BTreeSet<&str> = prog
                                .map(|p| p.completed_task_ids.iter().map(|s| s.as_str()).collect())
                                .unwrap_or_default();
                            let is_current = week.week_key == default_week_key;
                            let is_expanded = expanded_week.as_str() == week.week_key;
                            let done_count = week.tasks.iter().filter(|t| done_set.contains(t.id.as_str())).count();

                            let toggle_expand = {
                                let expanded_week = expanded_week.clone();
                                let wk = week.week_key.clone();
                                Callback::from(move |_: MouseEvent| {
                                    if is_expanded {
                                        expanded_week.set(String::new());
                                    } else {
                                        expanded_week.set(wk.clone());
                                    }
                                })
                            };

                            let wk_badge = if week.week_number == 0 {
                                "W00 · Preflight".to_string()
                            } else {
                                format!("W{:02}", week.week_number)
                            };

                            let has_monthly = week.review_triggers.iter().any(|t| matches!(t, crate::types::ReviewTriggerKind::Monthly));
                            let has_quarterly = week.review_triggers.iter().any(|t| matches!(t, crate::types::ReviewTriggerKind::Quarterly));

                            html! {
                                <article key={week.week_key.clone()} class={classes!("bento-card", "week-card", is_current.then_some("current"))}>
                                    <button type="button" class="week-card-head" onclick={toggle_expand}>
                                        <div style="min-width:0;flex:1;">
                                            <div class="badge-row" style="gap:6px;font-size:11px;">
                                                <span class={classes!("tag-badge", is_current.then_some("inverted"))}>{ wk_badge }</span>
                                                <span class="muted">{ format!("{} → {}", week.start_date, week.end_date) }</span>
                                                <span class="dim">{"·"}</span>
                                                <span style="color:#aeaeb2;text-transform:uppercase;">{ eff_load.as_str() }</span>
                                                {if let Some(ref gate) = week.gate {
                                                    html! {
                                                        <span class="tag-badge outline">
                                                            { icons::alert_triangle(11) }
                                                            { &gate.title }
                                                        </span>
                                                    }
                                                } else {
                                                    html! {}
                                                }}
                                                {if has_monthly {
                                                    html! { <span class="tag-badge subtle">{"Monthly Review"}</span> }
                                                } else {
                                                    html! {}
                                                }}
                                                {if has_quarterly {
                                                    html! { <span class="tag-badge subtle">{"Quarter Scorecard"}</span> }
                                                } else {
                                                    html! {}
                                                }}
                                            </div>
                                            <h3 style="margin:6px 0 0;font-size:15.5px;font-weight:600;letter-spacing:-0.015em;">
                                                { &week.objective }
                                            </h3>
                                            <p class="muted" style="margin:2px 0 0;font-size:12.5px;">
                                                { format!("Deliverable: {}", week.deliverable) }
                                            </p>
                                        </div>

                                        <div style="display:flex;align-items:center;gap:10px;flex-shrink:0;">
                                            <span class="tabular-nums" style="font-size:12px;color:#aeaeb2;">
                                                { format!("{done_count}/{}", week.tasks.len()) }
                                            </span>
                                            {if is_expanded { icons::chevron_up(16) } else { icons::chevron_down(16) }}
                                        </div>
                                    </button>

                                    {if is_expanded {
                                        let load_sel_id = format!("load-{}", week.week_key);
                                        let current_override = prog
                                            .and_then(|p| p.load_override)
                                            .map(|l| l.as_str().to_string())
                                            .unwrap_or_default();
                                        let on_load_change = {
                                            let cb = props.on_set_load_override.clone();
                                            let wk = week.week_key.clone();
                                            Callback::from(move |e: Event| {
                                                let el: HtmlSelectElement = e.target_unchecked_into();
                                                let val = el.value();
                                                cb.emit((wk.clone(), WeekLoadType::from_str(&val)));
                                            })
                                        };

                                        html! {
                                            <div class="week-card-body">
                                                <div style="display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:10px;">
                                                    <div class="btn-group">
                                                        <span class="muted" style="font-size:11.5px;">{"Tier:"}</span>
                                                        {for [CapacityTier::Low, CapacityTier::Standard, CapacityTier::Stretch].iter().map(|&tier| {
                                                            let active = active_tier == tier;
                                                            let cb = props.on_select_tier.clone();
                                                            let wk = week.week_key.clone();
                                                            let onclick = Callback::from(move |_: MouseEvent| cb.emit((wk.clone(), tier)));
                                                            html! {
                                                                <button
                                                                    type="button"
                                                                    class={classes!("pill-filter-btn", active.then_some("active"))}
                                                                    style="font-size:11px;padding:4px 10px;"
                                                                    {onclick}
                                                                >
                                                                    { format!("{} ({}h)", tier.as_str(), week.hours.for_tier(tier)) }
                                                                </button>
                                                            }
                                                        })}
                                                    </div>

                                                    <div class="btn-group">
                                                        <label for={load_sel_id.clone()} class="muted" style="font-size:11.5px;">
                                                            {"Semester override:"}
                                                        </label>
                                                        <select
                                                            id={load_sel_id}
                                                            class="inline-select"
                                                            value={current_override.clone()}
                                                            onchange={on_load_change}
                                                        >
                                                            <option value="" selected={current_override.is_empty()}>
                                                                { format!("Default ({})", week.load.as_str()) }
                                                            </option>
                                                            {for WeekLoadType::ALL.iter().map(|&opt| {
                                                                let sel = current_override == opt.as_str();
                                                                html! {
                                                                    <option value={opt.as_str()} selected={sel}>{ opt.option_label() }</option>
                                                                }
                                                            })}
                                                        </select>
                                                    </div>
                                                </div>

                                                {if let Some(ref gate) = week.gate {
                                                    html! {
                                                        <div class="inset-box emphasis" style="font-size:12.5px;">
                                                            <div class="fw-600">{ format!("{} · {}", gate.title, gate.date) }</div>
                                                            <p class="text-soft" style="margin:4px 0 0;">{ format!("Pass requires: {}", gate.pass_criteria) }</p>
                                                            <p class="muted" style="margin:2px 0 0;">{ format!("If it fails: {}", gate.fail_action) }</p>
                                                        </div>
                                                    }
                                                } else {
                                                    html! {}
                                                }}

                                                <div class="form-stack" style="gap:8px;">
                                                    {for week.tasks.iter().map(|task| {
                                                        let checked = done_set.contains(task.id.as_str());
                                                        let on_toggle = {
                                                            let cb = props.on_toggle_task.clone();
                                                            let wk = week.week_key.clone();
                                                            let tid = task.id.clone();
                                                            Callback::from(move |_: MouseEvent| cb.emit((wk.clone(), tid.clone(), None)))
                                                        };
                                                        let on_start = {
                                                            let cb = props.on_start_task_shift.clone();
                                                            let dept = task.department_id;
                                                            let obj = format!("[{}] {}", task.project_tag.as_str(), task.title);
                                                            let tid = task.id.clone();
                                                            Callback::from(move |_: MouseEvent| cb.emit((dept, obj.clone(), tid.clone())))
                                                        };
                                                        html! {
                                                            <div key={task.id.clone()} class="queue-row">
                                                                <div style="display:flex;align-items:flex-start;gap:10px;min-width:0;flex:1;">
                                                                    <button
                                                                        type="button"
                                                                        class={classes!("queue-check-btn", checked.then_some("checked"))}
                                                                        onclick={on_toggle}
                                                                    >
                                                                        { icons::check(12, 2.5) }
                                                                    </button>
                                                                    <div style="min-width:0;">
                                                                        <div class="muted" style="display:flex;flex-wrap:wrap;gap:6px;font-size:11px;align-items:center;">
                                                                            <span style="color:#d1d1d6;font-weight:600;">{ task.department_id.name() }</span>
                                                                            <span class="dim">{"·"}</span>
                                                                            <span>{ WEEKDAY_NAMES.get(task.day_offset as usize).copied().unwrap_or("Week") }</span>
                                                                            <span class="dim">{"·"}</span>
                                                                            <span style="display:inline-flex;align-items:center;gap:3px;">
                                                                                { icons::clock_icon(11) }
                                                                                { format!("{}m", task.estimated_minutes) }
                                                                            </span>
                                                                            <span class="dim">{"·"}</span>
                                                                            <span>{ format!("[{}]", task.project_tag.as_str()) }</span>
                                                                        </div>
                                                                        <p class={classes!(checked.then_some("line-through"))} style="margin:3px 0 0;font-size:13.5px;font-weight:500;">
                                                                            { &task.title }
                                                                        </p>
                                                                        {if let Some(ref url) = task.resource_url {
                                                                            html! {
                                                                                <a href={url.clone()} target="_blank" rel="noopener noreferrer" class="task-link" style="font-size:11.5px;margin-top:4px;">
                                                                                    {"Open link"}
                                                                                    { icons::external_link(11) }
                                                                                </a>
                                                                            }
                                                                        } else {
                                                                            html! {}
                                                                        }}
                                                                    </div>
                                                                </div>

                                                                <button
                                                                    type="button"
                                                                    class="oled-btn-secondary compact"
                                                                    disabled={props.has_active_shift}
                                                                    onclick={on_start}
                                                                >
                                                                    { icons::play(12) }
                                                                    {"Start Shift"}
                                                                </button>
                                                            </div>
                                                        }
                                                    })}
                                                </div>

                                                <div class="meta-grid-2">
                                                    <div class="inset-box" style="padding:12px;">
                                                        <div class="field-label" style="margin-bottom:4px;font-size:10.5px;">{"Done When"}</div>
                                                        <p class="text-soft" style="margin:0;font-size:12.5px;">{ &week.done_when }</p>
                                                    </div>
                                                    <div class="inset-box" style="padding:12px;">
                                                        <div class="field-label" style="margin-bottom:4px;font-size:10.5px;">{"If Week Collapses (Fallback)"}</div>
                                                        <p class="text-soft" style="margin:0;font-size:12.5px;">{ &week.fallback }</p>
                                                    </div>
                                                </div>

                                                {if let Some(ref net) = week.networking_target {
                                                    html! {
                                                        <div class="inset-box text-soft" style="padding:10px 14px;font-size:12.5px;">
                                                            <strong style="color:#fff;">{"Monthly Outreach: "}</strong>
                                                            { net }
                                                        </div>
                                                    }
                                                } else {
                                                    html! {}
                                                }}

                                                <div class="muted" style="font-size:12px;">
                                                    <strong style="color:#c7c7cc;">{"Reflection: "}</strong>
                                                    { &week.reflection_prompt }
                                                </div>
                                            </div>
                                        }
                                    } else {
                                        html! {}
                                    }}
                                </article>
                            }
                        })}
                    </div>
                }
            }}
        </div>
    }
}
