use std::collections::{BTreeMap, BTreeSet};
use web_sys::{HtmlInputElement, HtmlSelectElement};
use yew::prelude::*;

use crate::components::inline_target_editor::InlineTargetEditor;
use crate::icons;
use crate::roadmap_engine::{
    get_active_tier, get_current_roadmap_week, get_effective_load, get_tasks_for_tier, WEEKDAY_NAMES,
};
use crate::types::{
    CapacityTier, DepartmentId, ReviewTriggerKind, RoadmapGate, RoadmapPack, RoadmapWeek,
    RoadmapWeekProgress, WeekLoadType,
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
    pub on_update_task_title: Callback<(String, String, String)>,
    pub on_update_week_deliverable: Callback<(String, String)>,
    pub on_start_task_shift: Callback<(DepartmentId, String, String)>,
    pub on_open_settings: Callback<()>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RoadmapFilterMode {
    All,
    ByQuarter,
    Gates,
}

fn clean_plan_title(raw: Option<&str>) -> String {
    let s = raw.unwrap_or("").trim();
    if s.is_empty() || s.to_lowercase().contains("unified master plan") {
        return "Unified Master Plan".to_string();
    }
    let mut trimmed = s;
    for prefix in ["104-Week ", "104-week ", "104 Week ", "104 week "] {
        if let Some(rest) = trimmed.strip_prefix(prefix) {
            trimmed = rest.trim();
            break;
        }
    }
    if let Some(idx) = trimmed.rfind(" (20") {
        trimmed = trimmed[..idx].trim();
    }
    if trimmed.is_empty() {
        "Unified Master Plan".to_string()
    } else {
        trimmed.to_string()
    }
}

fn first_u32_in(s: &str) -> Option<u32> {
    let mut digits = String::new();
    for ch in s.chars() {
        if ch.is_ascii_digit() {
            digits.push(ch);
        } else if !digits.is_empty() {
            break;
        }
    }
    if digits.is_empty() {
        None
    } else {
        digits.parse::<u32>().ok()
    }
}

fn gate_number_label(gate: &RoadmapGate, fallback_num: usize) -> String {
    let num = if gate.title.to_lowercase().contains("gate") {
        first_u32_in(&gate.title)
    } else {
        None
    }
    .or_else(|| first_u32_in(&gate.id))
    .map(|n| n as usize)
    .unwrap_or(fallback_num);
    format!("Gate {num}")
}

struct WeekCardContext<'a> {
    week: &'a RoadmapWeek,
    progress: Option<&'a RoadmapWeekProgress>,
    is_current: bool,
    is_expanded: bool,
    has_active_shift: bool,
    gate_label: Option<&'a str>,
    expanded_week: &'a UseStateHandle<String>,
    editing_task_id: &'a UseStateHandle<Option<String>>,
    editing_week_deliverable: &'a UseStateHandle<Option<String>>,
    on_select_tier: &'a Callback<(String, CapacityTier)>,
    on_set_load_override: &'a Callback<(String, Option<WeekLoadType>)>,
    on_toggle_task: &'a Callback<(String, String, Option<bool>)>,
    on_update_task_title: &'a Callback<(String, String, String)>,
    on_update_week_deliverable: &'a Callback<(String, String)>,
    on_start_task_shift: &'a Callback<(DepartmentId, String, String)>,
}

