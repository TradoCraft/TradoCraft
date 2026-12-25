use leptos::prelude::*;
use serde_json::{json, Value};
use tradocraft_api_client::reports::{ReportSchedule, ReportScheduleInput};
use uuid::Uuid;

use super::{ui, Field, FieldType};

#[component]
pub fn ReportSchedules() -> impl IntoView {
    view! {
        {ui::link("Reports", "/reports")}
        <h1 class="tc-page-title">"Report schedules"</h1>
        <Show when=|| ui::can("reports.schedule") fallback=|| view! {
            <p role="alert">"You do not have permission to manage report schedules."</p>
        }><Schedules /></Show>
    }
}

#[component]
fn Schedules() -> impl IntoView {
    let reload = RwSignal::new(0);
    let mutation = ui::Mutation::new(reload);
    let reports = ui::load(RwSignal::new(0), |api| {
        let can_read_reports = ui::can("reports.read");
        async move {
            if can_read_reports {
                api.list_reports().await
            } else {
                Ok(Vec::new())
            }
        }
    });
    let report_choices = Memo::new(move |_| {
        reports.with(|result| {
            result
                .as_ref()
                .and_then(|result| result.as_ref().ok())
                .into_iter()
                .flatten()
                .map(|report| (report.id.to_string(), report.name.clone()))
                .collect()
        })
    });
    let schedules = ui::load(
        reload,
        |api| async move { api.list_report_schedules().await },
    );
    view! {
        <ui::Status mutation=mutation />
        <Show when=move || reports.with(|result| result.as_ref().is_some_and(Result::is_err))>
            <p role="status">"Saved reports are unavailable."</p>
        </Show>
        {schedule_editor(report_choices.into(), None, mutation)}
        {ui::loaded(schedules, move |schedules| {
            ui::table(&["Schedule", "Source", "Cadence", "Next run (UTC)", "Last run", "Actions"],
                schedules.into_iter().map(|schedule| {
                    let id = schedule.id;
                    let edit = schedule_editor(report_choices.into(), Some(&schedule), mutation);
                    let send = view! { <TestSend id mutation /> };
                    let delete = ui::action(mutation, "Delete", Some("Delete this report schedule?"), move |api| async move {
                        api.delete_report_schedule(id).await
                    });
                    let source = schedule.report_name.or_else(|| schedule.helpdesk.map(|spec| format!("Helpdesk · {}", spec.table))).or_else(|| schedule.financial.map(|spec| format!("Financial · {}", spec.report))).unwrap_or_default();
                    let cadence = format!("{} · {} {}", schedule.frequency, schedule.send_time, schedule.time_zone);
                    vec![ui::text(schedule.name), ui::text(source), ui::text(cadence),
                        ui::text(if schedule.active { schedule.next_run_at.to_string() } else { "Paused".into() }),
                        ui::text(schedule.last_error.or(schedule.last_status).unwrap_or_else(|| "—".into())),
                        view! { <div class="tc-phase-actions">{edit}{send}{delete}</div> }.into_any(),
                    ]
                }).collect(), "No report schedules.")
        })}
    }
}

