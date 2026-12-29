use web_sys::{HtmlInputElement, HtmlTextAreaElement, ScrollBehavior, ScrollToOptions};
use yew::prelude::*;

use crate::date::{format_week_label, get_monday_week_key_from_ms, get_next_week_key};
use crate::icons;
use crate::types::WeeklyReview;

#[derive(Debug, Clone, PartialEq)]
pub struct SaveReviewPayload {
    pub id: String,
    pub week_key: String,
    pub shipped: String,
    pub stalled: String,
    pub next_friday_lock: String,
    pub sync_next_lock: bool,
    pub created_at: Option<i64>,
}

#[derive(Properties, PartialEq)]
pub struct ReviewViewProps {
    pub reviews: Vec<WeeklyReview>,
    pub now_ms: i64,
    pub on_save_review: Callback<SaveReviewPayload>,
    pub on_delete_review: Callback<String>,
}

#[function_component(ReviewView)]
pub fn review_view(props: &ReviewViewProps) -> Html {
    let current_week_key = get_monday_week_key_from_ms(props.now_ms);
    let existing_current = props
        .reviews
        .iter()
        .find(|r| r.week_key == current_week_key)
        .cloned();

    let editing_id = use_state(|| existing_current.as_ref().map(|r| r.id.clone()));
    let week_key = use_state(|| current_week_key.clone());
    let shipped = use_state(|| {
        existing_current
            .as_ref()
            .map(|r| r.shipped.clone())
            .unwrap_or_default()
    });
    let stalled = use_state(|| {
        existing_current
            .as_ref()
            .map(|r| r.stalled.clone())
            .unwrap_or_default()
    });
    let next_lock = use_state(|| {
        existing_current
            .as_ref()
            .map(|r| r.next_friday_lock.clone())
            .unwrap_or_default()
    });
    let sync_next_lock = use_state(|| true);
    let saved_msg = use_state(|| None::<String>);
    let confirm_delete_id = use_state(|| None::<String>);

    {
        let editing_id = editing_id.clone();
        let shipped = shipped.clone();
        let stalled = stalled.clone();
        let next_lock = next_lock.clone();
        let week_now = current_week_key.clone();
        let wk_state = (*week_key).clone();
        let edit_state = (*editing_id).clone();
        use_effect_with(existing_current.clone(), move |curr| {
            if edit_state.is_none() && wk_state == week_now {
                if let Some(ref r) = curr {
                    editing_id.set(Some(r.id.clone()));
                    shipped.set(r.shipped.clone());
                    stalled.set(r.stalled.clone());
                    next_lock.set(r.next_friday_lock.clone());
                }
            }
            || ()
        });
    }

    let on_shipped = {
        let shipped = shipped.clone();
        Callback::from(move |e: InputEvent| {
            let el: HtmlTextAreaElement = e.target_unchecked_into();
            shipped.set(el.value());
        })
    };

    let on_stalled = {
        let stalled = stalled.clone();
        Callback::from(move |e: InputEvent| {
            let el: HtmlTextAreaElement = e.target_unchecked_into();
            stalled.set(el.value());
        })
    };

    let on_next_lock = {
        let next_lock = next_lock.clone();
        Callback::from(move |e: InputEvent| {
            let el: HtmlInputElement = e.target_unchecked_into();
            next_lock.set(el.value());
        })
    };

    let on_sync_toggle = {
        let sync_next_lock = sync_next_lock.clone();
        Callback::from(move |e: Event| {
            let el: HtmlInputElement = e.target_unchecked_into();
            sync_next_lock.set(el.checked());
        })
    };

    let on_reset_week = {
        let editing_id = editing_id.clone();
        let week_key = week_key.clone();
        let shipped = shipped.clone();
        let stalled = stalled.clone();
        let next_lock = next_lock.clone();
        let saved_msg = saved_msg.clone();
        let curr_wk = current_week_key.clone();
        let existing = existing_current.clone();
        Callback::from(move |_: MouseEvent| {
            editing_id.set(existing.as_ref().map(|r| r.id.clone()));
            week_key.set(curr_wk.clone());
            shipped.set(
                existing
                    .as_ref()
                    .map(|r| r.shipped.clone())
                    .unwrap_or_default(),
            );
            stalled.set(
                existing
                    .as_ref()
                    .map(|r| r.stalled.clone())
                    .unwrap_or_default(),
            );
            next_lock.set(
                existing
                    .as_ref()
                    .map(|r| r.next_friday_lock.clone())
                    .unwrap_or_default(),
            );
            saved_msg.set(None);
        })
    };

    let on_submit = {
        let editing_id = editing_id.clone();
        let week_key = week_key.clone();
        let shipped = shipped.clone();
        let stalled = stalled.clone();
        let next_lock = next_lock.clone();
        let sync_next_lock = sync_next_lock.clone();
        let saved_msg = saved_msg.clone();
        let reviews = props.reviews.clone();
        let on_save = props.on_save_review.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            if shipped.trim().is_empty()
                && stalled.trim().is_empty()
                && next_lock.trim().is_empty()
            {
                return;
            }
            let id = (*editing_id)
                .clone()
                .unwrap_or_else(|| (*week_key).clone());
            let created_at = reviews
                .iter()
                .find(|r| r.id == id)
                .map(|r| r.created_at);
            let msg = if *sync_next_lock && !next_lock.trim().is_empty() {
                format!(
                    "Saved · Next Friday Lock set for {}",
                    format_week_label(&get_next_week_key(&week_key))
                )
            } else {
                "Sunday Review saved.".to_string()
            };
            on_save.emit(SaveReviewPayload {
                id,
                week_key: (*week_key).clone(),
                shipped: (*shipped).clone(),
                stalled: (*stalled).clone(),
                next_friday_lock: (*next_lock).clone(),
                sync_next_lock: *sync_next_lock,
                created_at,
            });
            saved_msg.set(Some(msg));
        })
    };

    let can_submit =
        !shipped.trim().is_empty() || !stalled.trim().is_empty() || !next_lock.trim().is_empty();
    let archive_word = if props.reviews.len() == 1 {
        "entry"
    } else {
        "entries"
    };
    let submit_label = if existing_current.is_some() && *week_key == current_week_key {
        "Update Review"
    } else {
        "Save Review"
    };

    html! {
        <div class="stats-stack">
            // 3-question composer
            <section class="bento-card panel-pad">
                <div class="cal-header" style="align-items:flex-start;">
                    <div>
                        <h2 class="cal-title" style="font-size:19px;">{"Sunday Review"}</h2>
                        <p class="muted" style="margin:2px 0 0;font-size:13px;">
                            { format!("Week of {}", format_week_label(&week_key)) }
                        </p>
                    </div>
                    {if *week_key != current_week_key {
                        html! {
                            <button r#type="button" class="oled-btn-ghost" onclick={on_reset_week}>
                                {"Back to this week"}
                            </button>
                        }
                    } else {
                        html! {}
                    }}
                </div>

                <form class="form-stack tight" onsubmit={on_submit}>
                    <div>
                        <label r#for="review-shipped" class="fw-600" style="display:block;margin-bottom:6px;font-size:13px;">
                            {"1. What shipped?"}
                        </label>
                        <textarea
                            id="review-shipped"
                            rows="3"
                            class="oled-input"
                            maxlength="2000"
                            placeholder="Pages locked, reels cut, auditions submitted, concrete wins…"
                            value={(*shipped).clone()}
                            oninput={on_shipped}
                        />
                    </div>

                    <div>
                        <label r#for="review-stalled" class="fw-600" style="display:block;margin-bottom:6px;font-size:13px;">
                            {"2. Where did I stall?"}
                        </label>
                        <textarea
                            id="review-stalled"
                            rows="3"
                            class="oled-input"
                            maxlength="2000"
                            placeholder="Friction points, avoidance loops, over-scoping…"
                            value={(*stalled).clone()}
                            oninput={on_stalled}
                        />
                    </div>

                    <div>
                        <label r#for="review-next-lock" class="fw-600" style="display:block;margin-bottom:6px;font-size:13px;">
                            {"3. Next week's Friday Lock"}
                        </label>
                        <input
                            id="review-next-lock"
                            r#type="text"
                            class="oled-input"
                            maxlength="240"
                            placeholder="One crisp deliverable due next Friday"
                            value={(*next_lock).clone()}
                            oninput={on_next_lock}
                        />
                        <label class="checkbox-row">
                            <input
                                r#type="checkbox"
                                checked={*sync_next_lock}
                                onchange={on_sync_toggle}
                            />
                            {"Automatically pin this as next week's Friday Lock card"}
                        </label>
                    </div>

                    <div class="modal-footer">
                        {if let Some(ref msg) = *saved_msg {
                            html! { <span class="text-soft" style="font-size:12.5px;" role="status">{ msg }</span> }
                        } else {
                            html! { <span /> }
                        }}
                        <button r#type="submit" class="oled-btn-primary" disabled={!can_submit}>
                            { submit_label }
                        </button>
                    </div>
                </form>
            </section>

            // Chronological archive
            <section class="review-archive-list">
                <div style="display:flex;align-items:center;justify-content:space-between;padding:0 4px;">
                    <h3 class="field-label" style="margin:0;font-size:14px;">{"Archive"}</h3>
                    <span class="dim tabular-nums text-xs">
                        { format!("{} {archive_word}", props.reviews.len()) }
                    </span>
                </div>

                {if props.reviews.is_empty() {
                    html! {
                        <div class="bento-card" style="padding:40px 20px;text-align:center;">
                            <p class="text-soft fw-600" style="margin:0;font-size:14px;">
                                {"No reviews archived yet"}
                            </p>
                            <p class="dim" style="margin:4px 0 0;font-size:12.5px;">
                                {"Save your first Sunday reflection above to build a weekly log."}
                            </p>
                        </div>
                    }
                } else {
                    html! {
                        <div class="review-archive-list">
                            {for props.reviews.iter().map(|review| {
                                let r_edit = review.clone();
                                let r_del_id = review.id.clone();
                                let is_confirming = (*confirm_delete_id).as_deref() == Some(review.id.as_str());

                                let on_edit = {
                                    let editing_id = editing_id.clone();
                                    let week_key = week_key.clone();
                                    let shipped = shipped.clone();
                                    let stalled = stalled.clone();
                                    let next_lock = next_lock.clone();
                                    let saved_msg = saved_msg.clone();
                                    Callback::from(move |_: MouseEvent| {
                                        editing_id.set(Some(r_edit.id.clone()));
                                        week_key.set(r_edit.week_key.clone());
                                        shipped.set(r_edit.shipped.clone());
                                        stalled.set(r_edit.stalled.clone());
                                        next_lock.set(r_edit.next_friday_lock.clone());
                                        saved_msg.set(None);
                                        if let Some(win) = web_sys::window() {
                                            #[allow(unused_mut)]
                                            let mut opts = ScrollToOptions::new();
                                            opts.set_top(0.0);
                                            opts.set_behavior(ScrollBehavior::Smooth);
                                            win.scroll_to_with_scroll_to_options(&opts);
                                        }
                                    })
                                };

                                let on_delete = {
                                    let confirm_delete_id = confirm_delete_id.clone();
                                    let on_del = props.on_delete_review.clone();
                                    Callback::from(move |_: MouseEvent| {
                                        if (*confirm_delete_id).as_deref() != Some(r_del_id.as_str()) {
                                            confirm_delete_id.set(Some(r_del_id.clone()));
                                            return;
                                        }
                                        on_del.emit(r_del_id.clone());
                                        confirm_delete_id.set(None);
                                    })
                                };

                                html! {
                                    <article key={review.id.clone()} class="bento-card" style="padding:20px;">
                                        <div style="display:flex;align-items:center;justify-content:space-between;gap:12px;">
                                            <h4 style="margin:0;font-size:15.5px;font-weight:600;">
                                                { format!("Week of {}", format_week_label(&review.week_key)) }
                                            </h4>
                                            <div class="btn-group" style="gap:4px;">
                                                <button r#type="button" class="oled-btn-ghost" style="padding:4px 10px;font-size:12px;" onclick={on_edit}>
                                                    {"Edit"}
                                                </button>
                                                <button
                                                    r#type="button"
                                                    class="oled-btn-ghost"
                                                    style="padding:4px 10px;font-size:12px;"
                                                    aria-label={format!("Delete review for week of {}", format_week_label(&review.week_key))}
                                                    onclick={on_delete}
                                                >
                                                    { icons::trash(14) }
                                                    {if is_confirming { "Confirm" } else { "" }}
                                                </button>
                                            </div>
                                        </div>

                                        <dl class="review-dl">
                                            {if !review.shipped.is_empty() {
                                                html! {
                                                    <div>
                                                        <dt>{"What shipped"}</dt>
                                                        <dd class="pre-wrap" style="color:#e5e5ea;">{ &review.shipped }</dd>
                                                    </div>
                                                }
                                            } else {
                                                html! {}
                                            }}
                                            {if !review.stalled.is_empty() {
                                                html! {
                                                    <div>
                                                        <dt>{"Where I stalled"}</dt>
                                                        <dd class="pre-wrap" style="color:#aeaeb2;">{ &review.stalled }</dd>
                                                    </div>
                                                }
                                            } else {
                                                html! {}
                                            }}
                                            {if !review.next_friday_lock.is_empty() {
                                                html! {
                                                    <div>
                                                        <dt>{"Next Friday Lock"}</dt>
                                                        <dd class="fw-600" style="color:#fff;">{ &review.next_friday_lock }</dd>
                                                    </div>
                                                }
                                            } else {
                                                html! {}
                                            }}
                                        </dl>
                                    </article>
                                }
                            })}
                        </div>
                    }
                }}
            </section>
        </div>
    }
}
