//! The first free days for an operation, and the order of the work of a day (ADR 0163).

use chrono::{Datelike, NaiveDate};
use leptos::prelude::*;
use tradocraft_api_client::production::*;
use uuid::Uuid;

use super::phase2::{self as ui, DialogPanel, Mutation, Status};
use super::planning::today_date;
use super::production_board::{conflict_texts, move_operation};

/// An operation that has not started.
#[derive(Clone)]
pub(super) struct Planned {
    pub order_id: Uuid,
    pub operation_id: Uuid,
    pub title: String,
}

impl From<&ProductionBoardOperation> for Planned {
    fn from(op: &ProductionBoardOperation) -> Self {
        Self {
            order_id: op.production_order_id,
            operation_id: op.id,
            title: format!("{} · {}", op.order_number, op.name),
        }
    }
}

fn days(start: NaiveDate, end: NaiveDate) -> String {
    if start == end {
        start.to_string()
    } else {
        format!("{start} – {end}")
    }
}

/// The button that looks for free days and moves the operation to the ones that are chosen.
pub(super) fn free_slots(mutation: Mutation, planned: Planned) -> AnyView {
    let open = RwSignal::new(false);
    view! {
        <button type="button" class="tc-btn" disabled=move || mutation.pending.get()
            on:click=move |_| {
                mutation.message.set(None);
                open.set(true);
            }>"Find a free slot"</button>
        {move || open.get().then(|| view! {<FreeSlots mutation planned=planned.clone() open />})}
    }
    .into_any()
}

#[component]
fn FreeSlots(mutation: Mutation, planned: Planned, open: RwSignal<bool>) -> impl IntoView {
    let search = RwSignal::new(0_u64);
    let from = RwSignal::new(None::<NaiveDate>);
    let (order_id, operation_id) = (planned.order_id, planned.operation_id);
    let found = ui::load(search, move |client| {
        let params = ProductionOperationSlotsParams { from: from.get() };
        async move {
            let slots = client
                .production_operation_slots(order_id, operation_id, &params)
                .await?;
            // Where it is planned now: somebody may have moved it since the page was loaded.
            let order = client.get_production_order(order_id).await?;
            Ok((
                slots,
                order.operations.into_iter().find(|o| o.id == operation_id),
            ))
        }
    });
    let choose = move |slot: &ProductionSlot| {
        let body = ProductionOperationUpdate {
            work_centre_id: Some(slot.work_centre_id),
            planned_start: Some(slot.planned_start),
            planned_end: Some(slot.planned_end),
        };
        mutation.run(
            move |client| async move {
                let moved = move_operation(&client, order_id, operation_id, body, false).await;
                if !matches!(&moved, Ok(m) if m.applied) {
                    // Somebody took the days meanwhile: look again.
                    search.try_update(|n| *n = n.wrapping_add(1));
                }
                moved
            },
            move |moved| {
                let conflicts = conflict_texts(moved.conflicts).join(". ");
                if !moved.applied {
                    return Err(format!("These days are no longer free. {conflicts}"));
                }
                let _ = open.try_set(false);
                mutation.saved(format!("Operation moved. {conflicts}").trim_end());
                Ok(())
            },
        );
    };
    let title = format!("Find a free slot · {}", planned.title);
    view! {
        <DialogPanel title=title.clone() on_close=Callback::new(move |()| {
            if !mutation.pending.get_untracked() {open.set(false);}
        })>
            <h2>{title.clone()}</h2>
            <p>"The first free days on the work centres of the same division, around the work planned there."</p>
            <Status mutation=mutation />
            <label class="tc-phase-field">"Not before"
                <input class="tc-input" type="date" prop:value=move || from.get().unwrap_or_else(today_date).to_string()
                    disabled=move || mutation.pending.get()
                    on:change=move |ev| from.set(event_target_value(&ev).parse().ok()) />
            </label>
            {ui::loaded(found, move |(found, now)| {
                let rows = found.slots.into_iter().map(|slot| {
                    let here = now.as_ref().is_some_and(|now| slot.work_centre_id == now.work_centre_id
                        && slot.planned_start == now.planned_start && slot.planned_end == now.planned_end);
                    let warnings = conflict_texts(slot.conflicts.clone()).join(". ");
                    vec![
                        ui::text(format!("{} · {}", slot.work_centre_code, slot.work_centre_name)),
                        ui::text(days(slot.planned_start, slot.planned_end)),
                        ui::text(warnings),
                        if here {
                            ui::text("Planned here now")
                        } else {
                            view! {
                                <button type="button" class="tc-btn tc-btn-primary" disabled=move || mutation.pending.get()
                                    on:click=move |_| choose(&slot)>"Move here"</button>
                            }.into_any()
                        },
                    ]
                }).collect();
                ui::table(&["Work centre", "Days", "Notes", "Actions"], rows,
                    "There is no free slot in the next two years.")
            })}
            <div class="tc-phase-actions">
                <button type="button" class="tc-btn" disabled=move || mutation.pending.get()
                    on:click=move |_| open.set(false)>"Close"</button>
            </div>
        </DialogPanel>
    }
}

