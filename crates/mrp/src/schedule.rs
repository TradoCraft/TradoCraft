//! Automatic planning runs (ADR 0108): when the worker plans the requirements of a company, and the
//! worker pass that does it. Such a run is a net change: the first of a day plans everything again,
//! a later one only what changed since.

use std::collections::BTreeSet;

use axum::extract::State;
use axum::Json;
use chrono::{
    DateTime, Datelike, Days, Duration, LocalResult, NaiveDate, NaiveTime, TimeZone, Utc,
};
use chrono_tz::Tz;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection, PgPool};
use tradocraft_core::time_zone::company_zone;
use tradocraft_core::{audit, new_id, AppError, AppResult, AppState, CurrentUser, Permission};
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::routes::check_readable;
use crate::run::{check_horizon, run_automatic, RunOutcome, DEFAULT_HORIZON_DAYS};

type ErrorBody = tradocraft_core::error::ErrorBody;

/// Runs a day at most.
const MAX_TIMES: usize = 24;
/// How often a worker says that it is still at a run.
const RENEW: std::time::Duration = std::time::Duration::from_secs(60);
/// A run whose worker has not said so for this long was cut off: it is done again.
const ABANDONED_MINUTES: i32 = 10;
/// Companies planned in one pass at most; the others are due in the next pass.
const BATCH: usize = 20;

/// When the worker plans the requirements by itself.
#[derive(Debug, Serialize, ToSchema)]
pub struct MrpSchedule {
    pub active: bool,
    /// The days it runs: 1 = Monday to 7 = Sunday.
    pub weekdays: Vec<i16>,
    /// The times of a day it runs (`HH:MM`), on the clock of the company.
    pub times: Vec<String>,
    /// How many days ahead it plans.
    pub horizon_days: i32,
    /// The time zone of the company.
    pub time_zone: String,
    pub next_run_at: Option<DateTime<Utc>>,
    /// When the worker last planned, also when that failed.
    pub last_run_at: Option<DateTime<Utc>>,
    /// Why the last automatic run failed; none when it went well.
    pub last_error: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct MrpScheduleInput {
    pub active: bool,
    /// 1 = Monday to 7 = Sunday; at least one.
    pub weekdays: Vec<i16>,
    /// `HH:MM`, 1 to 24 of them.
    pub times: Vec<String>,
    /// 1 to 730.
    pub horizon_days: i32,
}

#[derive(FromRow)]
struct ScheduleRow {
    active: bool,
    weekdays: Vec<i16>,
    times: Vec<NaiveTime>,
    horizon_days: i32,
    next_run_at: Option<DateTime<Utc>>,
    last_run_at: Option<DateTime<Utc>>,
    last_error: Option<String>,
}

impl ScheduleRow {
    /// The next run from now, when it is switched on.
    fn next(&self, tz: Tz) -> Option<DateTime<Utc>> {
        self.active
            .then(|| next_run(&self.weekdays, &self.times, tz, Utc::now()))
            .flatten()
    }
}

async fn load(
    conn: &mut PgConnection,
    company: Uuid,
    for_update: bool,
) -> AppResult<Option<ScheduleRow>> {
    let sql = if for_update {
        "SELECT active, weekdays, times, horizon_days, next_run_at, last_run_at, last_error
         FROM mrp.schedules WHERE company_id = $1 FOR UPDATE"
    } else {
        "SELECT active, weekdays, times, horizon_days, next_run_at, last_run_at, last_error
         FROM mrp.schedules WHERE company_id = $1"
    };
    Ok(sqlx::query_as(sql)
        .bind(company)
        .fetch_optional(conn)
        .await?)
}

pub(crate) async fn zone(conn: &mut PgConnection, company: Uuid) -> AppResult<Tz> {
    // The settings only take names that exist.
    Ok(company_zone(conn, company)
        .await?
        .parse()
        .unwrap_or(chrono_tz::Europe::Brussels))
}

/// The time on the clock as an instant. A time the clock skips in spring is read as an hour later;
/// of two in autumn the first is used.
fn instant(tz: Tz, day: NaiveDate, time: NaiveTime) -> Option<DateTime<Utc>> {
    let naive = day.and_time(time);
    let local = match tz.from_local_datetime(&naive) {
        LocalResult::Single(t) | LocalResult::Ambiguous(t, _) => Some(t),
        LocalResult::None => tz
            .from_local_datetime(&(naive + Duration::hours(1)))
            .earliest(),
    };
    local.map(|t| t.with_timezone(&Utc))
}

/// The first run after `after`. Computed from now and not from the run before, so that a worker
/// that was away plans once when it is back, not once for every run it missed.
fn next_run(
    weekdays: &[i16],
    times: &[NaiveTime],
    tz: Tz,
    after: DateTime<Utc>,
) -> Option<DateTime<Utc>> {
    let first = after.with_timezone(&tz).date_naive();
    (0..=8)
        .filter_map(|n| first.checked_add_days(Days::new(n)))
        .filter(|d| weekdays.contains(&(d.weekday().number_from_monday() as i16)))
        .find_map(|d| {
            times
                .iter()
                .filter_map(|t| instant(tz, d, *t))
                .filter(|at| *at > after)
                .min()
        })
}

async fn view(conn: &mut PgConnection, company: Uuid) -> AppResult<MrpSchedule> {
    let time_zone = company_zone(&mut *conn, company).await?;
    Ok(match load(conn, company, false).await? {
        Some(s) => MrpSchedule {
            active: s.active,
            weekdays: s.weekdays,
            times: s
                .times
                .iter()
                .map(|t| t.format("%H:%M").to_string())
                .collect(),
            horizon_days: s.horizon_days,
            time_zone,
            next_run_at: s.next_run_at,
            last_run_at: s.last_run_at,
            last_error: s.last_error,
        },
        // Nothing set up yet: what the form starts with.
        None => MrpSchedule {
            active: false,
            weekdays: vec![1, 2, 3, 4, 5],
            times: vec!["05:00".into()],
            horizon_days: DEFAULT_HORIZON_DAYS,
            time_zone,
            next_run_at: None,
            last_run_at: None,
            last_error: None,
        },
    })
}

/// When the worker plans the requirements by itself, and how the last time went.
#[utoipa::path(get, path = "/mrp/schedule", tag = "mrp",
    responses((status = 200, body = MrpSchedule), (status = 403, body = ErrorBody)))]