fn schedule_editor(
    report_choices: Signal<Vec<(String, String)>>,
    schedule: Option<&ReportSchedule>,
    mutation: ui::Mutation,
) -> AnyView {
    let id = schedule.map(|schedule| schedule.id);
    let mut initial = schedule.map(|schedule| json!(schedule)).unwrap_or_else(|| {
        json!({
            "source": if ui::can("reports.read") { "custom" } else { "helpdesk" },
            "frequency":"weekly", "weekday":1, "day_of_month":1,
            "format":"csv", "send_time":"07:00", "time_zone":"Europe/Brussels", "active":true,
        })
    });
    if initial["helpdesk"].is_null() {
        initial["helpdesk"] = json!({"table":"volume","period":"last_7_days","group":"day"});
    }
    if initial["financial"].is_null() {
        initial["financial"] = json!({"report":"profit_loss","period":"last_period"});
    }
    if initial["financial"]["compare"].is_null() {
        initial["financial"]["compare"] = json!("");
    }
    let saved = initial["financial"].clone();
    let mut sources = vec![("custom", "Saved report"), ("helpdesk", "Helpdesk")];
    if ui::can("accounting.read") || initial["source"] == "financial" {
        sources.push(("financial", "Financial report"));
    }
    let fields = vec![
        Field::text("name", "Name").required(),
        Field::select("source", "Source", sources).required(),
        Field::new(
            "report_id",
            "Saved report",
            FieldType::SelectLive(report_choices),
        ),
        Field::new(
            "helpdesk",
            "Helpdesk source",
            FieldType::Group(vec![
                Field::select(
                    "table",
                    "Table",
                    [
                        ("volume", "Volume"),
                        ("backlog_status", "Backlog by status"),
                        ("backlog_priority", "Backlog by priority"),
                        ("backlog_team", "Backlog by team"),
                        ("backlog_owner", "Backlog by owner"),
                        ("times", "Times"),
                        ("sla", "SLA"),
                        ("breaches_by_team", "SLA breaches by team"),
                        ("top_categories", "Top categories"),
                        ("top_tags", "Top tags"),
                        ("time_by_user", "Time by user"),
                    ],
                ),
                Field::select(
                    "period",
                    "Period",
                    [
                        ("yesterday", "Yesterday"),
                        ("last_7_days", "Last 7 days"),
                        ("last_week", "Last week"),
                        ("last_30_days", "Last 30 days"),
                        ("last_month", "Last month"),
                    ],
                ),
                Field::select("group", "Group by", [("day", "Day"), ("week", "Week")]),
                Field::text("category", "Category"),
                Field::text("team_id", "Team ID"),
                Field::text("owner_id", "Owner ID"),
            ]),
        ),
        Field::new(
            "financial",
            "Financial source",
            FieldType::Group(vec![
                Field::select(
                    "report",
                    "Report",
                    [
                        ("profit_loss", "Profit and loss"),
                        ("balance_sheet", "Balance sheet"),
                        ("cash_flow", "Cash flow"),
                        ("trial_balance", "Trial balance"),
                        ("vat", "VAT by grid"),
                        ("general_ledger", "General ledger"),
                        ("journals", "Journals"),
                        ("fixed_assets", "Depreciation table"),
                        ("budget", "Budget against actual"),
                    ],
                ),
                Field::select(
                    "period",
                    "Period",
                    [
                        ("last_period", "The last period that has ended"),
                        ("year_to_date", "The fiscal year up to that period"),
                        ("last_year", "The last fiscal year that has ended"),
                    ],
                ),
                Field::select(
                    "compare",
                    "Compare with",
                    [
                        ("previous_year", "The same periods last year"),
                        ("previous_period", "The periods before"),
                        ("periods", "A column per period"),
                    ],
                ),
                Field::text("layout_id", "Layout ID"),
                Field::text("dimension_id", "Analytic dimension ID"),
                Field::text("analytic_account_id", "Analytic account ID"),
                Field::new("lines_only", "Leave out the accounts", FieldType::Toggle),
            ]),
        ),
        Field::select(
            "frequency",
            "Frequency",
            [
                ("daily", "Daily"),
                ("weekly", "Weekly"),
                ("monthly", "Monthly"),
            ],
        )
        .required(),
        Field::new(
            "weekday",
            "Weekday (1 = Monday, 7 = Sunday)",
            FieldType::Integer,
        ),
        Field::new("day_of_month", "Day of month (1–28)", FieldType::Integer),
        Field::text("send_time", "Send time (HH:MM)"),
        Field::text("time_zone", "Time zone"),
        Field::select(
            "format",
            "Format",
            [
                ("csv", "CSV"),
                ("pdf", "PDF"),
                ("xlsx", "Excel (financial report only)"),
            ],
        )
        .required(),
        Field::new(
            "addresses",
            "Email addresses (comma separated)",
            FieldType::List,
        ),
        Field::new("user_ids", "Member IDs (comma separated)", FieldType::List),
        Field::new("active", "Active", FieldType::Toggle),
    ];
    ui::editor(
        if id.is_some() {
            "Edit schedule"
        } else {
            "New schedule"
        },
        fields,
        initial,
        mutation,
        move |mut input, open| {
            prepare_schedule(&mut input, &saved);
            mutation.run(
                move |api| async move {
                    let input: ReportScheduleInput = ui::decode(input)?;
                    match id {
                        Some(id) => api.update_report_schedule(id, &input).await,
                        None => api.create_report_schedule(&input).await,
                    }
                },
                move |_| {
                    open.set(false);
                    mutation.saved("Schedule saved.");
                    Ok(())
                },
            );
        },
    )
}