fn render_week_card(ctx: WeekCardContext<'_>) -> Html {
    let week = ctx.week;
    let prog = ctx.progress;
    let eff_load = get_effective_load(week, prog);
    let active_tier = get_active_tier(week, prog);
    let tier_tasks = get_tasks_for_tier(week, active_tier);
    let done_set: BTreeSet<&str> = prog
        .map(|p| p.completed_task_ids.iter().map(|s| s.as_str()).collect())
        .unwrap_or_default();
    let done_count = tier_tasks
        .iter()
        .filter(|t| done_set.contains(t.id.as_str()))
        .count();

    let toggle_expand = {
        let expanded_week = ctx.expanded_week.clone();
        let wk = week.week_key.clone();
        let is_expanded = ctx.is_expanded;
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

    let has_monthly = week
        .review_triggers
        .iter()
        .any(|t| matches!(t, ReviewTriggerKind::Monthly));
    let has_quarterly = week
        .review_triggers
        .iter()
        .any(|t| matches!(t, ReviewTriggerKind::Quarterly));

    let base_deliverable = if !week.deliverable.trim().is_empty() {
        week.deliverable.trim()
    } else {
        week.objective.trim()
    };
    let card_title = match ctx.gate_label {
        Some(g_lbl) => {
            if base_deliverable.to_lowercase().starts_with("gate") {
                base_deliverable.to_string()
            } else {
                format!("{g_lbl}: {base_deliverable}")
            }
        }
        None => base_deliverable.to_string(),
    };

    html! {
        <article
            key={week.week_key.clone()}
            class={classes!("bento-card", "week-card", ctx.is_current.then_some("current"))}
        >
            <button type="button" class="week-card-head" onclick={toggle_expand}>
                <div style="min-width:0;flex:1;">
                    <div class="badge-row" style="gap:6px;font-size:11px;">
                        <span class={classes!("tag-badge", ctx.is_current.then_some("inverted"))}>
                            { wk_badge }
                        </span>
                        <span style="color:#aeaeb2;text-transform:uppercase;">
                            { eff_load.as_str() }
                        </span>
                        {if let Some(g_lbl) = ctx.gate_label {
                            html! {
                                <span class="tag-badge outline">
                                    { icons::alert_triangle(11) }
                                    { g_lbl }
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
                    <h3 class="week-card-title">{ card_title }</h3>
                </div>

                <div style="display:flex;align-items:center;gap:10px;flex-shrink:0;">
                    <span class="tabular-nums" style="font-size:12px;color:#aeaeb2;">
                        { format!("{done_count}/{}", tier_tasks.len()) }
                    </span>
                    {if ctx.is_expanded { icons::chevron_up(16) } else { icons::chevron_down(16) }}
                </div>
            </button>

            {if ctx.is_expanded {
                let tier_sel_id = format!("tier-{}", week.week_key);
                let on_tier_change = {
                    let cb = ctx.on_select_tier.clone();
                    let wk = week.week_key.clone();
                    Callback::from(move |e: Event| {
                        let el: HtmlSelectElement = e.target_unchecked_into();
                        if let Some(t) = CapacityTier::from_str(&el.value()) {
                            cb.emit((wk.clone(), t));
                        }
                    })
                };
                let load_sel_id = format!("load-{}", week.week_key);
                let current_override = prog
                    .and_then(|p| p.load_override)
                    .map(|l| l.as_str().to_string())
                    .unwrap_or_default();
                let on_load_change = {
                    let cb = ctx.on_set_load_override.clone();
                    let wk = week.week_key.clone();
                    Callback::from(move |e: Event| {
                        let el: HtmlSelectElement = e.target_unchecked_into();
                        let val = el.value();
                        cb.emit((wk.clone(), WeekLoadType::from_str(&val)));
                    })
                };
                let is_editing_week =
                    ctx.editing_week_deliverable.as_deref() == Some(week.week_key.as_str());
                let on_begin_week_edit = {
                    let edit_state = ctx.editing_week_deliverable.clone();
                    let wk = week.week_key.clone();
                    Callback::from(move |_: MouseEvent| edit_state.set(Some(wk.clone())))
                };
                let on_save_week_edit = {
                    let cb = ctx.on_update_week_deliverable.clone();
                    let edit_state = ctx.editing_week_deliverable.clone();
                    let wk = week.week_key.clone();
                    Callback::from(move |new_text: String| {
                        cb.emit((wk.clone(), new_text));
                        edit_state.set(None);
                    })
                };
                let on_cancel_week_edit = {
                    let edit_state = ctx.editing_week_deliverable.clone();
                    Callback::from(move |_: ()| edit_state.set(None))
                };
                let week_edit_seed = if !week.deliverable.trim().is_empty() {
                    week.deliverable.clone()
                } else {
                    week.objective.clone()
                };

                html! {
                    <div class="week-card-body">
                        <div style="display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:10px;">
                            <div class="btn-group">
                                <label for={tier_sel_id.clone()} class="muted" style="font-size:11.5px;">
                                    {"Tier:"}
                                </label>
                                <select
                                    id={tier_sel_id}
                                    class="inline-select"
                                    value={active_tier.as_str()}
                                    onchange={on_tier_change}
                                >
                                    {for CapacityTier::ALL.iter().map(|&tier| {
                                        let sel = active_tier == tier;
                                        html! {
                                            <option value={tier.as_str()} selected={sel}>
                                                { format!("{} ({}h)", tier.label(), week.hours.for_tier(tier)) }
                                            </option>
                                        }
                                    })}
                                </select>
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

                        {if is_editing_week {
                            html! {
                                <div class="inset-box" style="padding:12px;">
                                    <div class="field-label" style="margin-bottom:4px;font-size:10.5px;">{"Week Target Headline"}</div>
                                    <InlineTargetEditor
                                        key={format!("wk-edit-{}", week.week_key)}
                                        initial_value={week_edit_seed}
                                        max_length={220}
                                        aria_label={AttrValue::from("Edit week target headline")}
                                        on_save={on_save_week_edit}
                                        on_cancel={on_cancel_week_edit}
                                    />
                                </div>
                            }
                        } else {
                            html! {
                                <div style="display:flex;justify-content:flex-end;">
                                    <button
                                        type="button"
                                        class="oled-btn-ghost"
                                        style="padding:4px 10px;font-size:11.5px;"
                                        onclick={on_begin_week_edit}
                                    >
                                        { icons::edit_pencil(12) }
                                        {"Edit week target"}
                                    </button>
                                </div>
                            }
                        }}

                        {if let Some(ref gate) = week.gate {
                            let g_heading = ctx.gate_label.unwrap_or("Gate");
                            html! {
                                <div class="inset-box emphasis" style="font-size:12.5px;">
                                    <div class="fw-600">{ g_heading }</div>
                                    <p class="text-soft" style="margin:4px 0 0;">
                                        { format!("Pass requires: {}", gate.pass_criteria) }
                                    </p>
                                    <p class="muted" style="margin:2px 0 0;">
                                        { format!("If it fails: {}", gate.fail_action) }
                                    </p>
                                </div>
                            }
                        } else {
                            html! {}
                        }}

                        <div class="form-stack" style="gap:8px;">
                            {for tier_tasks.into_iter().map(|task| {
                                let checked = done_set.contains(task.id.as_str());
                                let on_toggle = {
                                    let cb = ctx.on_toggle_task.clone();
                                    let wk = week.week_key.clone();
                                    let tid = task.id.clone();
                                    Callback::from(move |_: MouseEvent| cb.emit((wk.clone(), tid.clone(), None)))
                                };
                                let on_start = {
                                    let cb = ctx.on_start_task_shift.clone();
                                    let dept = task.department_id;
                                    let obj = format!("[{}] {}", task.project_tag.as_str(), task.title);
                                    let tid = task.id.clone();
                                    Callback::from(move |_: MouseEvent| cb.emit((dept, obj.clone(), tid.clone())))
                                };
                                let edit_key = format!("{}:{}", week.week_key, task.id);
                                let is_editing = ctx.editing_task_id.as_deref() == Some(edit_key.as_str());
                                let on_begin_edit = {
                                    let edit_state = ctx.editing_task_id.clone();
                                    let key = edit_key.clone();
                                    Callback::from(move |_: MouseEvent| edit_state.set(Some(key.clone())))
                                };
                                let on_save_edit = {
                                    let cb = ctx.on_update_task_title.clone();
                                    let edit_state = ctx.editing_task_id.clone();
                                    let wk = week.week_key.clone();
                                    let tid = task.id.clone();
                                    Callback::from(move |new_title: String| {
                                        cb.emit((wk.clone(), tid.clone(), new_title));
                                        edit_state.set(None);
                                    })
                                };
                                let on_cancel_edit = {
                                    let edit_state = ctx.editing_task_id.clone();
                                    Callback::from(move |_: ()| edit_state.set(None))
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
                                            <div style="min-width:0;flex:1;">
                                                <div class="muted" style="display:flex;flex-wrap:wrap;gap:6px;font-size:11px;align-items:center;">
                                                    <span class="tag-badge">{ format!("P{}", task.priority) }</span>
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
                                                {if is_editing {
                                                    html! {
                                                        <InlineTargetEditor
                                                            key={edit_key.clone()}
                                                            initial_value={task.title.clone()}
                                                            max_length={200}
                                                            aria_label={AttrValue::from("Edit task target")}
                                                            on_save={on_save_edit}
                                                            on_cancel={on_cancel_edit}
                                                        />
                                                    }
                                                } else {
                                                    html! {
                                                        <p class={classes!(checked.then_some("line-through"))} style="margin:3px 0 0;font-size:13.5px;font-weight:500;">
                                                            { &task.title }
                                                        </p>
                                                    }
                                                }}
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

                                        {if !is_editing {
                                            html! {
                                                <div class="btn-group" style="flex-shrink:0;">
                                                    <button
                                                        type="button"
                                                        class="inline-edit-btn"
                                                        aria-label={format!("Edit target: {}", task.title)}
                                                        title="Edit target"
                                                        onclick={on_begin_edit}
                                                    >
                                                        { icons::edit_pencil(13) }
                                                    </button>
                                                    <button
                                                        type="button"
                                                        class="oled-btn-secondary compact"
                                                        disabled={ctx.has_active_shift}
                                                        onclick={on_start}
                                                    >
                                                        { icons::play(12) }
                                                        {"Start Shift"}
                                                    </button>
                                                </div>
                                            }
                                        } else {
                                            html! {}
                                        }}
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
}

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
        .unwrap_or_else(|| "Preflight".to_string());
    let default_week_key = current_res
        .as_ref()
        .map(|r| r.week.week_key.clone())
        .unwrap_or_default();

    let filter_mode = use_state(|| RoadmapFilterMode::All);
    let search = use_state(String::new);
    let expanded_week = use_state(|| default_week_key.clone());
    let editing_task_id = use_state(|| None::<String>);
    let editing_week_deliverable = use_state(|| None::<String>);
    let expanded_quarters = use_state(|| {
        let mut s = BTreeSet::new();
        if !default_quarter.is_empty() {
            s.insert(default_quarter.clone());
        }
        s
    });
    let initialized_pack = use_mut_ref(|| !default_week_key.is_empty());

    {
        let expanded_week = expanded_week.clone();
        let expanded_quarters = expanded_quarters.clone();
        let initialized_pack = initialized_pack.clone();
        let def_wk = default_week_key.clone();
        let def_q = default_quarter.clone();
        use_effect_with(def_wk, move |wk| {
            if !wk.is_empty() && !*initialized_pack.borrow() {
                *initialized_pack.borrow_mut() = true;
                expanded_week.set(wk.clone());
                let mut q_set = BTreeSet::new();
                if !def_q.is_empty() {
                    q_set.insert(def_q.clone());
                }
                expanded_quarters.set(q_set);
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

    let mut gate_labels: BTreeMap<String, String> = BTreeMap::new();
    let mut gate_ordinal = 0usize;
    for w in weeks {
        if let Some(ref gate) = w.gate {
            gate_ordinal += 1;
            gate_labels.insert(w.week_key.clone(), gate_number_label(gate, gate_ordinal));
        }
    }

    let q_lower = search.trim().to_lowercase();
    let filtered: Vec<&RoadmapWeek> = weeks
        .iter()
        .filter(|w| {
            if *filter_mode == RoadmapFilterMode::Gates && w.gate.is_none() {
                return false;
            }
            if q_lower.is_empty() {
                return true;
            }
            let g_lbl_match = gate_labels
                .get(&w.week_key)
                .map(|l| l.to_lowercase().contains(&q_lower))
                .unwrap_or(false);
            w.deliverable.to_lowercase().contains(&q_lower)
                || w.objective.to_lowercase().contains(&q_lower)
                || w.quarter.to_lowercase().contains(&q_lower)
                || w.quarter_milestone.to_lowercase().contains(&q_lower)
                || g_lbl_match
                || w.gate
                    .as_ref()
                    .map(|g| {
                        g.title.to_lowercase().contains(&q_lower)
                            || g.pass_criteria.to_lowercase().contains(&q_lower)
                    })
                    .unwrap_or(false)
                || w.tasks.iter().any(|t| {
                    t.title.to_lowercase().contains(&q_lower)
                        || t.project_tag.as_str().to_lowercase().contains(&q_lower)
                        || t.department_id.name().to_lowercase().contains(&q_lower)
                })
        })
        .collect();

    let on_search = {
        let search = search.clone();
        Callback::from(move |e: InputEvent| {
            let el: HtmlInputElement = e.target_unchecked_into();
            search.set(el.value());
        })
    };

    let pack_title = clean_plan_title(props.roadmap_pack.as_ref().map(|p| p.label.as_str()));

    html! {
        <div class="stats-stack">
            <section class="bento-card panel-pad">
                <div style="display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:12px;">
                    <h2 class="cal-title">{ pack_title }</h2>

                    <div class="tier-group" role="group" aria-label="Roadmap view mode">
                        <button
                            type="button"
                            class={classes!("tier-pill", (*filter_mode != RoadmapFilterMode::ByQuarter).then_some("active"))}
                            onclick={{
                                let fm = filter_mode.clone();
                                Callback::from(move |_: MouseEvent| fm.set(RoadmapFilterMode::All))
                            }}
                        >
                            {"By Week"}
                        </button>
                    </div>
                </div>

                <div class="pill-filter-row" style="margin-top:12px;">
                    <button
                        type="button"
                        class={classes!("pill-filter-btn", (*filter_mode == RoadmapFilterMode::All).then_some("active"))}
                        onclick={{
                            let fm = filter_mode.clone();
                            Callback::from(move |_: MouseEvent| fm.set(RoadmapFilterMode::All))
                        }}
                    >
                        {"All"}
                    </button>
                    <button
                        type="button"
                        class={classes!("pill-filter-btn", (*filter_mode == RoadmapFilterMode::ByQuarter).then_some("active"))}
                        onclick={{
                            let fm = filter_mode.clone();
                            Callback::from(move |_: MouseEvent| fm.set(RoadmapFilterMode::ByQuarter))
                        }}
                    >
                        {"By Quarter"}
                    </button>
                    <button
                        type="button"
                        class={classes!("pill-filter-btn", (*filter_mode == RoadmapFilterMode::Gates).then_some("active"))}
                        onclick={{
                            let fm = filter_mode.clone();
                            Callback::from(move |_: MouseEvent| fm.set(RoadmapFilterMode::Gates))
                        }}
                    >
                        {"Gates"}
                    </button>
                </div>

                <div class="search-wrap">
                    <span class="search-icon">{ icons::search(16) }</span>
                    <input
                        type="text"
                        class="oled-input"
                        placeholder="Search weeks, deliverables, tasks, tags…"
                        value={(*search).clone()}
                        oninput={on_search}
                    />
                </div>
            </section>

            {if *filter_mode == RoadmapFilterMode::Gates {
                html! {
                    <section class="bento-card panel-pad gate-definition-card" aria-label="What Gates Mean">
                        <div class="badge-row" style="gap:8px;margin-bottom:6px;">
                            <span class="tag-badge outline">
                                { icons::alert_triangle(11) }
                                {"Gates"}
                            </span>
                            <span class="fw-600" style="font-size:14px;">{"Checkpoint Rules"}</span>
                        </div>
                        <p class="text-soft" style="margin:0;font-size:13px;line-height:1.5;">
                            {"Gates are mandatory go/no-go checkpoints in the roadmap. Each gate defines the exact Pass Criteria required to advance on schedule and a Fail Action recovery path if you need to reset or cut scope."}
                        </p>
                    </section>
                }
            } else {
                html! {}
            }}

            {if *filter_mode == RoadmapFilterMode::ByQuarter {
                let mut quarter_order: Vec<String> = Vec::new();
                let mut by_quarter: BTreeMap<String, Vec<&RoadmapWeek>> = BTreeMap::new();
                for w in &filtered {
                    let q_key = if w.quarter.trim().is_empty() {
                        "Other".to_string()
                    } else {
                        w.quarter.clone()
                    };
                    if !by_quarter.contains_key(&q_key) {
                        quarter_order.push(q_key.clone());
                    }
                    by_quarter.entry(q_key).or_default().push(*w);
                }

                html! {
                    <div class="form-stack tight">
                        {for quarter_order.into_iter().map(|q_name| {
                            let q_weeks = by_quarter.remove(&q_name).unwrap_or_default();
                            let contains_current = q_weeks.iter().any(|w| w.week_key == default_week_key);
                            let is_open = expanded_quarters.contains(&q_name) || !q_lower.is_empty();

                            let first_wk = q_weeks.first().map(|w| w.week_number).unwrap_or(0);
                            let last_wk = q_weeks.last().map(|w| w.week_number).unwrap_or(0);
                            let span_lbl = if first_wk == last_wk {
                                format!("W{first_wk:02}")
                            } else {
                                format!("W{first_wk:02}–W{last_wk:02}")
                            };

                            let gate_count = q_weeks.iter().filter(|w| w.gate.is_some()).count();
                            let mut q_done = 0usize;
                            let mut q_total = 0usize;
                            for w in &q_weeks {
                                let p = props.roadmap_progress.get(&w.week_key);
                                let q_tier = get_active_tier(w, p);
                                let w_tier_tasks = get_tasks_for_tier(w, q_tier);
                                q_total += w_tier_tasks.len();
                                if let Some(prog) = p {
                                    let done_set: BTreeSet<&str> = prog.completed_task_ids.iter().map(|s| s.as_str()).collect();
                                    q_done += w_tier_tasks.iter().filter(|t| done_set.contains(t.id.as_str())).count();
                                }
                            }

                            let milestone = q_weeks
                                .iter()
                                .map(|w| w.quarter_milestone.trim())
                                .find(|m| !m.is_empty())
                                .map(|s| s.to_string())
                                .unwrap_or_else(|| q_name.clone());

                            let toggle_quarter = {
                                let eq = expanded_quarters.clone();
                                let qk = q_name.clone();
                                Callback::from(move |_: MouseEvent| {
                                    let mut next = (*eq).clone();
                                    if next.contains(&qk) {
                                        next.remove(&qk);
                                    } else {
                                        next.insert(qk.clone());
                                    }
                                    eq.set(next);
                                })
                            };

                            html! {
                                <section key={q_name.clone()} class={classes!("bento-card", "week-card", contains_current.then_some("current"))}>
                                    <button type="button" class="week-card-head" onclick={toggle_quarter}>
                                        <div style="min-width:0;flex:1;">
                                            <div class="badge-row" style="gap:6px;font-size:11px;">
                                                <span class={classes!("tag-badge", contains_current.then_some("inverted"))}>
                                                    { &q_name }
                                                </span>
                                                <span class="muted tabular-nums">{ span_lbl }</span>
                                                <span class="dim">{"·"}</span>
                                                <span class="muted tabular-nums">
                                                    { format!("{} {}", q_weeks.len(), if q_weeks.len() == 1 { "week" } else { "weeks" }) }
                                                </span>
                                                {if gate_count > 0 {
                                                    html! {
                                                        <span class="tag-badge outline">
                                                            { icons::alert_triangle(11) }
                                                            { format!("{gate_count} {}", if gate_count == 1 { "gate" } else { "gates" }) }
                                                        </span>
                                                    }
                                                } else {
                                                    html! {}
                                                }}
                                            </div>
                                            <h3 class="week-card-title">{ milestone }</h3>
                                        </div>

                                        <div style="display:flex;align-items:center;gap:10px;flex-shrink:0;">
                                            <span class="tabular-nums" style="font-size:12px;color:#aeaeb2;">
                                                { format!("{q_done}/{q_total}") }
                                            </span>
                                            {if is_open { icons::chevron_up(16) } else { icons::chevron_down(16) }}
                                        </div>
                                    </button>

                                    {if is_open {
                                        html! {
                                            <div class="week-card-body">
                                                <div class="form-stack tight">
                                                    {for q_weeks.into_iter().map(|week| {
                                                        let prog = props.roadmap_progress.get(&week.week_key);
                                                        render_week_card(WeekCardContext {
                                                            week,
                                                            progress: prog,
                                                            is_current: week.week_key == default_week_key,
                                                            is_expanded: expanded_week.as_str() == week.week_key,
                                                            has_active_shift: props.has_active_shift,
                                                            gate_label: gate_labels.get(&week.week_key).map(|s| s.as_str()),
                                                            expanded_week: &expanded_week,
                                                            editing_task_id: &editing_task_id,
                                                            editing_week_deliverable: &editing_week_deliverable,
                                                            on_select_tier: &props.on_select_tier,
                                                            on_set_load_override: &props.on_set_load_override,
                                                            on_toggle_task: &props.on_toggle_task,
                                                            on_update_task_title: &props.on_update_task_title,
                                                            on_update_week_deliverable: &props.on_update_week_deliverable,
                                                            on_start_task_shift: &props.on_start_task_shift,
                                                        })
                                                    })}
                                                </div>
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
                            render_week_card(WeekCardContext {
                                week,
                                progress: prog,
                                is_current: week.week_key == default_week_key,
                                is_expanded: expanded_week.as_str() == week.week_key,
                                has_active_shift: props.has_active_shift,
                                gate_label: gate_labels.get(&week.week_key).map(|s| s.as_str()),
                                expanded_week: &expanded_week,
                                editing_task_id: &editing_task_id,
                                editing_week_deliverable: &editing_week_deliverable,
                                on_select_tier: &props.on_select_tier,
                                on_set_load_override: &props.on_set_load_override,
                                on_toggle_task: &props.on_toggle_task,
                                on_update_task_title: &props.on_update_task_title,
                                on_update_week_deliverable: &props.on_update_week_deliverable,
                                on_start_task_shift: &props.on_start_task_shift,
                            })
                        })}
                    </div>
                }
            }}
        </div>
    }
}
