//! The lots and their quality (`/stock/lots`, ADR 0160): in quarantine or blocked, a lot stays in
//! stock but is not reserved, shipped or used.

use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::{use_navigate, use_query_map};
use leptos_router::location::Url;
use leptos_router::NavigateOptions;
use tradocraft_api_client::inventory::{Lot, PageLotsParams};

use super::lot::{status_badge, STATUSES};
use crate::components::inputs::format_decimal_clean;
use crate::components::shell::app_href;
use crate::pages::opt_trimmed;
use crate::pages::phase2 as ui;

const PATH: &str = "/stock/lots";
const LIMIT: i64 = 50;

/// What the list shows; kept in the address, also in that of a lot opened from it, so that coming
/// back shows the same.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Filter {
    q: String,
    status: String,
    /// Also the lots that are used up.
    all: bool,
}

impl Filter {
    pub(super) fn new(get: impl Fn(&str) -> Option<String>) -> Self {
        Self {
            q: get("q").unwrap_or_default(),
            status: get("status")
                .filter(|s| STATUSES.iter().any(|(status, _)| status == s))
                .unwrap_or_default(),
            all: get("all").is_some(),
        }
    }

    fn query(&self) -> Vec<(&'static str, String)> {
        [
            ("q", opt_trimmed(&self.q)),
            ("status", opt_trimmed(&self.status)),
            ("all", self.all.then(|| "1".to_owned())),
        ]
        .into_iter()
        .filter_map(|(key, value)| Some((key, value?)))
        .collect()
    }

    /// `path` with the filter behind it.
    pub(super) fn on(&self, path: &str) -> String {
        let query: Vec<_> = self
            .query()
            .iter()
            .map(|(key, value)| format!("{key}={}", Url::escape(value)))
            .collect();
        if query.is_empty() {
            return path.to_owned();
        }
        format!("{path}?{}", query.join("&"))
    }

    fn params(&self, offset: i64) -> PageLotsParams {
        PageLotsParams {
            in_stock: (!self.all).then_some(true),
            status: opt_trimmed(&self.status),
            q: opt_trimmed(&self.q),
            limit: Some(LIMIT),
            offset: Some(offset),
            ..Default::default()
        }
    }
}

#[component]
pub fn LotsPage() -> impl IntoView {
    let navigate = StoredValue::new_local(use_navigate());
    let filter =
        RwSignal::new(use_query_map().with_untracked(|query| Filter::new(|key| query.get(key))));
    let offset = RwSignal::new(0);
    let lots = ui::load(RwSignal::new(0), move |client| {
        let params = filter.with(|f| f.params(offset.get()));
        async move { client.page_lots(&params).await }
    });
    let change = move |f: &dyn Fn(&mut Filter)| {
        offset.set(0);
        filter.update(|filter| f(filter));
    };
    let remember = move || {
        navigate.with_value(|navigate| {
            navigate(
                &filter.with_untracked(|f| f.on(PATH)),
                NavigateOptions {
                    replace: true,
                    scroll: false,
                    ..Default::default()
                },
            );
        });
    };
    view! {
        <div class="tc-stack-md" data-target="lots-page">
            <div class="tc-page-header">
                <div>
                    {ui::link("← Inventory", "/stock")}
                    <h1 class="tc-page-title">"Lots"</h1>
                    <p class="tc-page-subtitle">"A lot in quarantine or blocked counts as stock, but it cannot be reserved, shipped or used."</p>
                </div>
                <div class="tc-header-actions tc-wrap">
                    <A href=app_href("/stock/lot-rules") attr:class="tc-btn" attr:data-target="lot-rules">
                        "Quarantine on arrival"
                    </A>
                </div>
            </div>
            <div class="tc-toolbar">
                <input type="search" class="tc-input tc-maxw-240" placeholder="Search lots..."
                    aria-label="Search lots" data-target="lots-search"
                    prop:value=move || filter.with(|f| f.q.clone())
                    on:input=move |ev| { let q = event_target_value(&ev); change(&|f| f.q.clone_from(&q)); }
                    on:change=move |_| remember() />
                <select class="tc-select tc-maxw-240" aria-label="Status" data-target="lots-status"
                    on:change=move |ev| { let s = event_target_value(&ev); change(&|f| f.status.clone_from(&s)); remember(); }>
                    <option value="" selected=move || filter.with(|f| f.status.is_empty())>"All statuses"</option>
                    {STATUSES.map(|(status, label)| view! {
                        <option value=status selected=move || filter.with(|f| f.status == status)>{label}</option>
                    }).collect_view()}
                </select>
                <label class="tc-checkbox-row tc-m-0">
                    <input type="checkbox" data-target="lots-in-stock"
                        prop:checked=move || filter.with(|f| !f.all)
                        on:change=move |ev| { let all = !event_target_checked(&ev); change(&|f| f.all = all); remember(); } />
                    <span>"Only in stock"</span>
                </label>
            </div>
            {ui::loaded(lots, move |page| view! {
                {ui::table(
                    &["Lot", "Product", "Expiry date", "On hand", "Status", "Reason"],
                    filter.with_untracked(|f| page.items.iter().map(|lot| row(lot, f)).collect()),
                    "No lots match.",
                )}
                {(page.total > LIMIT).then(|| ui::pager(offset, LIMIT, page.total))}
            }.into_any())}
        </div>
    }
}

fn row(lot: &Lot, filter: &Filter) -> Vec<AnyView> {
    vec![
        ui::link(&lot.lot_number, &filter.on(&format!("{PATH}/{}", lot.id))),
        ui::link(
            format!("{} · {}", lot.product_code, lot.product_name),
            &format!("/stock/products/{}", lot.product_id),
        ),
        ui::text(lot.expiry_date.map(|d| d.to_string()).unwrap_or_default()),
        ui::text(format!(
            "{} {}",
            format_decimal_clean(lot.on_hand),
            lot.unit
        )),
        status_badge(&lot.status),
        ui::text(&lot.status_reason),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_address_holds_the_filter() {
        assert!(Filter::default().query().is_empty());
        let filter = Filter {
            q: "5% L&1".into(),
            status: "blocked".into(),
            all: true,
        };
        let query = filter.query();
        let read = |key: &str| {
            let found = query.iter().find(|(k, _)| *k == key);
            found.map(|(_, value)| value.clone())
        };
        assert_eq!(Filter::new(read), filter);
        // A status there is not shows every lot.
        assert_eq!(
            Filter::new(|key| (key == "status").then(|| "gone".into())),
            Filter::default()
        );
    }

    #[test]
    fn only_lots_in_stock_show_at_first() {
        let params = Filter::default().params(50);
        assert_eq!((params.in_stock, params.offset), (Some(true), Some(50)));
        assert_eq!((params.status, params.q), (None, None));
        let all = Filter {
            all: true,
            ..Default::default()
        };
        assert_eq!(all.params(0).in_stock, None);
    }
}