/// Leaves out what does not go with the choices. `saved` is the financial part the form was
/// opened with: its layout belongs to its report.
fn prepare_schedule(input: &mut Value, saved: &Value) {
    // Only the part of the chosen source is sent.
    for (source, part) in [
        ("custom", "report_id"),
        ("helpdesk", "helpdesk"),
        ("financial", "financial"),
    ] {
        if input["source"] != source {
            input[part] = Value::Null;
        }
    }
    if let Some(spec) = input["financial"].as_object_mut() {
        spec.retain(|_, value| value != "");
        // Missing when it was cleared; decoding the form then says so.
        let report = spec.get("report").cloned().unwrap_or_default();
        if report != saved["report"] && spec.get("layout_id") == Some(&saved["layout_id"]) {
            spec.remove("layout_id");
        }
        if report != "profit_loss" && report != "budget" {
            spec.remove("dimension_id");
            spec.remove("analytic_account_id");
        }
        if !["profit_loss", "balance_sheet", "cash_flow"]
            .iter()
            .any(|r| report == *r)
        {
            spec.remove("compare");
            spec.remove("layout_id");
            spec.remove("lines_only");
        }
    } else if input["format"] == "xlsx" {
        // Only a financial report can be an Excel file.
        input["format"] = json!("pdf");
    }
    if input["frequency"] != "weekly" {
        input["weekday"] = Value::Null;
    }
    if input["frequency"] != "monthly" {
        input["day_of_month"] = Value::Null;
    }
}

#[component]
fn TestSend(id: Uuid, mutation: ui::Mutation) -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <button type="button" class="tc-btn" disabled=move || mutation.pending.get()
            on:click=move |_| open.set(true)>"Test send"</button>
        <ui::DialogPanel title="Test send" open=Signal::derive(move || open.get())
            on_close=Callback::new(move |()| open.set(false))>
            <p>"Queue this report for the configured recipients?"</p>
            <div class="tc-phase-actions">
                <button type="button" class="tc-btn tc-btn-primary" disabled=move || mutation.pending.get()
                    on:click=move |_| {
                        open.set(false);
                        mutation.run(move |api| async move { api.send_report_schedule(id).await },
                            move |response| { mutation.saved(&format!("Queued {} email(s).", response.mails)); Ok(()) });
                    }>"Queue report"</button>
                <button type="button" class="tc-btn" on:click=move |_| open.set(false)>"Cancel"</button>
            </div>
        </ui::DialogPanel>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_part_of_the_chosen_source_is_sent() {
        let mut input = json!({
            "source": "financial", "report_id": "x", "helpdesk": {"table": "volume"},
            "financial": {"report": "vat", "period": "last_period", "compare": "", "layout_id": ""},
            "frequency": "daily", "weekday": 1, "day_of_month": 1,
        });
        prepare_schedule(&mut input, &json!({"report": "vat"}));
        assert_eq!(
            input,
            json!({
                "source": "financial", "report_id": null, "helpdesk": null,
                "financial": {"report": "vat", "period": "last_period"},
                "frequency": "daily", "weekday": null, "day_of_month": null,
            })
        );
    }

    #[test]
    fn choices_that_do_not_go_with_the_new_report_are_left_out() {
        let spec = json!({
            "report": "profit_loss", "period": "last_period", "compare": "previous_year",
            "layout_id": "l", "analytic_account_id": "a", "lines_only": true,
        });
        let sent = |report: &str| {
            let mut input = json!({ "source": "financial", "format": "xlsx", "financial": spec });
            input["financial"]["report"] = json!(report);
            prepare_schedule(&mut input, &spec);
            assert_eq!(input["format"], "xlsx");
            input["financial"].clone()
        };
        assert_eq!(sent("profit_loss"), spec);
        assert_eq!(
            sent("cash_flow"),
            json!({ "report": "cash_flow", "period": "last_period",
                    "compare": "previous_year", "lines_only": true })
        );
        assert_eq!(
            sent("vat"),
            json!({ "report": "vat", "period": "last_period" })
        );
    }

    #[test]
    fn another_source_is_not_sent_as_excel() {
        let mut input = json!({ "source": "helpdesk", "format": "xlsx",
                                "helpdesk": {"table": "volume"}, "financial": {"report": "vat"} });
        prepare_schedule(&mut input, &json!({"report": "vat"}));
        assert_eq!(input["format"], "pdf");
    }

    #[test]
    fn a_layout_typed_for_the_new_report_is_kept() {
        let saved = json!({"report": "profit_loss", "layout_id": "old"});
        let mut input = json!({ "source": "financial",
                                "financial": {"report": "balance_sheet", "layout_id": "new"} });
        prepare_schedule(&mut input, &saved);
        assert_eq!(input["financial"]["layout_id"], "new");
    }

    #[test]
    fn a_cleared_report_is_no_panic() {
        let mut input = json!({ "source": "financial", "financial": {"period": "last_period"} });
        prepare_schedule(&mut input, &json!({"report": "vat"}));
        assert_eq!(input["financial"], json!({"period": "last_period"}));
    }
}
