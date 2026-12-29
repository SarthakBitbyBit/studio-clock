use std::collections::BTreeSet;
use web_sys::{HtmlInputElement, HtmlSelectElement};
use yew::prelude::*;

use crate::constants::MONTHLY_BUDGET_CAP_INR;
use crate::date::{now_ms, to_date_key};
use crate::icons;
use crate::roadmap_engine::{format_inr, summarize_month_finance};
use crate::types::{
    FinanceEntry, HubSection, NetworkContact, ProjectTag, RoadmapPack, StudioDataSnapshot,
};

#[derive(Properties, PartialEq)]
pub struct CareerHubViewProps {
    pub data: StudioDataSnapshot,
    pub roadmap_pack: Option<RoadmapPack>,
    pub now_ms: i64,
    pub initial_section: HubSection,
    pub on_save_opportunity_status: Callback<(String, String, String)>,
    pub on_toggle_resource: Callback<String>,
    pub on_save_contact: Callback<NetworkContact>,
    pub on_delete_contact: Callback<String>,
    pub on_save_finance_entry: Callback<FinanceEntry>,
    pub on_delete_finance_entry: Callback<String>,
    pub on_open_settings: Callback<()>,
}

const SECTIONS: [(HubSection, &str); 6] = [
    (HubSection::Projects, "Projects & Rights"),
    (HubSection::Opportunities, "Festivals & Labs"),
    (HubSection::StudyGuide, "Scene Study"),
    (HubSection::Learning, "Learning"),
    (HubSection::Network, "Network CRM"),
    (HubSection::Finance, "Finance ₹"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StudyLensMode {
    Writer,
    Director,
    Compare,
}

struct StudyStep {
    num: &'static str,
    title: &'static str,
    action: &'static str,
    questions: &'static str,
    steal: &'static str,
}

const WRITER_STEPS: [StudyStep; 5] = [
    StudyStep {
        num: "01",
        title: "Enter Late, Exit Early (Scene Engine)",
        action: "Compare what exists at beat 1 vs the final beat. Spot why the writer started here instead of two minutes earlier.",
        questions: "What changed cleanly (trust -> doubt, calm -> trap)? What key fact did the scene withhold rather than explain?",
        steal: "Find 1 transition rule or early exit to cut fat from your current scene.",
    },
    StudyStep {
        num: "02",
        title: "Objective vs. Obstacle vs. Cost",
        action: "Write in 1 blunt sentence what each character wants right now from the other person, what stops them, and what they risk losing.",
        questions: "Who drives the scene through active choice? Which exact line or silence breaks one character's plan?",
        steal: "Give the passive character in your draft an immediate, selfish tactical want.",
    },
    StudyStep {
        num: "03",
        title: "Subtext & Hidden Subject Audit",
        action: "Tag the real verb under each line (corner, guilt-trip, dodge, test, flatter) and name what nobody is allowed to say out loud.",
        questions: "What literal topic (tea, money, homework, keys) are they arguing about to avoid naming the real wound?",
        steal: "Rewrite 1 emotional speech in RASM or 4YEO around an ordinary practical object instead.",
    },
    StudyStep {
        num: "04",
        title: "Voice, Rhythm & Blind Speaker Test",
        action: "Read a transcript or page with character names covered. Notice sentence length, interruptions, jokes, and half-finished thoughts.",
        questions: "Where does genuine humor undercut tension? Which lines can be deleted completely without losing story?",
        steal: "Cut 2 explanatory lines and test one dry joke or interruption beat in your script.",
    },
    StudyStep {
        num: "05",
        title: "Steal 1 Writer Rule Tonight",
        action: "Lock one concrete writing rule in 1 line—not a vague theory note—and test it on 1 page of RASM or 4YEO immediately.",
        questions: "Did testing that rule sharpen contradiction or surprise without making characters talk like essays?",
        steal: "Save the before/after rewrite note right in your project draft.",
    },
];

const DIRECTOR_STEPS: [StudyStep; 5] = [
    StudyStep {
        num: "01",
        title: "Watch on MUTE First (Blocking & Power)",
        action: "Turn sound 100% OFF for a full watch. Pause 3–4 times to map where actors stand relative to doors, tables, height, and light.",
        questions: "With zero dialogue, can you still tell who controls the room, when status flips, and who wants to leave?",
        steal: "Steal 1 spatial move (turning away, standing over, sitting in frame shadow) for club rehearsal.",
    },
    StudyStep {
        num: "02",
        title: "Playable Actor Verbs (No Result Notes)",
        action: "Watch faces, hands, posture, and physical tasks (eating, packing, sweeping) while characters speak.",
        questions: "What physical business reveals nerves? How would you coach that beat with an action verb (corner her, calm him down)?",
        steal: "Write down 2 playable action verbs to replace 'be angry/sad' in directing notes.",
    },
    StudyStep {
        num: "03",
        title: "Camera Intent & Setup Economy",
        action: "Count every camera setup (wide master, two-shot, single, close-up) and mark the exact beat the lens pushes closer or moves.",
        questions: "Whose POV does the camera protect? Why did the director wait until THAT moment to earn the close-up?",
        steal: "Plan 1 sequence shot in fewer setups by staging actors cleanly into depth.",
    },
    StudyStep {
        num: "04",
        title: "Eyes-Closed Sound & Cut Rhythm Pass",
        action: "Listen once with eyes closed (audio only), then watch for edits: mark cuts on action, cuts on words, and cuts to the listener.",
        questions: "Where does ambient room tone or sudden silence hit harder than music? When does holding on the listener win?",
        steal: "Steal 1 sound transition (room tone drop, off-screen cue) or reaction-hold cut.",
    },
    StudyStep {
        num: "05",
        title: "Steal 1 Director Move for Floor or Cut",
        action: "Translate one staging, lens, or audio decision into a live rehearsal test (RASM) or shot-list/edit rule (4YEO).",
        questions: "Does the choice clarify emotion visually on a tiny screen—without needing extra dialogue?",
        steal: "Run that exact setup/verb in your next rehearsal or cut check.",
    },
];

const COMPARE_ROWS: [(&str, &str, &str); 5] = [
    (
        "Core Question",
        "Why does this beat exist, and what value shifts by the exit?",
        "Where does the viewer look, listen, and feel that shift physically?",
    ),
    (
        "How You Study",
        "Transcript/pages + blind speaker test + objective/cost tracking.",
        "1 full watch -> 1 muted watch (blocking) -> 1 eyes-closed pass (sound) + setup count.",
    ),
    (
        "Dialogue Check",
        "Are characters fighting through subtext, tactics & distinct voices?",
        "What vocal pace, silence, eye-line break & hand prop carries the words?",
    ),
    (
        "Tension Tool",
        "Conflicting wants, withheld truth, reversal, late entry / early exit.",
        "Distance in frame, withheld close-up, reaction holds, ambient sound drops.",
    ),
    (
        "Output (Tonight)",
        "1 structural or dialogue rule applied straight to 1–2 script pages.",
        "1 playable actor verb, blocking geometry, lens rule, or edit cue tested live.",
    ),
];

const MEDIUM_TIPS: [(&str, &str); 4] = [
    (
        "Films & Series",
        "Pair script pages with the finished scene whenever possible: see what the director cut on the floor or told through a reaction instead of the written line.",
    ),
    (
        "Plays (Stage)",
        "No close-ups or zoom exist—track entrances/exits, vocal pitch turns, audience sightlines, chorus framing, and how status shifts across the stage alone.",
    ),
    (
        "Short Films (5–15m)",
        "Track ruthless economy: how many seconds to grasp world, want & obstacle? Notice how 1 location and 2–3 setups carry complete emotional turns.",
    ),
    (
        "Game Cutscenes",
        "Watch continuous unbroken camera choreography (e.g. God of War / TLOU), shared physical tasks carrying heavy dialogue, and natural performance-capture pauses.",
    ),
];

fn render_study_steps(badge: &str, headline: &str, sub: &str, steps: &[StudyStep]) -> Html {
    html! {
        <div class="form-stack tight">
            <section class="bento-card panel-pad">
                <div class="badge-row" style="gap:8px;margin-bottom:6px;">
                    <span class="tag-badge inverted">{ badge }</span>
                    <h2 class="cal-title">{ headline }</h2>
                </div>
                <p class="text-soft" style="margin:0;font-size:13px;line-height:1.5;">{ sub }</p>
            </section>

            {for steps.iter().map(|step| {
                html! {
                    <article key={step.num} class="bento-card panel-pad">
                        <div class="badge-row" style="gap:8px;margin-bottom:10px;">
                            <span class="tag-badge outline tabular-nums">{ format!("STEP {}", step.num) }</span>
                            <h3 style="margin:0;font-size:15.5px;font-weight:700;">{ step.title }</h3>
                        </div>
                        <p class="text-soft" style="margin:0;font-size:13px;line-height:1.5;">
                            <strong style="color:#fff;">{"How: "}</strong>{ step.action }
                        </p>
                        <div class="meta-grid-2" style="margin-top:12px;">
                            <div class="inset-box" style="padding:12px;">
                                <div class="field-label" style="margin-bottom:4px;font-size:10.5px;">{"Ask & Write Down"}</div>
                                <p class="text-soft" style="margin:0;font-size:12.5px;line-height:1.45;">{ step.questions }</p>
                            </div>
                            <div class="inset-box emphasis" style="padding:12px;">
                                <div class="field-label" style="margin-bottom:4px;font-size:10.5px;">{"Steal & Test"}</div>
                                <p style="margin:0;font-size:12.5px;line-height:1.45;">{ step.steal }</p>
                            </div>
                        </div>
                    </article>
                }
            })}
        </div>
    }
}

fn render_study_guide(study_lens: &UseStateHandle<StudyLensMode>) -> Html {
    html! {
        <div class="stats-stack">
            <section class="bento-card panel-pad">
                <div style="display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:12px;">
                    <div>
                        <h2 class="cal-title">{"How to Study a Scene (25-Min Breakdown)"}</h2>
                        <p class="muted" style="margin:2px 0 0;font-size:12.5px;">
                            {"Pick your lens before hitting play—same scene, two completely different crafts."}
                        </p>
                    </div>
                </div>

                <div class="segmented-3" style="margin-top:14px;" role="group" aria-label="Scene study lens">
                    <button
                        type="button"
                        class={classes!("seg-btn", (**study_lens == StudyLensMode::Writer).then_some("active"))}
                        onclick={{
                            let s = study_lens.clone();
                            Callback::from(move |_: MouseEvent| s.set(StudyLensMode::Writer))
                        }}
                    >
                        {"As Writer"}
                    </button>
                    <button
                        type="button"
                        class={classes!("seg-btn", (**study_lens == StudyLensMode::Director).then_some("active"))}
                        onclick={{
                            let s = study_lens.clone();
                            Callback::from(move |_: MouseEvent| s.set(StudyLensMode::Director))
                        }}
                    >
                        {"As Director"}
                    </button>
                    <button
                        type="button"
                        class={classes!("seg-btn", (**study_lens == StudyLensMode::Compare).then_some("active"))}
                        onclick={{
                            let s = study_lens.clone();
                            Callback::from(move |_: MouseEvent| s.set(StudyLensMode::Compare))
                        }}
                    >
                        {"Writer vs. Director"}
                    </button>
                </div>
            </section>

            {match **study_lens {
                StudyLensMode::Writer => render_study_steps(
                    "WRITER'S LENS",
                    "Breaking Down Structure, Choice & Subtext",
                    "Use this pass when studying screenplays, plays, or dialogue scenes to feed RASM and 4YEO drafts.",
                    &WRITER_STEPS,
                ),
                StudyLensMode::Director => render_study_steps(
                    "DIRECTOR'S LENS",
                    "Breaking Down Blocking, Camera, Acting & Sound",
                    "Use this pass (Full -> Muted -> Audio-Only) when prepping club staging, auditions, shots, or edits.",
                    &DIRECTOR_STEPS,
                ),
                StudyLensMode::Compare => html! {
                    <div class="form-stack tight">
                        {for COMPARE_ROWS.iter().map(|&(aspect, writer, director)| {
                            html! {
                                <section key={aspect} class="bento-card panel-pad">
                                    <div class="field-label" style="margin-bottom:8px;">{ aspect }</div>
                                    <div class="meta-grid-2">
                                        <div class="inset-box" style="padding:12px;">
                                            <div class="badge-row" style="gap:6px;margin-bottom:6px;">
                                                <span class="tag-badge">{"WRITER"}</span>
                                            </div>
                                            <p class="text-soft" style="margin:0;font-size:12.5px;line-height:1.45;">{ writer }</p>
                                        </div>
                                        <div class="inset-box emphasis" style="padding:12px;">
                                            <div class="badge-row" style="gap:6px;margin-bottom:6px;">
                                                <span class="tag-badge inverted">{"DIRECTOR"}</span>
                                            </div>
                                            <p style="margin:0;font-size:12.5px;line-height:1.45;">{ director }</p>
                                        </div>
                                    </div>
                                </section>
                            }
                        })}
                    </div>
                },
            }}

            <section class="bento-card panel-pad">
                <h3 class="cal-title" style="font-size:15.5px;margin-bottom:10px;">
                    {"Adapting by Medium (Films · Plays · Shorts · Game Cutscenes)"}
                </h3>
                <div class="meta-grid-2">
                    {for MEDIUM_TIPS.iter().map(|&(kind, tip)| {
                        html! {
                            <div key={kind} class="inset-box" style="padding:12px;">
                                <div class="field-label" style="margin-bottom:4px;font-size:10.5px;">{ kind }</div>
                                <p class="text-soft" style="margin:0;font-size:12.5px;line-height:1.45;">{ tip }</p>
                            </div>
                        }
                    })}
                </div>
            </section>
        </div>
    }
}

#[function_component(CareerHubView)]
pub fn career_hub_view(props: &CareerHubViewProps) -> Html {
    let section = use_state(|| props.initial_section);
    let study_lens = use_state(|| StudyLensMode::Writer);
    use_effect_with(props.initial_section, {
        let section = section.clone();
        move |init| {
            section.set(*init);
            || ()
        }
    });

    // Network form state
    let c_name = use_state(String::new);
    let c_role = use_state(String::new);
    let c_how = use_state(String::new);
    let c_sent = use_state(String::new);
    let c_status = use_state(|| "waiting".to_string());
    let c_follow = use_state(String::new);

    // Finance form state
    let today_key = to_date_key(props.now_ms);
    let f_date = use_state(|| today_key.clone());
    let f_tag = use_state(|| ProjectTag::Rasm);
    let f_desc = use_state(String::new);
    let f_amt = use_state(String::new);
    let f_type = use_state(|| "expense".to_string());

    let month_key = if today_key.len() >= 7 {
        &today_key[..7]
    } else {
        ""
    };
    let (month_exp, _) = summarize_month_finance(&props.data.finance_entries, month_key);
    let (all_exp, all_inc) = props.data.finance_entries.iter().fold((0.0, 0.0), |(e, i), row| {
        if row.r#type == "expense" {
            (e + row.amount_inr, i)
        } else {
            (e, i + row.amount_inr)
        }
    });
    let month_pct = ((month_exp / MONTHLY_BUDGET_CAP_INR as f64) * 100.0)
        .round()
        .clamp(0.0, 100.0) as u32;

    let completed_res: BTreeSet<&str> = props
        .data
        .completed_resource_ids
        .iter()
        .map(|s| s.as_str())
        .collect();

    let projects = props
        .roadmap_pack
        .as_ref()
        .map(|p| p.projects.as_slice())
        .unwrap_or(&[]);
    let opps = props
        .roadmap_pack
        .as_ref()
        .map(|p| p.opportunities.as_slice())
        .unwrap_or(&[]);
    let resources = props
        .roadmap_pack
        .as_ref()
        .map(|p| p.learning_resources.as_slice())
        .unwrap_or(&[]);
    let cold_template = props
        .roadmap_pack
        .as_ref()
        .map(|p| p.cold_email_template.as_str())
        .unwrap_or("");

    let empty_pack_card = |label: &str| {
        let on_open = {
            let cb = props.on_open_settings.clone();
            Callback::from(move |_: MouseEvent| cb.emit(()))
        };
        html! {
            <div class="bento-card panel-pad" style="text-align:center;padding:36px 20px;">
                <p class="fw-600" style="margin:0;font-size:14.5px;">{ label }</p>
                <p class="muted" style="margin:6px 0 16px;font-size:12.5px;">
                    {"Import your private roadmap JSON in Settings to load your personal Career Hub data."}
                </p>
                <button type="button" class="oled-btn-primary compact" onclick={on_open}>
                    { icons::upload(14) }
                    {"Import Roadmap JSON"}
                </button>
            </div>
        }
    };

    let on_add_contact = {
        let c_name = c_name.clone();
        let c_role = c_role.clone();
        let c_how = c_how.clone();
        let c_sent = c_sent.clone();
        let c_status = c_status.clone();
        let c_follow = c_follow.clone();
        let cb = props.on_save_contact.clone();
        let today = today_key.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            if c_name.trim().is_empty() {
                return;
            }
            let ts = now_ms();
            cb.emit(NetworkContact {
                id: crate::storage::generate_id("net"),
                name: c_name.trim().to_string(),
                role: c_role.trim().to_string(),
                how_known: c_how.trim().to_string(),
                last_contact_date: today.clone(),
                what_sent: c_sent.trim().to_string(),
                reply_status: (*c_status).clone(),
                next_follow_up_date: (*c_follow).clone(),
                notes: String::new(),
                created_at: ts,
                updated_at: ts,
            });
            c_name.set(String::new());
            c_role.set(String::new());
            c_how.set(String::new());
            c_sent.set(String::new());
            c_follow.set(String::new());
        })
    };

    let on_add_finance = {
        let f_date = f_date.clone();
        let f_tag = f_tag.clone();
        let f_desc = f_desc.clone();
        let f_amt = f_amt.clone();
        let f_type = f_type.clone();
        let today = today_key.clone();
        let cb = props.on_save_finance_entry.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let amt = f_amt
                .trim()
                .parse::<f64>()
                .ok()
                .filter(|v| v.is_finite() && *v > 0.0);
            if f_desc.trim().is_empty() || amt.is_none() {
                return;
            }
            let ts = now_ms();
            cb.emit(FinanceEntry {
                id: crate::storage::generate_id("fin"),
                date_key: if f_date.is_empty() { today.clone() } else { (*f_date).clone() },
                project_tag: *f_tag,
                description: f_desc.trim().to_string(),
                amount_inr: amt.unwrap().round(),
                r#type: (*f_type).clone(),
                created_at: ts,
                updated_at: ts,
            });
            f_desc.set(String::new());
            f_amt.set(String::new());
        })
    };

    html! {
        <div class="stats-stack">
            <div class="pill-filter-row">
                {for SECTIONS.iter().map(|&(id, label)| {
                    let active = *section == id;
                    let s = section.clone();
                    let onclick = Callback::from(move |_: MouseEvent| s.set(id));
                    html! {
                        <button type="button" class={classes!("pill-filter-btn", active.then_some("active"))} {onclick}>
                            { label }
                        </button>
                    }
                })}
            </div>

            {match *section {
                HubSection::Projects => {
                    if projects.is_empty() {
                        empty_pack_card("No private project briefs loaded")
                    } else {
                        html! {
                            <div class="form-stack tight">
                                {for projects.iter().map(|proj| {
                                    html! {
                                        <article key={proj.id.as_str()} class="bento-card panel-pad">
                                            <div style="display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:8px;">
                                                <div style="display:flex;align-items:center;gap:8px;">
                                                    <span class="tag-badge inverted">{ proj.id.as_str() }</span>
                                                    <h3 style="margin:0;font-size:16px;font-weight:700;">{ &proj.title }</h3>
                                                </div>
                                                <span class="muted" style="font-size:12px;">{ &proj.role }</span>
                                            </div>
                                            <p class="text-soft" style="margin:8px 0 0;font-size:13px;">{ &proj.status }</p>
                                            <div class="meta-grid-2" style="margin-top:12px;">
                                                <div class="inset-box" style="padding:12px;">
                                                    <div class="field-label" style="margin-bottom:4px;font-size:10.5px;">{"Target Milestone"}</div>
                                                    <p style="margin:0;font-size:12.5px;">{ &proj.target_milestone }</p>
                                                </div>
                                                <div class="inset-box" style="padding:12px;">
                                                    <div class="field-label" style="margin-bottom:4px;font-size:10.5px;">{"Critical Rights / Gate Check"}</div>
                                                    <p class="text-soft" style="margin:0;font-size:12.5px;">{ &proj.critical_check }</p>
                                                </div>
                                            </div>
                                            {if !proj.rules.is_empty() {
                                                html! {
                                                    <ul class="muted" style="margin:12px 0 0;padding-left:16px;font-size:12px;line-height:1.5;">
                                                        {for proj.rules.iter().map(|r| html! { <li>{ r }</li> })}
                                                    </ul>
                                                }
                                            } else { html! {} }}
                                        </article>
                                    }
                                })}
                            </div>
                        }
                    }
                }
                HubSection::Opportunities => {
                    if opps.is_empty() {
                        empty_pack_card("No private festival & lab pipeline loaded")
                    } else {
                        html! {
                            <div class="form-stack tight">
                                {for opps.iter().map(|opp| {
                                    let rec = props.data.opportunity_records.get(&opp.id);
                                    let status = rec.map(|r| r.status.as_str()).unwrap_or("watching");
                                    let notes = rec.map(|r| r.notes.clone()).unwrap_or_default();
                                    let oid = opp.id.clone();
                                    let on_status = {
                                        let cb = props.on_save_opportunity_status.clone();
                                        Callback::from(move |e: Event| {
                                            let el: HtmlSelectElement = e.target_unchecked_into();
                                            cb.emit((oid.clone(), el.value(), notes.clone()));
                                        })
                                    };
                                    html! {
                                        <article key={opp.id.clone()} class="bento-card panel-pad">
                                            <div style="display:flex;flex-wrap:wrap;align-items:flex-start;justify-content:space-between;gap:12px;">
                                                <div style="min-width:0;flex:1;">
                                                    <div class="badge-row" style="gap:6px;font-size:11.5px;">
                                                        <span class="tag-badge">{ opp.project_tag.as_str() }</span>
                                                        <span class="text-soft fw-600">{ format!("Fit {}", opp.fit) }</span>
                                                        <span class="muted">{ format!("· {}", opp.status_summary) }</span>
                                                    </div>
                                                    <h3 style="margin:6px 0 0;font-size:15.5px;font-weight:700;">{ &opp.name }</h3>
                                                </div>

                                                <select class="inline-select" value={status.to_string()} onchange={on_status}>
                                                    {for [("watching", "Watching"), ("prepping", "Prepping"), ("submitted", "Submitted"), ("selected", "Selected"), ("skipped", "Skipped")].iter().map(|&(val, lbl)| {
                                                        html! { <option value={val} selected={status == val}>{ lbl }</option> }
                                                    })}
                                                </select>
                                            </div>
                                            <div class="muted" style="display:flex;flex-wrap:wrap;gap:12px;margin-top:10px;font-size:12px;">
                                                <span>{"Deadline: "}<strong class="text-soft">{ &opp.deadline_label }</strong></span>
                                                <span>{ format!("Event: {}", opp.event_window) }</span>
                                                <span>{ format!("Cost: {}", opp.cost_label) }</span>
                                            </div>
                                            <p style="margin:8px 0 0;font-size:12.5px;color:#aeaeb2;">{ &opp.rules_summary }</p>
                                            <p class="muted" style="margin:4px 0 0;font-size:12px;">
                                                <strong class="text-soft">{"Next: "}</strong>{ &opp.next_action }
                                            </p>
                                            <a href={opp.url.clone()} target="_blank" rel="noopener noreferrer" class="task-link" style="margin-top:10px;">
                                                {"Official page"}
                                                { icons::external_link(12) }
                                            </a>
                                        </article>
                                    }
                                })}
                            </div>
                        }
                    }
                }
                HubSection::StudyGuide => render_study_guide(&study_lens),
                HubSection::Learning => {
                    if resources.is_empty() {
                        empty_pack_card("No private learning library loaded")
                    } else {
                        let on_open_guide = {
                            let s = section.clone();
                            Callback::from(move |_: MouseEvent| s.set(HubSection::StudyGuide))
                        };
                        html! {
                            <div class="form-stack tight">
                                <div class="bento-card muted" style="padding:14px 18px;font-size:12.5px;display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:10px;">
                                    <div>
                                        <strong style="color:#fff;">{"Study rule: "}</strong>
                                        { format!("Full watch -> Muted blocking -> Subtext/Sound -> Steal 1 move. ({}/{} completed)", props.data.completed_resource_ids.len(), resources.len()) }
                                    </div>
                                    <button type="button" class="oled-btn-secondary compact" onclick={on_open_guide}>
                                        {"Writer vs. Director Guide"}
                                    </button>
                                </div>
                                {for resources.iter().map(|res| {
                                    let done = completed_res.contains(res.id.as_str());
                                    let rid = res.id.clone();
                                    let cb = props.on_toggle_resource.clone();
                                    let on_toggle = Callback::from(move |_: MouseEvent| cb.emit(rid.clone()));
                                    html! {
                                        <article key={res.id.clone()} class="bento-card" style="padding:16px 18px;display:flex;align-items:flex-start;gap:12px;">
                                            <button
                                                type="button"
                                                class={classes!("queue-check-btn", done.then_some("checked"))}
                                                aria-label={format!("Mark {} completed", res.title)}
                                                onclick={on_toggle}
                                            >
                                                { icons::check(12, 2.5) }
                                            </button>
                                            <div style="min-width:0;flex:1;">
                                                <div class="muted" style="font-size:11px;">
                                                    <span class="text-soft fw-600">{ &res.category }</span>
                                                    { format!(" · {} · {} · {}", res.language, res.cost, res.duration) }
                                                </div>
                                                <h3 class={classes!(done.then_some("line-through"))} style="margin:4px 0 0;font-size:14.5px;font-weight:600;">
                                                    { &res.title }
                                                </h3>
                                                <p class="muted" style="margin:4px 0 0;font-size:12.5px;">
                                                    {"Exercise: "}<span style="color:#c7c7cc;">{ &res.exercise }</span>
                                                </p>
                                                {if let Some(ref url) = res.url {
                                                    html! {
                                                        <a href={url.clone()} target="_blank" rel="noopener noreferrer" class="task-link" style="margin-top:6px;">
                                                            {"Open resource"}
                                                            { icons::external_link(12) }
                                                        </a>
                                                    }
                                                } else { html! {} }}
                                            </div>
                                        </article>
                                    }
                                })}
                            </div>
                        }
                    }
                }
                HubSection::Network => html! {
                    <div class="stats-stack">
                        {if !cold_template.is_empty() {
                            html! {
                                <section class="bento-card panel-pad">
                                    <h3 class="cal-title" style="font-size:15px;">{"Cold Outreach Template"}</h3>
                                    <pre class="cold-email-box">{ cold_template }</pre>
                                    <p class="muted" style="margin:8px 0 0;font-size:11.5px;">
                                        {"Follow up once after 10–14 days, then stop. Target: 1 high-trust outreach per month."}
                                    </p>
                                </section>
                            }
                        } else { html! {} }}

                        <form class="bento-card panel-pad form-stack tight" onsubmit={on_add_contact}>
                            <h3 class="cal-title" style="font-size:15px;">{"Log New Relationship"}</h3>
                            <div class="form-grid-2">
                                <input type="text" class="oled-input" required={true} placeholder="Name" value={(*c_name).clone()} oninput={{
                                    let s = c_name.clone();
                                    Callback::from(move |e: InputEvent| s.set(e.target_unchecked_into::<HtmlInputElement>().value()))
                                }} />
                                <input type="text" class="oled-input" placeholder="Role / Company" value={(*c_role).clone()} oninput={{
                                    let s = c_role.clone();
                                    Callback::from(move |e: InputEvent| s.set(e.target_unchecked_into::<HtmlInputElement>().value()))
                                }} />
                                <input type="text" class="oled-input" placeholder="How known" value={(*c_how).clone()} oninput={{
                                    let s = c_how.clone();
                                    Callback::from(move |e: InputEvent| s.set(e.target_unchecked_into::<HtmlInputElement>().value()))
                                }} />
                                <input type="text" class="oled-input" placeholder="What you sent / asked" value={(*c_sent).clone()} oninput={{
                                    let s = c_sent.clone();
                                    Callback::from(move |e: InputEvent| s.set(e.target_unchecked_into::<HtmlInputElement>().value()))
                                }} />
                                <select class="oled-input" value={(*c_status).clone()} onchange={{
                                    let s = c_status.clone();
                                    Callback::from(move |e: Event| s.set(e.target_unchecked_into::<HtmlSelectElement>().value()))
                                }}>
                                    <option value="waiting" selected={c_status.as_str() == "waiting"}>{"Waiting for reply"}</option>
                                    <option value="replied" selected={c_status.as_str() == "replied"}>{"Replied"}</option>
                                    <option value="meeting" selected={c_status.as_str() == "meeting"}>{"Meeting / Call set"}</option>
                                    <option value="archived" selected={c_status.as_str() == "archived"}>{"Closed / Archived"}</option>
                                </select>
                                <input type="date" class="oled-input" aria-label="Next follow-up date" value={(*c_follow).clone()} onchange={{
                                    let s = c_follow.clone();
                                    Callback::from(move |e: Event| s.set(e.target_unchecked_into::<HtmlInputElement>().value()))
                                }} />
                            </div>
                            <div style="display:flex;justify-content:flex-end;">
                                <button type="submit" class="oled-btn-primary compact">
                                    { icons::plus(14, 2.2) }
                                    {"Add Contact"}
                                </button>
                            </div>
                        </form>

                        {if props.data.network_contacts.is_empty() {
                            html! {
                                <div class="bento-card muted" style="padding:24px;text-align:center;font-size:13px;">
                                    {"No contacts logged yet."}
                                </div>
                            }
                        } else {
                            html! {
                                <div class="form-stack tight">
                                    {for props.data.network_contacts.iter().map(|c| {
                                        let cid = c.id.clone();
                                        let cb = props.on_delete_contact.clone();
                                        let on_del = Callback::from(move |_: MouseEvent| cb.emit(cid.clone()));
                                        html! {
                                            <div key={c.id.clone()} class="bento-card" style="padding:16px;display:flex;align-items:flex-start;justify-content:space-between;gap:12px;">
                                                <div style="min-width:0;">
                                                    <div class="badge-row" style="gap:8px;">
                                                        <span class="fw-600" style="font-size:14.5px;">{ &c.name }</span>
                                                        {if !c.role.is_empty() { html! { <span class="muted" style="font-size:12px;">{ &c.role }</span> } } else { html! {} }}
                                                        <span class="tag-badge" style="text-transform:uppercase;">{ &c.reply_status }</span>
                                                    </div>
                                                    <p style="margin:4px 0 0;font-size:12px;color:#aeaeb2;">
                                                        { format!(
                                                            "{}{}",
                                                            if c.how_known.is_empty() { String::new() } else { format!("{} · ", c.how_known) },
                                                            if c.what_sent.is_empty() { "Logged" } else { c.what_sent.as_str() }
                                                        ) }
                                                    </p>
                                                    <p class="dim" style="margin:2px 0 0;font-size:11.5px;">
                                                        { format!(
                                                            "Last: {}{}",
                                                            if c.last_contact_date.is_empty() { "—" } else { c.last_contact_date.as_str() },
                                                            if c.next_follow_up_date.is_empty() { String::new() } else { format!(" · Follow up: {}", c.next_follow_up_date) }
                                                        ) }
                                                    </p>
                                                </div>
                                                <button type="button" class="oled-btn-ghost" aria-label={format!("Delete {}", c.name)} onclick={on_del}>
                                                    { icons::trash(15) }
                                                </button>
                                            </div>
                                        }
                                    })}
                                </div>
                            }
                        }}
                    </div>
                },
                HubSection::Finance => html! {
                    <div class="stats-stack">
                        <div class="finance-grid">
                            <div class="bento-card panel-pad">
                                <div class="field-label" style="margin:0;">{ format!("{month_key} Spend vs ₹1,000 Cap") }</div>
                                <div class="hero-number-row" style="margin-top:8px;">
                                    <span class="hero-number metric tabular-nums" style="font-size:34px;">
                                        { format!("₹{}", format_inr(month_exp)) }
                                    </span>
                                    <span class="hero-unit sm tabular-nums">
                                        { format!("/ ₹{}", format_inr(MONTHLY_BUDGET_CAP_INR as f64)) }
                                    </span>
                                </div>
                                <div class="progress-track">
                                    <div class="progress-fill" style={format!("width:{month_pct}%;")} />
                                </div>
                            </div>
                            <div class="bento-card panel-pad">
                                <div class="field-label" style="margin:0;">{"2-Year Totals (2027–2028)"}</div>
                                <div style="display:flex;gap:24px;margin-top:10px;">
                                    <div>
                                        <div class="tabular-nums" style="font-size:28px;font-weight:700;">{ format!("₹{}", format_inr(all_exp)) }</div>
                                        <div class="muted" style="font-size:11.5px;">{"Spent (₹24k cap)"}</div>
                                    </div>
                                    <div>
                                        <div class="tabular-nums" style="font-size:28px;font-weight:700;">{ format!("₹{}", format_inr(all_inc)) }</div>
                                        <div class="muted" style="font-size:11.5px;">{"Creative Income"}</div>
                                    </div>
                                </div>
                            </div>
                        </div>

                        <form class="bento-card panel-pad form-stack tight" onsubmit={on_add_finance}>
                            <h3 class="cal-title" style="font-size:15px;">{"Log Expense or Income"}</h3>
                            <div class="finance-form-grid">
                                <select class="oled-input" value={(*f_type).clone()} onchange={{
                                    let s = f_type.clone();
                                    Callback::from(move |e: Event| s.set(e.target_unchecked_into::<HtmlSelectElement>().value()))
                                }}>
                                    <option value="expense" selected={f_type.as_str() == "expense"}>{"Expense"}</option>
                                    <option value="income" selected={f_type.as_str() == "income"}>{"Income"}</option>
                                </select>
                                <select class="oled-input" value={f_tag.as_str()} onchange={{
                                    let s = f_tag.clone();
                                    Callback::from(move |e: Event| {
                                        if let Some(tag) = ProjectTag::from_str(&e.target_unchecked_into::<HtmlSelectElement>().value()) {
                                            s.set(tag);
                                        }
                                    })
                                }}>
                                    {for ProjectTag::ALL.iter().map(|&tag| {
                                        html! { <option value={tag.as_str()} selected={*f_tag == tag}>{ tag.as_str() }</option> }
                                    })}
                                </select>
                                <input type="date" class="oled-input tabular-nums" value={(*f_date).clone()} onchange={{
                                    let s = f_date.clone();
                                    Callback::from(move |e: Event| s.set(e.target_unchecked_into::<HtmlInputElement>().value()))
                                }} />
                                <input type="number" required={true} min="1" placeholder="₹ Amount" class="oled-input tabular-nums" value={(*f_amt).clone()} oninput={{
                                    let s = f_amt.clone();
                                    Callback::from(move |e: InputEvent| s.set(e.target_unchecked_into::<HtmlInputElement>().value()))
                                }} />
                                <input type="text" required={true} placeholder="Description" class="oled-input finance-desc-span" value={(*f_desc).clone()} oninput={{
                                    let s = f_desc.clone();
                                    Callback::from(move |e: InputEvent| s.set(e.target_unchecked_into::<HtmlInputElement>().value()))
                                }} />
                            </div>
                            <div style="display:flex;justify-content:flex-end;">
                                <button type="submit" class="oled-btn-primary compact">
                                    { icons::plus(14, 2.2) }
                                    {"Log Entry"}
                                </button>
                            </div>
                        </form>

                        <div class="form-stack" style="gap:8px;">
                            {for props.data.finance_entries.iter().map(|entry| {
                                let fid = entry.id.clone();
                                let cb = props.on_delete_finance_entry.clone();
                                let on_del = Callback::from(move |_: MouseEvent| cb.emit(fid.clone()));
                                let sign = if entry.r#type == "income" { "+" } else { "-" };
                                html! {
                                    <div key={entry.id.clone()} class="bento-card" style="padding:12px 16px;display:flex;align-items:center;justify-content:space-between;gap:12px;">
                                        <div style="min-width:0;">
                                            <div class="badge-row" style="gap:6px;font-size:12px;">
                                                <span class="tag-badge">{ entry.project_tag.as_str() }</span>
                                                <span class="muted">{ &entry.date_key }</span>
                                                <span class="dim">{"·"}</span>
                                                <span style="text-transform:uppercase;color:#aeaeb2;">{ &entry.r#type }</span>
                                            </div>
                                            <div class="truncate fw-600" style="margin-top:2px;font-size:13.5px;">{ &entry.description }</div>
                                        </div>
                                        <div class="btn-group" style="flex-shrink:0;">
                                            <span class="tabular-nums" style="font-size:15px;font-weight:700;">
                                                { format!("{sign}₹{}", format_inr(entry.amount_inr)) }
                                            </span>
                                            <button type="button" class="oled-btn-ghost" aria-label="Delete finance entry" onclick={on_del}>
                                                { icons::trash(14) }
                                            </button>
                                        </div>
                                    </div>
                                }
                            })}
                        </div>
                    </div>
                },
            }}
        </div>
    }
}
