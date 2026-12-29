use std::rc::Rc;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use web_sys::{FileReader, HtmlInputElement};
use yew::prelude::*;

use crate::components::modal::Modal;
use crate::icons;
use crate::storage::{parse_backup_json, parse_roadmap_pack_json};
use crate::types::{
    AuthUser, DepartmentId, DepartmentTargets, RoadmapPack, StudioBackupPayload, StudioSettings,
};

#[derive(Properties, PartialEq)]
pub struct SettingsModalProps {
    pub open: bool,
    pub settings: StudioSettings,
    pub user: Option<AuthUser>,
    pub firebase_configured: bool,
    pub local_draft_count: usize,
    pub roadmap_pack: Option<RoadmapPack>,
    pub on_close: Callback<()>,
    pub on_save_goal_targets: Callback<(f64, DepartmentTargets)>,
    pub on_export_backup: Callback<()>,
    pub on_import_backup: Callback<(StudioBackupPayload, bool)>,
    pub on_import_roadmap_pack: Callback<RoadmapPack>,
    pub on_export_roadmap_pack: Callback<()>,
    pub on_remove_roadmap_pack: Callback<()>,
    pub on_sign_in: Callback<()>,
    pub on_sign_out: Callback<()>,
    pub on_import_local_to_cloud: Callback<()>,
}

