use chrono::Days;
use leptos::prelude::*;
use serde_json::json;
use tradocraft_api_client::production::*;
use uuid::Uuid;

use super::phase2::{self as ui, Field, FieldType, Mutation, Status};
use super::planning::today_date;
use super::production::{order_link, production_nav};
use super::production_queue::{free_slots, DayQueue, Planned};
use crate::api::{ApiError, Client};
use crate::components::resource_board::{ResourceBoard, ResourceRow};

#[component]
pub fn ProductionCapacityPage() -> impl IntoView {
    view! {<CapacityBoard planning=false />}
}

#[component]
pub fn ProductionBoardPage() -> impl IntoView {
    view! {<CapacityBoard planning=true />}
}

#[component]
fn CapacityBoard(planning: bool) -> impl IntoView {
    let revision = RwSignal::new(0);
    let mutation = Mutation::new(revision);
    let from = RwSignal::new(today_date());
    let to = RwSignal::new(today_date() + Days::new(13));
    let division = RwSignal::new(None::<Uuid>);
    let divisions = ui::load(RwSignal::new(0), |client| async move {
        client.list_divisions().await
    });
    let centre_options = ui::load(RwSignal::new(0), |client| async move {
        client
            .list_work_centres(&ListWorkCentresParams {
                active: Some(true),
                division_id: None,
            })
            .await
    });
    let data = ui::load(revision, move |client| {
        let from = from.get();
        let to = to.get();
        let division_id = division.get();
        async move {
            if to < from {
                return Err(ApiError::InvalidConfig(
                    "The end date must be on or after the start date.".into(),
                ));
            }
            if planning {
                client
                    .production_planning_board(&ProductionPlanningBoardParams {
                        from,
                        to,
                        division_id,
                    })
                    .await
            } else {
                let result = client
                    .production_capacity(&ProductionCapacityParams {
                        from,
                        to,
                        division_id,
                    })
                    .await?;
                Ok(ProductionPlanningBoard {
                    from: result.from,
                    to: result.to,
                    centres: result.centres,
                    operations: vec![],
                })
            }
        }
    });
    // The work centre whose days are open, with its code and the period of the board.
    let queue = RwSignal::new(None::<(Uuid, String)>);
    view! {
        <div>
            <h1>{if planning {"Production planning board"} else {"Production capacity"}}</h1>
            {production_nav()}
            <div class="tc-phase-actions">
                <label class="tc-phase-field">"From"
                    <input class="tc-input" type="date" prop:value=move ||from.get().to_string() on:change=move |ev| {
                        if let Ok(date)=event_target_value(&ev).parse(){from.set(date);}
                    } />
                </label>
                <label class="tc-phase-field">"Through"
                    <input class="tc-input" type="date" prop:value=move ||to.get().to_string() on:change=move |ev| {
                        if let Ok(date)=event_target_value(&ev).parse(){to.set(date);}
                    } />
                </label>
                <label class="tc-phase-field">"Division"
                    <select class="tc-input" on:change=move |ev|division.set(event_target_value(&ev).parse().ok())>
                        <option value="">"All divisions"</option>
                        {move ||divisions.get().and_then(Result::ok).unwrap_or_default().into_iter().map(|d|view! {
                            <option value=d.id.to_string()>{d.name}</option>
                        }).collect_view()}
                    </select>
                </label>
            </div>
            <Status mutation=mutation />
            {move || queue.get().map(|(centre, code)| view! {
                <DayQueue centre code from=from.get_untracked() to=to.get_untracked()
                    on_close=Callback::new(move |changed| {
                        queue.set(None);
                        if changed {revision.update(|n| *n = n.wrapping_add(1));}
                    }) />
            })}
            {ui::loaded(data,move |board| {
                if board.centres.is_empty() {return ui::text("No work centres in this range.");}
                let dates=board.from.iter_days().take_while(|date|*date<=board.to).collect::<Vec<_>>();
                let choices=centre_options.get().and_then(Result::ok).unwrap_or_default();
                let columns=dates.iter().map(ToString::to_string).collect();
                let rows=board.centres.iter().map(|centre| {
                    let cells=dates.iter().map(|date| {
                        let day=centre.days.iter().find(|d|d.date==*date);
                        let capacity=day.map(|day|format!("{} / {} min{}",day.load_minutes,day.available_minutes,
                            if day.overloaded {" · Overloaded"} else {""})).unwrap_or_default();
                        let operations=board.operations.iter().filter(|op|op.work_centre_id==centre.id
                            &&op.planned_start<=*date&&op.planned_end>=*date).map(|op| {
                            if *date==op.planned_start.max(board.from) {
                                let edit=(!op.locked).then(||operation_actions(mutation,op,&choices));
                                let label=format!("{} · {}",op.order_number,op.name);
                                view! {<li>{order_link(op.production_order_id,label)}
                                    <div>{format!("{} · {} min{}",op.product_name,op.planned_minutes,if op.late {" · Late"}else{""})}</div>
                                    {edit}
                                </li>}.into_any()
                            } else {
                                view! {<li>{format!("{} · {} continues",op.order_number,op.name)}</li>}.into_any()
                            }
                        }).collect_view();
                        view! {<span class:tc-phase-overloaded=day.is_some_and(|d|d.overloaded)>{capacity}</span><ul>{operations}</ul>}.into_any()
                    }).collect();
                    ResourceRow {label:format!("{} · {} · {} / {} min",centre.code,centre.name,
                        centre.total_load_minutes,centre.total_available_minutes),
                        action:planning.then(|| {
                            let (id,code)=(centre.id,centre.code.clone());
                            view! {<div><button type="button" class="tc-btn tc-btn-sm"
                                on:click=move |_|queue.set(Some((id,code.clone())))>"Order of the work"</button></div>}.into_any()
                        }),cells}
                }).collect();
                let label=if planning {"Scheduled operations by work centre"} else {"Capacity and load by work centre"};
                // Planned to end before the first day shown, and still to be done.
                let late=board.operations.iter().filter(|op|op.late).map(|op| {
                    let centre=board.centres.iter().find(|c|c.id==op.work_centre_id).map(|c|c.code.clone()).unwrap_or_default();
                    vec![order_link(op.production_order_id,format!("{} · {}",op.order_number,op.name)),ui::text(&op.product_name),
                        ui::text(centre),ui::text(op.planned_start),ui::text(op.planned_end),ui::text(op.planned_minutes),
                        (!op.locked).then(||operation_actions(mutation,op,&choices)).into_any()]
                }).collect::<Vec<_>>();
                view! {
                    {(!late.is_empty()).then(||view! {
                        <section class="tc-phase-section"><h2>"Late"</h2>
                            {ui::table(&["Operation","Product","Work centre","Start","End","Minutes","Actions"],late,"")}
                        </section>
                    })}
                    <ResourceBoard label columns rows />
                }.into_any()
            })}
        </div>
    }
}

