//! What the warehouse screens with a scanner share: changes and scans are handled one at a time.

use std::collections::{HashMap, VecDeque};
use std::future::Future;

use leptos::prelude::*;
use leptos::task::spawn_local;
use rust_decimal::Decimal;
use tradocraft_api_client::picking::{ScanMatch, ScanResult};
use tradocraft_api_client::{ApiError, Client};
use uuid::Uuid;

use crate::api::ConnectionMode;
use crate::components::async_ops::{live_client, set_alive};
use crate::components::inputs::format_decimal_clean;
use crate::components::scan::ScanMessage;
use crate::pages::phase2 as ui;
use crate::state::AppContext;

/// Said about a scan that came in while something else had to be done first.
pub(super) const FINISH_FIRST: &str =
    "That scan was not used. Finish this step first, then scan again.";

#[derive(Clone, Copy)]
pub(super) struct Desk {
    connection: StoredValue<ConnectionMode>,
    waiting: StoredValue<VecDeque<String>>,
    pub busy: RwSignal<bool>,
    pub message: RwSignal<ScanMessage>,
}

impl Desk {
    pub fn new(connection: ConnectionMode) -> Self {
        Self {
            connection: StoredValue::new(connection),
            waiting: StoredValue::new(VecDeque::new()),
            busy: RwSignal::new(false),
            message: RwSignal::new(None),
        }
    }

    /// Sends a request; `None` once the page was left.
    pub async fn call<T, F, Fut>(self, request: F) -> Option<Result<T, ApiError>>
    where
        F: FnOnce(Client) -> Fut,
        Fut: Future<Output = Result<T, ApiError>>,
    {
        let client = match live_client(&self.connection.try_get_value()?) {
            Ok(client) => client,
            Err(err) => return Some(Err(err)),
        };
        let result = request(client).await;
        // Nobody looks at it any more.
        self.connection.try_get_value()?;
        Some(result)
    }

    /// Does `work`, and then the scans that came in meanwhile. Does nothing while other work runs.
    pub fn run<S, Fut>(self, work: impl Future<Output = ()> + 'static, scan: S)
    where
        S: Fn(String) -> Fut + 'static,
        Fut: Future<Output = ()> + 'static,
    {
        if self.busy.try_get_untracked() != Some(false) {
            return;
        }
        self.busy.set(true);
        spawn_local(async move {
            work.await;
            while let Some(code) = self.waiting.try_update_value(VecDeque::pop_front).flatten() {
                scan(code).await;
            }
            set_alive(self.busy, false);
        });
    }

    /// Handles a scan, after what is running now.
    pub fn scanned<S, Fut>(self, code: String, scan: S)
    where
        S: Fn(String) -> Fut + 'static,
        Fut: Future<Output = ()> + 'static,
    {
        self.waiting.update_value(|waiting| waiting.push_back(code));
        self.run(async {}, scan);
    }

    /// Forgets the scans that wait; true when there were any.
    pub fn drop_waiting(self) -> bool {
        self.waiting
            .try_update_value(|waiting| !std::mem::take(waiting).is_empty())
            .unwrap_or(false)
    }

    pub fn ok(self, text: impl Into<String>) {
        set_alive(self.message, Some(Ok(text.into())));
    }

    pub fn fail(self, text: impl Into<String>) {
        set_alive(self.message, Some(Err(text.into())));
    }
}

/// Who sent a step and for which company: the server, the person and the company. Signing in again
/// does not lose the step.
pub(super) type Sender = (String, Uuid, Uuid);

pub(super) fn sender(connection: &ConnectionMode) -> Option<Sender> {
    let server = match connection {
        ConnectionMode::Live(session) => session.base_url.clone(),
        ConnectionMode::MockDemo => String::new(),
    };
    expect_context::<AppContext>()
        .session
        .with_untracked(|s| s.as_ref().map(|s| (server, s.me.user_id, s.me.company.id)))
}

/// The steps that were sent without a clear answer yet, to be sent again exactly as they were.
/// There is one at a time per sender and record. They outlive the page: leaving it and coming back
/// does not make a new step of one that may be booked already.
pub(super) struct Unanswered<T: Send + Sync + 'static> {
    steps: RwSignal<HashMap<(Sender, Uuid), T>>,
    /// Counts the answers. What was read before the last one may miss that step.
    answers: RwSignal<u32>,
}

impl<T: Send + Sync + 'static> Clone for Unanswered<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: Send + Sync + 'static> Copy for Unanswered<T> {}

