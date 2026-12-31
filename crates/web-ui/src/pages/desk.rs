//! What the warehouse screens with a scanner share: changes and scans are handled one at a time.

use std::collections::VecDeque;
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