fn is_on(op: &ProductionBoardOperation, day: NaiveDate) -> bool {
    op.planned_start <= day && day <= op.planned_end
}

/// Still to be started and planned to start on the day: what can be put in another order.
fn waits(op: &ProductionBoardOperation, day: NaiveDate) -> bool {
    op.status == "pending" && op.planned_start == day
}

fn waiting(operations: &[ProductionBoardOperation], day: Option<NaiveDate>) -> Vec<Uuid> {
    let Some(day) = day else {
        return vec![];
    };
    operations
        .iter()
        .filter(|op| waits(op, day))
        .map(|op| op.id)
        .collect()
}

/// The day to show: the one that was shown while there is work on it, else today, else the
/// first day with work.
fn day_to_show(
    days: &[NaiveDate],
    shown: Option<NaiveDate>,
    today: NaiveDate,
) -> Option<NaiveDate> {
    shown
        .filter(|d| days.contains(d))
        .or_else(|| days.contains(&today).then_some(today))
        .or_else(|| days.first().copied())
}

/// The work of a work centre day by day, in the order in which it is to be done.
#[component]
pub(super) fn DayQueue(
    centre: Uuid,
    code: String,
    from: NaiveDate,
    to: NaiveDate,
    /// Closed, and whether the order was changed.
    on_close: Callback<bool>,
) -> impl IntoView {
    let revision = RwSignal::new(0);
    let mutation = Mutation::new(revision);
    let board = ui::load(revision, move |client| async move {
        client
            .production_planning_board(&ProductionPlanningBoardParams {
                from,
                to,
                division_id: None,
            })
            .await
    });
    // What was read last stays on screen while it is read again.
    let operations = RwSignal::new(None::<Vec<ProductionBoardOperation>>);
    let day = RwSignal::new(None::<NaiveDate>);
    let order = RwSignal::new(Vec::<Uuid>::new());
    let changed = RwSignal::new(false);
    let work_days = Memo::new(move |_| {
        operations.with(|ops| {
            let ops = ops.as_deref().unwrap_or_default();
            from.iter_days()
                .take_while(|d| *d <= to)
                .filter(|d| ops.iter().any(|op| is_on(op, *d)))
                .collect::<Vec<_>>()
        })
    });
    let stored =
        move || operations.with(|ops| waiting(ops.as_deref().unwrap_or_default(), day.get()));
    Effect::new(move |_| {
        let Some(Ok(board)) = board.get() else {
            return;
        };
        operations.set(Some(
            board
                .operations
                .into_iter()
                .filter(|op| op.work_centre_id == centre && !op.late)
                .collect(),
        ));
        day.set(day_to_show(
            &work_days.get_untracked(),
            day.get_untracked(),
            today_date(),
        ));
        order.set(untrack(stored));
    });
    let dirty = Memo::new(move |_| order.get() != stored());
    let can_write = move || ui::can("production.write");
    // While it is read again too: the answer replaces what is on the screen.
    let busy = Memo::new(move |_| mutation.pending.get() || board.with(Option::is_none));
    let shift = move |id: Uuid, down: bool| {
        order.update(|order| {
            let Some(at) = order.iter().position(|o| *o == id) else {
                return;
            };
            let to = if down { at + 1 } else { at.wrapping_sub(1) };
            if to < order.len() {
                order.swap(at, to);
            }
        });
    };
    let save = move |_| {
        let Some(date) = day.get_untracked() else {
            return;
        };
        let body = ProductionQueueInput {
            date,
            operation_ids: order.get_untracked(),
        };
        mutation.run(
            move |client| async move {
                ui::or_reload(mutation, client.set_work_centre_queue(centre, &body).await)
            },
            move |()| {
                changed.set(true);
                mutation.saved("Order saved.");
                Ok(())
            },
        );
    };
    let close = move || {
        if !mutation.pending.get_untracked() {
            on_close.run(changed.get_untracked());
        }
    };
    let title = format!("Order of the work · {code}");
    let find =
        move |id: Uuid| operations.with(|ops| ops.iter().flatten().find(|op| op.id == id).cloned());
    view! {
        <DialogPanel title=title.clone() on_close=Callback::new(move |()| close())>
            <h2>{title.clone()}</h2>
            <Status mutation=mutation />
            {move || match board.get() {
                Some(Err(error)) => view! {<p class="tc-alert-error" role="alert">{error}</p>}.into_any(),
                None if operations.with(Option::is_none) => view! {<p role="status">"Loading…"</p>}.into_any(),
                _ => ().into_any(),
            }}
            {move || (operations.with(Option::is_some) && work_days.with(Vec::is_empty))
                .then(|| view! {<p>"No work is planned here in this period."</p>})}
            <Show when=move || day.get().is_some()>
                <label class="tc-phase-field">"Day"
                    <select class="tc-input" disabled=move || dirty.get() || busy.get()
                        on:change=move |ev| {
                            day.set(event_target_value(&ev).parse().ok());
                            order.set(untrack(stored));
                            mutation.message.set(None);
                        }>
                        {move || work_days.get().into_iter().map(|d| view! {
                            <option value=d.to_string() selected=move || day.get() == Some(d)>{format!("{} {d}", d.weekday())}</option>
                        }).collect_view()}
                    </select>
                </label>
                <ul>
                    {move || {
                        let day = day.get()?;
                        Some(operations.get().unwrap_or_default().into_iter()
                            .filter(|op| is_on(op, day) && !waits(op, day))
                            .map(|op| {
                                let why = if op.status == "in_progress" {"in progress".to_owned()}
                                    else {format!("since {}", op.planned_start)};
                                view! {<li>{format!("{} · {} · {why}", op.order_number, op.name)}</li>}
                            }).collect_view())
                    }}
                </ul>
                <ol aria-label="Waiting work">
                    <For each=move || order.get() key=|id| *id children=move |id| {
                        let Some(op) = untrack(move || find(id)) else {
                            return ().into_any();
                        };
                        let name = format!("{} · {}", op.order_number, op.name);
                        let first = move || order.with(|o| o.first() == Some(&id));
                        let last = move || order.with(|o| o.last() == Some(&id));
                        view! {
                            <li>
                                <div class="tc-phase-actions">
                                    <span>{format!("{name} · {} · {} min", op.product_name, op.planned_minutes)}</span>
                                    <Show when=move || can_write() && order.with(|o| o.len() > 1)>
                                        <button type="button" class="tc-btn tc-btn-sm" aria-label=format!("Earlier: {name}")
                                            disabled=move || first() || busy.get()
                                            on:click=move |_| shift(id, false)>"↑"</button>
                                        <button type="button" class="tc-btn tc-btn-sm" aria-label=format!("Later: {name}")
                                            disabled=move || last() || busy.get()
                                            on:click=move |_| shift(id, true)>"↓"</button>
                                    </Show>
                                </div>
                            </li>
                        }.into_any()
                    } />
                </ol>
            </Show>
            <div class="tc-phase-actions">
                <Show when=move || dirty.get()>
                    <button type="button" class="tc-btn tc-btn-primary" disabled=move || busy.get()
                        on:click=save>"Save order"</button>
                    <button type="button" class="tc-btn" disabled=move || busy.get()
                        on:click=move |_| order.set(untrack(stored))>"Undo"</button>
                </Show>
                <button type="button" class="tc-btn" disabled=move || mutation.pending.get()
                    on:click=move |_| close()>"Close"</button>
            </div>
        </DialogPanel>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn d(s: &str) -> NaiveDate {
        s.parse().unwrap()
    }

    fn op(n: u128, status: &str, start: &str, end: &str) -> ProductionBoardOperation {
        serde_json::from_value(json!({
            "id": Uuid::from_u128(n), "production_order_id": Uuid::nil(), "order_number": "P1",
            "product_name": "Pump", "position": 10, "name": "Weld", "status": status,
            "work_centre_id": Uuid::nil(), "planned_minutes": 60, "planned_start": start,
            "planned_end": end, "late": false, "locked": status != "pending",
        }))
        .unwrap()
    }

    #[test]
    fn only_work_that_starts_that_day_is_put_in_order() {
        let day = d("2027-01-05");
        let ops = [
            op(1, "pending", "2027-01-04", "2027-01-05"),
            op(2, "in_progress", "2027-01-05", "2027-01-05"),
            op(4, "pending", "2027-01-05", "2027-01-06"),
            op(3, "pending", "2027-01-05", "2027-01-05"),
            op(5, "pending", "2027-01-06", "2027-01-06"),
        ];
        assert_eq!(
            waiting(&ops, Some(day)),
            [Uuid::from_u128(4), Uuid::from_u128(3)]
        );
        assert!(waiting(&ops, None).is_empty());
        assert!(is_on(&ops[0], day) && !waits(&ops[0], day));
        assert!(!is_on(&ops[4], day));
    }

    #[test]
    fn the_day_stays_while_there_is_work_on_it() {
        let days = [d("2027-01-04"), d("2027-01-06")];
        let today = d("2027-01-06");
        assert_eq!(day_to_show(&days, Some(days[0]), today), Some(days[0]));
        assert_eq!(
            day_to_show(&days, Some(d("2027-01-05")), today),
            Some(today)
        );
        assert_eq!(day_to_show(&days, None, d("2027-01-01")), Some(days[0]));
        assert_eq!(day_to_show(&[], None, today), None);
    }
}