impl<T: Clone + PartialEq + Send + Sync + 'static> Unanswered<T> {
    /// Provided once, at the root of the application.
    pub fn provide() {
        provide_context(Self {
            steps: RwSignal::new(HashMap::new()),
            answers: RwSignal::new(0),
        });
    }

    pub fn get(self, key: &(Sender, Uuid)) -> Option<T> {
        self.steps.with(|all| all.get(key).cloned())
    }

    pub fn answers(self) -> u32 {
        self.answers.get()
    }

    /// Sends a step and remembers it until its answer is clear, also when the page is left
    /// meanwhile. `again`: it was sent before.
    pub async fn send<R>(
        self,
        key: (Sender, Uuid),
        step: T,
        again: bool,
        request: impl Future<Output = Result<R, ApiError>>,
    ) -> Result<R, ApiError> {
        self.steps.update(|all| {
            all.insert(key.clone(), step.clone());
        });
        let result = request.await;
        if result
            .as_ref()
            .map_or_else(|err| refused(err, again), |_| true)
        {
            self.steps.update(|all| {
                // Another page may have had the answer first, and sent a new step.
                if all.get(&key) == Some(&step) {
                    all.remove(&key);
                }
            });
            self.answers.update(|n| *n += 1);
        }
        result
    }
}

/// Whether the server did not book the step. `again`: it was sent before without a clear answer,
/// and being refused now for want of a permission says nothing about that first time.
fn refused(err: &ApiError, again: bool) -> bool {
    match err {
        ApiError::InvalidConfig(_) => !again,
        ApiError::Http { status, .. } => {
            *status < 500 && !matches!(status, 401 | 408 | 429) && !(again && *status == 403)
        }
        _ => false,
    }
}

/// The page, made anew for another sign-in.
pub(super) fn per_session<V: IntoView + 'static>(page: fn(ConnectionMode) -> V) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let connection = Memo::new(move |_| {
        ctx.session
            .with(|s| s.as_ref().map(|s| s.connection.clone()))
    });
    move || match connection.get() {
        Some(connection) => page(connection).into_any(),
        None => view! { <p>"Sign in to load this page."</p> }.into_any(),
    }
}

/// The page of the record in the address, made anew for another record or another sign-in.
pub(super) fn per_record<V: IntoView + 'static>(
    page: fn(Uuid, ConnectionMode) -> V,
) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let id = ui::record_id();
    let connection = Memo::new(move |_| {
        ctx.session
            .with(|s| s.as_ref().map(|s| s.connection.clone()))
    });
    move || match (id.get(), connection.get()) {
        (Some(id), Some(connection)) => page(id, connection).into_any(),
        (None, _) => {
            view! { <p class="tc-alert-error" role="alert">"This page does not exist."</p> }
                .into_any()
        }
        (_, None) => view! { <p>"Sign in to load this page."</p> }.into_any(),
    }
}

pub(super) fn amount(quantity: Decimal, unit: &str) -> String {
    format!("{} {unit}", format_decimal_clean(quantity))
}

/// The options of a `<select>`: what is stored and how it is called.
pub(super) fn options(
    choices: &'static [(&'static str, &'static str)],
    chosen: RwSignal<String>,
) -> impl IntoView {
    choices
        .iter()
        .map(|(value, label)| {
            view! { <option value=*value selected=move || chosen.with(|c| c == value)>{*label}</option> }
        })
        .collect_view()
}

/// How a stored value is called; the value itself when it is not known.
pub(super) fn label_of(choices: &[(&str, &str)], value: &str) -> String {
    choices
        .iter()
        .find(|(v, _)| *v == value)
        .map_or(value, |(_, label)| label)
        .to_owned()
}

pub(super) fn is_goods(m: &ScanMatch) -> bool {
    matches!(m.kind.as_str(), "product" | "lot" | "serial_unit")
}

/// Why a code that is no goods of this screen is refused.
pub(super) fn not_for_here(result: &ScanResult) -> String {
    if result.matches.is_empty() {
        result
            .problem
            .clone()
            .unwrap_or_else(|| format!("Nothing found for {}.", result.code))
    } else {
        format!("{} does not belong here.", result.code)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_clear_refusal_lets_go_of_a_step() {
        let http = |status| ApiError::Http {
            status,
            body: None,
            raw_body: String::new(),
        };
        for status in [400, 403, 404, 409, 422] {
            assert!(refused(&http(status), false), "{status}");
        }
        for status in [401, 408, 429, 500, 502, 504] {
            assert!(!refused(&http(status), false), "{status}");
        }
        assert!(!refused(&http(403), true));
        assert!(refused(&http(422), true));
        let lost = ApiError::Decode {
            message: String::new(),
            body: String::new(),
        };
        assert!(!refused(&lost, false));
    }
}