/// Moves the operation when nothing is in the way, or `force` says to do it all the same; else only
/// says what is in the way.
pub(super) async fn move_operation(
    client: &Client,
    production_id: Uuid,
    operation_id: Uuid,
    body: ProductionOperationUpdate,
    force: bool,
) -> Result<ProductionOperationMove, ApiError> {
    let preview = client
        .move_production_operation(
            production_id,
            operation_id,
            &MoveProductionOperationParams {
                dry_run: Some(true),
                force: Some(false),
            },
            &body,
        )
        .await?;
    if preview.conflicts.iter().any(|c| c.severity == "error") && !force {
        return Ok(preview);
    }
    client
        .move_production_operation(
            production_id,
            operation_id,
            &MoveProductionOperationParams {
                dry_run: Some(false),
                force: Some(force),
            },
            &body,
        )
        .await
}

pub(super) fn conflict_texts(conflicts: Vec<ProductionMoveConflict>) -> Vec<String> {
    conflicts
        .into_iter()
        .map(|c| {
            let kind = match c.kind.as_str() {
                "overload" => "Capacity exceeded",
                "before_predecessor" => "Starts before preceding operation ends",
                "after_successor" => "Ends after following operation starts",
                "later_than_ready" => "Finishes after the order is due",
                "on_closure" => "Work centre is closed",
                _ => &c.kind,
            };
            c.day
                .map_or_else(|| kind.to_owned(), |d| format!("{kind} ({d})"))
        })
        .collect()
}

/// What can be done with an operation that has not started.
fn operation_actions(
    mutation: Mutation,
    op: &ProductionBoardOperation,
    centres: &[WorkCentre],
) -> AnyView {
    view! {
        <div class="tc-phase-actions">
            {move_editor(mutation, op, centres)}
            {ui::can("production.write").then(|| free_slots(mutation, Planned::from(op)))}
        </div>
    }
    .into_any()
}

fn move_editor(
    mutation: Mutation,
    op: &ProductionBoardOperation,
    centres: &[WorkCentre],
) -> AnyView {
    let production_id = op.production_order_id;
    let op_id = op.id;
    ui::editor(
        "Move operation",
        vec![
            Field::select(
                "work_centre_id",
                "Work centre",
                centres
                    .iter()
                    .map(|c| (c.id, format!("{} · {}", c.code, c.name))),
            ),
            Field::new("planned_start", "Start", FieldType::Date).required(),
            Field::new("planned_end", "End", FieldType::Date).required(),
            Field::new(
                "force",
                "Apply despite scheduling conflicts",
                FieldType::Toggle,
            ),
        ],
        json!(op),
        mutation,
        move |value, open| {
            let body: ProductionOperationUpdate = match serde_json::from_value(value.clone()) {
                Ok(body) => body,
                Err(err) => {
                    mutation.message.set(Some(Err(err.to_string())));
                    return;
                }
            };
            let force = value["force"].as_bool() == Some(true);
            mutation.run(
                move |client| async move {
                    move_operation(&client, production_id, op_id, body, force).await
                },
                move |result| {
                    let conflicts = conflict_texts(result.conflicts);
                    if result.applied {
                        open.set(false);
                        let message = if conflicts.is_empty() {
                            "Operation moved.".into()
                        } else {
                            format!("Operation moved. {}", conflicts.join(". "))
                        };
                        mutation.saved(&message);
                        Ok(())
                    } else {
                        Err(format!(
                            "Review the scheduling conflicts. {}",
                            conflicts.join(". ")
                        ))
                    }
                },
            );
        },
    )
}