#[function_component(SettingsModal)]
pub fn settings_modal(props: &SettingsModalProps) -> Html {
    let file_input_ref = use_node_ref();
    let pack_input_ref = use_node_ref();
    let goal_str = use_state(|| format!("{}", props.settings.weekly_goal_hours));
    let targets = use_state(|| props.settings.department_targets);
    let status_msg = use_state(|| None::<String>);
    let error_msg = use_state(|| None::<String>);
    let pending_import = use_state(|| None::<StudioBackupPayload>);
    let confirm_remove_pack = use_state(|| false);

    let settings_snapshot = props.settings.clone();

    {
        let goal_str = goal_str.clone();
        let targets = targets.clone();
        let status_msg = status_msg.clone();
        let error_msg = error_msg.clone();
        let pending_import = pending_import.clone();
        let confirm_remove_pack = confirm_remove_pack.clone();

        use_effect_with(props.open, move |open| {
            if *open {
                goal_str.set(format!("{}", settings_snapshot.weekly_goal_hours));
                targets.set(settings_snapshot.department_targets);
                status_msg.set(None);
                error_msg.set(None);
                pending_import.set(None);
                confirm_remove_pack.set(false);
            }
            || ()
        });
    }

    let target_sum = targets.total();
    let is_balanced = (target_sum - 100.0).abs() < 0.01;

    let on_goal = {
        let goal_str = goal_str.clone();
        Callback::from(move |e: InputEvent| {
            let el: HtmlInputElement = e.target_unchecked_into();
            goal_str.set(el.value());
        })
    };

    let on_save = {
        let goal_str = goal_str.clone();
        let targets = targets.clone();
        let error_msg = error_msg.clone();
        let status_msg = status_msg.clone();
        let on_save = props.on_save_goal_targets.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let goal = goal_str
                .trim()
                .parse::<f64>()
                .ok()
                .filter(|v| v.is_finite());
            let Some(g) = goal.filter(|&v| (0.5..=168.0).contains(&v)) else {
                error_msg.set(Some(
                    "Weekly hour goal must be between 0.5 and 168 hours.".to_string(),
                ));
                return;
            };
            error_msg.set(None);
            let rounded_goal = (g * 10.0).round() / 10.0;
            on_save.emit((rounded_goal, *targets));
            status_msg.set(Some("Preferences saved.".to_string()));
        })
    };

    let on_trigger_pack_import = {
        let pack_input_ref = pack_input_ref.clone();
        Callback::from(move |_: MouseEvent| {
            if let Some(el) = pack_input_ref.cast::<HtmlInputElement>() {
                el.click();
            }
        })
    };

    let on_pack_file_change = {
        let on_import_pack = props.on_import_roadmap_pack.clone();
        let status_msg = status_msg.clone();
        let error_msg = error_msg.clone();
        Callback::from(move |e: Event| {
            let input: HtmlInputElement = e.target_unchecked_into();
            let Some(files) = input.files() else { return };
            let Some(file) = files.get(0) else { return };
            input.set_value("");
            error_msg.set(None);
            status_msg.set(None);

            let Ok(reader) = FileReader::new() else {
                error_msg.set(Some("Could not initialize file reader.".to_string()));
                return;
            };
            let reader_rc = Rc::new(reader);
            let reader_cb = reader_rc.clone();
            let on_import_pack = on_import_pack.clone();
            let status_msg = status_msg.clone();
            let error_msg_cb = error_msg.clone();

            let onload = Closure::once_into_js(move |_ev: Event| {
                let text = reader_cb
                    .result()
                    .ok()
                    .and_then(|v| v.as_string())
                    .unwrap_or_default();
                match parse_roadmap_pack_json(&text) {
                    Ok(pack) => {
                        let wk_count = pack.weeks.len();
                        on_import_pack.emit(pack);
                        status_msg.set(Some(format!(
                            "Imported private roadmap pack ({wk_count} weeks) linked to your account."
                        )));
                    }
                    Err(err) => error_msg_cb.set(Some(err)),
                }
            });
            reader_rc.set_onload(Some(onload.unchecked_ref()));
            if reader_rc.read_as_text(&file).is_err() {
                error_msg.set(Some("Failed to read roadmap file.".to_string()));
            }
        })
    };

    let on_export_pack = {
        let cb = props.on_export_roadmap_pack.clone();
        let status_msg = status_msg.clone();
        Callback::from(move |_: MouseEvent| {
            cb.emit(());
            status_msg.set(Some("Private roadmap JSON downloaded.".to_string()));
        })
    };

    let on_remove_pack = {
        let confirm = confirm_remove_pack.clone();
        let cb = props.on_remove_roadmap_pack.clone();
        let status_msg = status_msg.clone();
        Callback::from(move |_: MouseEvent| {
            if !*confirm {
                confirm.set(true);
                return;
            }
            cb.emit(());
            confirm.set(false);
            status_msg.set(Some("Private roadmap pack removed from this account.".to_string()));
        })
    };

    let on_export = {
        let on_export_backup = props.on_export_backup.clone();
        let status_msg = status_msg.clone();
        Callback::from(move |_: MouseEvent| {
            on_export_backup.emit(());
            status_msg.set(Some("Backup JSON downloaded.".to_string()));
        })
    };

    let on_trigger_import = {
        let file_input_ref = file_input_ref.clone();
        Callback::from(move |_: MouseEvent| {
            if let Some(el) = file_input_ref.cast::<HtmlInputElement>() {
                el.click();
            }
        })
    };

    let on_file_change = {
        let pending_import = pending_import.clone();
        let error_msg = error_msg.clone();
        let status_msg = status_msg.clone();
        Callback::from(move |e: Event| {
            let input: HtmlInputElement = e.target_unchecked_into();
            let Some(files) = input.files() else { return };
            let Some(file) = files.get(0) else { return };
            input.set_value("");
            error_msg.set(None);
            status_msg.set(None);

            let Ok(reader) = FileReader::new() else {
                error_msg.set(Some("Could not initialize file reader.".to_string()));
                return;
            };
            let reader_rc = Rc::new(reader);
            let reader_for_cb = reader_rc.clone();
            let pending_import = pending_import.clone();
            let error_msg_cb = error_msg.clone();

            let onload = Closure::once_into_js(move |_ev: Event| {
                let text = reader_for_cb
                    .result()
                    .ok()
                    .and_then(|v| v.as_string())
                    .unwrap_or_default();
                match parse_backup_json(&text) {
                    Ok(payload) => pending_import.set(Some(payload)),
                    Err(err) => error_msg_cb.set(Some(err)),
                }
            });
            reader_rc.set_onload(Some(onload.unchecked_ref()));
            if reader_rc.read_as_text(&file).is_err() {
                error_msg.set(Some("Failed to read backup file.".to_string()));
            }
        })
    };

    let on_confirm_merge = {
        let pending_import = pending_import.clone();
        let on_import = props.on_import_backup.clone();
        let status_msg = status_msg.clone();
        Callback::from(move |_: MouseEvent| {
            if let Some(payload) = (*pending_import).clone() {
                let count = payload.shifts.len();
                on_import.emit((payload, false));
                pending_import.set(None);
                status_msg.set(Some(format!("Merged {count} shifts from backup.")));
            }
        })
    };

    let on_confirm_replace = {
        let pending_import = pending_import.clone();
        let on_import = props.on_import_backup.clone();
        let status_msg = status_msg.clone();
        Callback::from(move |_: MouseEvent| {
            if let Some(payload) = (*pending_import).clone() {
                let count = payload.shifts.len();
                on_import.emit((payload, true));
                pending_import.set(None);
                status_msg.set(Some(format!("Restored {count} shifts from backup.")));
            }
        })
    };

    let on_cancel_import = {
        let pending_import = pending_import.clone();
        Callback::from(move |_: MouseEvent| pending_import.set(None))
    };

    let on_sign_in_click = {
        let cb = props.on_sign_in.clone();
        let on_close = props.on_close.clone();
        Callback::from(move |_: MouseEvent| {
            cb.emit(());
            on_close.emit(());
        })
    };

    let on_sign_out_click = {
        let cb = props.on_sign_out.clone();
        let on_close = props.on_close.clone();
        Callback::from(move |_: MouseEvent| {
            cb.emit(());
            on_close.emit(());
        })
    };

    let on_merge_local = {
        let cb = props.on_import_local_to_cloud.clone();
        let status_msg = status_msg.clone();
        Callback::from(move |_: MouseEvent| {
            cb.emit(());
            status_msg.set(Some("Local offline entries synced to your account.".to_string()));
        })
    };

    html! {
        <Modal
            open={props.open}
            title="Settings"
            subtitle={Some(AttrValue::from("Private roadmap pack, targets, backups & sync."))}
            wide={true}
            on_close={props.on_close.clone()}
        >
            <div class="form-stack">
                // Private Account-Linked Roadmap Pack
                <div class="inset-box emphasis">
                    <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;margin-bottom:6px;">
                        <span class="field-label" style="margin:0;color:#fff;display:inline-flex;align-items:center;gap:6px;">
                            { icons::lock_icon(13) }
                            {"Private Roadmap Pack"}
                        </span>
                        <span class="muted tabular-nums text-xs">
                            {match props.roadmap_pack {
                                Some(ref p) => format!("{} weeks", p.weeks.len()),
                                None => "Not linked".to_string(),
                            }}
                        </span>
                    </div>
                    <p class="muted" style="margin:0 0 12px;font-size:12px;line-height:1.45;">
                        {"Your personal 104-week tasks and Career Hub data are stored exclusively under your Google account in Firestore (never shipped inside the public site)."}
                    </p>
                    <div class="btn-group">
                        <button r#type="button" class="oled-btn-primary compact" onclick={on_trigger_pack_import}>
                            { icons::upload(14) }
                            {if props.roadmap_pack.is_some() { "Replace Pack JSON" } else { "Import Pack JSON" }}
                        </button>
                        {if props.roadmap_pack.is_some() {
                            html! {
                                <>
                                    <button r#type="button" class="oled-btn-secondary compact" onclick={on_export_pack}>
                                        { icons::download(14) }
                                        {"Export"}
                                    </button>
                                    <button r#type="button" class="oled-btn-ghost" style="font-size:12px;" onclick={on_remove_pack}>
                                        { icons::trash(13) }
                                        {if *confirm_remove_pack { "Confirm remove" } else { "Remove" }}
                                    </button>
                                </>
                            }
                        } else {
                            html! {}
                        }}
                    </div>
                    <input
                        ref={pack_input_ref}
                        r#type="file"
                        accept="application/json,.json"
                        style="display:none;"
                        onchange={on_pack_file_change}
                    />
                </div>

                <form class="form-stack tight section-divider" onsubmit={on_save}>
                    <div>
                        <label class="field-label" r#for="settings-goal">{"Weekly Hour Goal"}</label>
                        <div style="display:flex;align-items:center;gap:10px;">
                            <input
                                id="settings-goal"
                                r#type="number"
                                step="0.5"
                                min="0.5"
                                max="168"
                                inputmode="decimal"
                                class="oled-input tabular-nums"
                                style="max-width:140px;font-size:17px;font-weight:600;"
                                value={(*goal_str).clone()}
                                oninput={on_goal}
                            />
                            <span class="muted" style="font-size:14px;">{"hrs / week"}</span>
                        </div>
                    </div>

                    <div>
                        <div style="display:flex;align-items:center;justify-content:space-between;margin-bottom:8px;">
                            <span class="field-label" style="margin:0;">{"Department Targets"}</span>
                            <span
                                class="tabular-nums text-xs fw-600"
                                style={if is_balanced { "color:#fff;" } else { "color:#aeaeb2;" }}
                            >
                                { format!("Total: {target_sum}%") }
                            </span>
                        </div>
                        <div class="form-grid-2">
                            {for DepartmentId::ALL.iter().map(|&dept| {
                                let input_id = format!("target-{}", dept.as_str());
                                let val = targets.get(dept);
                                let targets = targets.clone();
                                let oninput = Callback::from(move |e: InputEvent| {
                                    let el: HtmlInputElement = e.target_unchecked_into();
                                    let raw = el.value().parse::<f64>().unwrap_or(0.0);
                                    let mut next = *targets;
                                    next.set(dept, raw);
                                    targets.set(next);
                                });
                                html! {
                                    <div class="target-input-card">
                                        <label
                                            r#for={input_id.clone()}
                                            class="muted truncate"
                                            style="display:block;font-size:12px;"
                                        >
                                            { dept.name() }
                                        </label>
                                        <div style="display:flex;align-items:center;gap:6px;margin-top:4px;">
                                            <input
                                                id={input_id}
                                                r#type="number"
                                                min="0"
                                                max="100"
                                                step="1"
                                                inputmode="numeric"
                                                class="target-input-inline tabular-nums"
                                                value={format!("{val}")}
                                                {oninput}
                                            />
                                            <span class="muted" style="font-size:13px;">{"%"}</span>
                                        </div>
                                    </div>
                                }
                            })}
                        </div>
                    </div>

                    <div style="display:flex;justify-content:flex-end;">
                        <button r#type="submit" class="oled-btn-primary">{"Save Targets"}</button>
                    </div>
                </form>

                // Backup & Restore
                <div class="section-divider">
                    <span class="field-label">{"Backup & Restore"}</span>
                    <div class="form-grid-2">
                        <button r#type="button" class="oled-btn-secondary" style="width:100%;" onclick={on_export}>
                            { icons::download(16) }
                            {"Export JSON"}
                        </button>
                        <button r#type="button" class="oled-btn-secondary" style="width:100%;" onclick={on_trigger_import}>
                            { icons::upload(16) }
                            {"Import JSON"}
                        </button>
                        <input
                            ref={file_input_ref}
                            r#type="file"
                            accept="application/json,.json"
                            style="display:none;"
                            onchange={on_file_change}
                        />
                    </div>

                    {if let Some(ref payload) = *pending_import {
                        html! {
                            <div class="inset-box emphasis" style="margin-top:12px;">
                                <p style="margin:0;font-size:13px;">
                                    {"Loaded backup: "}
                                    <strong class="tabular-nums">{ payload.shifts.len() }</strong>
                                    {" shifts, "}
                                    <strong class="tabular-nums">{ payload.reviews.len() }</strong>
                                    {" reviews, "}
                                    <strong class="tabular-nums">{ payload.network_contacts.len() }</strong>
                                    {" contacts."}
                                </p>
                                <div class="btn-group" style="margin-top:12px;">
                                    <button r#type="button" class="oled-btn-primary compact" onclick={on_confirm_merge}>
                                        {"Merge"}
                                    </button>
                                    <button r#type="button" class="oled-btn-secondary compact" onclick={on_confirm_replace}>
                                        {"Replace all"}
                                    </button>
                                    <button r#type="button" class="oled-btn-ghost" onclick={on_cancel_import}>
                                        {"Cancel"}
                                    </button>
                                </div>
                            </div>
                        }
                    } else {
                        html! {}
                    }}
                </div>

                // Cloud Sync
                <div class="section-divider">
                    <span class="field-label">{"Cloud Sync"}</span>
                    {if let Some(ref user) = props.user {
                        let name = if user.display_name.is_empty() {
                            "Google Account"
                        } else {
                            user.display_name.as_str()
                        };
                        html! {
                            <div class="form-stack tight">
                                <div class="inset-box" style="display:flex;align-items:center;justify-content:space-between;gap:12px;">
                                    <div style="min-width:0;">
                                        <div class="fw-600 truncate" style="font-size:14px;">{ name }</div>
                                        <div class="muted truncate" style="font-size:12.5px;">{ &user.email }</div>
                                    </div>
                                    <button r#type="button" class="oled-btn-secondary compact" style="flex-shrink:0;" onclick={on_sign_out_click}>
                                        { icons::log_out(14) }
                                        {"Sign Out"}
                                    </button>
                                </div>
                                {if props.local_draft_count > 0 {
                                    let suffix = if props.local_draft_count == 1 { "" } else { "s" };
                                    html! {
                                        <button r#type="button" class="oled-btn-secondary" style="width:100%;font-size:13px;" onclick={on_merge_local}>
                                            { icons::refresh(14) }
                                            { format!("Merge {} local device item{suffix} into account", props.local_draft_count) }
                                        </button>
                                    }
                                } else {
                                    html! {}
                                }}
                            </div>
                        }
                    } else if props.firebase_configured {
                        html! {
                            <div class="inset-box" style="display:flex;align-items:center;justify-content:space-between;gap:12px;">
                                <div style="min-width:0;">
                                    <div class="fw-600" style="font-size:14px;">{"Local-only mode"}</div>
                                    <div class="muted" style="font-size:12.5px;">
                                        {"Sign in with Google to access your private roadmap across devices."}
                                    </div>
                                </div>
                                <button r#type="button" class="oled-btn-primary compact" style="flex-shrink:0;" onclick={on_sign_in_click}>
                                    { icons::log_in(14) }
                                    {"Sign In"}
                                </button>
                            </div>
                        }
                    } else {
                        html! {
                            <div class="inset-box muted" style="font-size:12.5px;line-height:1.55;">
                                {"Running offline in local browser storage. Configure "}
                                <code style="color:#d1d1d6;">{"firebase-config.js"}</code>
                                {" to enable Google Sign-In and cross-device Firestore sync."}
                            </div>
                        }
                    }}
                </div>

                {if let Some(ref err) = *error_msg {
                    html! { <p class="notice-box strong" role="status">{ err }</p> }
                } else if let Some(ref ok) = *status_msg {
                    html! { <p class="notice-box" role="status">{ ok }</p> }
                } else {
                    html! {}
                }}
            </div>
        </Modal>
    }
}