async fn get_mrp_schedule(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<MrpSchedule>> {
    check_readable(&user)?;
    let mut conn = state.db.acquire().await?;
    Ok(Json(view(&mut conn, user.company_id).await?))
}

/// Sets when the worker plans the requirements by itself, or switches that off.
#[utoipa::path(put, path = "/mrp/schedule", tag = "mrp", request_body = MrpScheduleInput,
    responses((status = 200, body = MrpSchedule), (status = 403, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn set_mrp_schedule(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<MrpScheduleInput>,
) -> AppResult<Json<MrpSchedule>> {
    user.require(Permission::ProductionWrite)?;
    check_horizon(input.horizon_days)?;
    let weekdays: Vec<i16> = BTreeSet::from_iter(input.weekdays).into_iter().collect();
    if weekdays.is_empty() || weekdays.iter().any(|d| !(1..=7).contains(d)) {
        return Err(AppError::Validation(
            "choose at least one day of the week, 1 (Monday) to 7 (Sunday)".into(),
        ));
    }
    let times: Vec<NaiveTime> = input
        .times
        .iter()
        .map(|t| NaiveTime::parse_from_str(t, "%H:%M"))
        .collect::<Result<BTreeSet<_>, _>>()
        .map_err(|_| AppError::Validation("a time must be HH:MM".into()))?
        .into_iter()
        .collect();
    if !(1..=MAX_TIMES).contains(&times.len()) {
        return Err(AppError::Validation(format!(
            "choose 1 to {MAX_TIMES} times of the day"
        )));
    }

    let mut tx = state.db.begin().await?;
    let tz = zone(&mut tx, user.company_id).await?;
    let next = input
        .active
        .then(|| next_run(&weekdays, &times, tz, Utc::now()))
        .flatten();
    sqlx::query(
        "INSERT INTO mrp.schedules (company_id, active, weekdays, times, horizon_days, next_run_at, updated_by, time_zone)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         ON CONFLICT (company_id) DO UPDATE
            SET active = EXCLUDED.active, weekdays = EXCLUDED.weekdays, times = EXCLUDED.times,
                horizon_days = EXCLUDED.horizon_days, next_run_at = EXCLUDED.next_run_at,
                updated_by = EXCLUDED.updated_by, time_zone = EXCLUDED.time_zone, updated_at = now()",
    )
    .bind(user.company_id)
    .bind(input.active)
    .bind(&weekdays)
    .bind(&times)
    .bind(input.horizon_days)
    .bind(next)
    .bind(user.user_id)
    .bind(tz.name())
    .execute(&mut *tx)
    .await?;
    let out = view(&mut tx, user.company_id).await?;
    audit::record(
        &mut tx,
        &user,
        "mrp_schedule",
        user.company_id,
        "updated",
        serde_json::json!({
            "active": out.active, "weekdays": out.weekdays, "times": out.times,
            "horizon_days": out.horizon_days,
        }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(out))
}

/// Works out the next run again for the companies that moved to another time zone since. A run that
/// is due already is left: it is made now.
async fn follow_time_zones(db: &PgPool) -> AppResult<()> {
    let moved: Vec<Uuid> = sqlx::query_scalar(
        "SELECT s.company_id FROM mrp.schedules s JOIN core.companies c ON c.id = s.company_id
         WHERE s.active AND s.next_run_at > now() AND s.time_zone <> c.time_zone",
    )
    .fetch_all(db)
    .await?;
    for company in moved {
        let mut tx = db.begin().await?;
        let Some(s) = load(&mut tx, company, true).await? else {
            continue;
        };
        if s.next_run_at.is_none_or(|at| at <= Utc::now()) {
            continue;
        }
        let tz = zone(&mut tx, company).await?;
        sqlx::query(
            "UPDATE mrp.schedules SET next_run_at = $2, time_zone = $3 WHERE company_id = $1",
        )
        .bind(company)
        .bind(s.next(tz))
        .bind(tz.name())
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
    }
    Ok(())
}

/// Plans the companies whose time has come. Called by the worker at every pass; returns how many
/// were planned. A run that fails is noted for the planners and tried again at its next time.
pub async fn run_due(db: &PgPool) -> AppResult<usize> {
    follow_time_zones(db).await?;
    let mut planned = 0;
    for _ in 0..BATCH {
        // Claimed, so that two workers do not make the same run.
        let claim = new_id();
        let due: Option<(Uuid, i32)> = sqlx::query_as(
            "UPDATE mrp.schedules SET claim = $1, claimed_at = now()
             WHERE company_id = (
                SELECT s.company_id FROM mrp.schedules s JOIN core.companies c ON c.id = s.company_id
                WHERE s.active AND s.next_run_at <= now()
                  AND (s.claimed_at IS NULL OR s.claimed_at < now() - make_interval(mins => $2))
                  AND NOT ('production' = ANY (c.disabled_modules))
                ORDER BY s.next_run_at LIMIT 1 FOR UPDATE OF s SKIP LOCKED)
             RETURNING company_id, horizon_days",
        )
        .bind(claim)
        .bind(ABANDONED_MINUTES)
        .fetch_optional(db)
        .await?;
        let Some((company, horizon_days)) = due else {
            break;
        };
        let error = match run_claimed(db, company, horizon_days, claim).await {
            Ok(run) => {
                tracing::info!(%company, number = %run.number, proposals = run.proposals, "requirements planned");
                planned += 1;
                None
            }
            Err(e) => {
                tracing::error!(%company, error = ?e, "planning the requirements failed");
                Some(match e {
                    // What the planner can solve, such as a product that cannot be scheduled.
                    AppError::Validation(m) | AppError::Conflict(m) => m,
                    _ => "the planning could not be made".into(),
                })
            }
        };
        finish(db, company, claim, error).await?;
    }
    Ok(planned)
}

/// Makes the run and keeps its claim alive meanwhile: it can wait long for a run by hand.
async fn run_claimed(
    db: &PgPool,
    company: Uuid,
    horizon_days: i32,
    claim: Uuid,
) -> AppResult<RunOutcome> {
    let run = run_automatic(db, company, horizon_days, claim);
    tokio::pin!(run);
    loop {
        tokio::select! {
            result = &mut run => return result,
            _ = tokio::time::sleep(RENEW) => {
                let renewed = sqlx::query(
                    "UPDATE mrp.schedules SET claimed_at = now() WHERE company_id = $1 AND claim = $2",
                )
                .bind(company)
                .bind(claim)
                .execute(db)
                .await;
                if let Err(e) = renewed {
                    // The next one is in a minute; the claim lasts longer than that.
                    tracing::warn!(%company, error = ?e, "renewing the claim on a planning run failed");
                }
            }
        }
    }
}

/// Whether the claim still stands; if so, nobody can take it until the transaction ends.
pub(crate) async fn hold_claim(
    conn: &mut PgConnection,
    company: Uuid,
    claim: Uuid,
) -> AppResult<bool> {
    let held: Option<Uuid> = sqlx::query_scalar(
        "SELECT company_id FROM mrp.schedules WHERE company_id = $1 AND claim = $2 FOR SHARE",
    )
    .bind(company)
    .bind(claim)
    .fetch_optional(conn)
    .await?;
    Ok(held.is_some())
}

/// Notes how the run went and when the next one is, by the schedule as it is now: it may have been
/// changed meanwhile. Does nothing when another worker took the run over: that one notes it.
async fn finish(db: &PgPool, company: Uuid, claim: Uuid, error: Option<String>) -> AppResult<()> {
    let mut tx = db.begin().await?;
    let Some(s) = load(&mut tx, company, true).await? else {
        return Ok(());
    };
    let tz = zone(&mut tx, company).await?;
    sqlx::query(
        "UPDATE mrp.schedules SET claim = NULL, claimed_at = NULL, last_run_at = now(), last_error = $3,
                next_run_at = $4, time_zone = $5
         WHERE company_id = $1 AND claim = $2",
    )
    .bind(company)
    .bind(claim)
    .bind(error)
    .bind(s.next(tz))
    .bind(tz.name())
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(())
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(get_mrp_schedule, set_mrp_schedule))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(s: &str) -> DateTime<Utc> {
        s.parse().unwrap()
    }
    fn times(t: &[&str]) -> Vec<NaiveTime> {
        t.iter()
            .map(|t| NaiveTime::parse_from_str(t, "%H:%M").unwrap())
            .collect()
    }
    const WEEK: [i16; 5] = [1, 2, 3, 4, 5];
    const TZ: Tz = chrono_tz::Europe::Brussels;

    #[test]
    fn the_next_run_is_the_first_time_of_a_chosen_day() {
        let t = times(&["05:00", "12:30"]);
        // Tuesday 5 January 2027; Brussels is an hour ahead.
        let next = |after| next_run(&WEEK, &t, TZ, at(after)).unwrap();
        assert_eq!(next("2027-01-05T03:00:00Z"), at("2027-01-05T04:00:00Z"));
        assert_eq!(next("2027-01-05T04:00:00Z"), at("2027-01-05T11:30:00Z"));
        assert_eq!(next("2027-01-05T11:30:00Z"), at("2027-01-06T04:00:00Z"));
        // Friday afternoon: Monday.
        assert_eq!(next("2027-01-08T15:00:00Z"), at("2027-01-11T04:00:00Z"));
        // Once a week, just after this week's run.
        assert_eq!(
            next_run(&[2], &times(&["05:00"]), TZ, at("2027-01-05T04:00:00Z")),
            Some(at("2027-01-12T04:00:00Z"))
        );
    }

    #[test]
    fn a_time_the_clock_skips_or_has_twice_runs_once() {
        let t = times(&["02:30"]);
        // The clock goes from 02:00 to 03:00 on Sunday 28 March 2027.
        let spring = next_run(&[7], &t, TZ, at("2027-03-27T12:00:00Z")).unwrap();
        assert_eq!(spring, at("2027-03-28T01:30:00Z"));
        // And from 03:00 back to 02:00 on Sunday 31 October 2027.
        let autumn = next_run(&[7], &t, TZ, at("2027-10-30T12:00:00Z")).unwrap();
        assert_eq!(autumn, at("2027-10-31T00:30:00Z"));
        assert_eq!(
            next_run(&[7], &t, TZ, autumn),
            Some(at("2027-11-07T01:30:00Z"))
        );
    }
}
