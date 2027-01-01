//! The search and the status of a list, kept in the address of the list and of what is opened from
//! it, so that the way back shows the list as it was.

use leptos::prelude::*;
use leptos_router::hooks::{use_navigate, use_query_map};
use leptos_router::NavigateOptions;

use super::with_query;
use crate::pages::opt_trimmed;

/// The statuses a list can show, and how they are called; `all` is every status. The first is what
/// the list shows at first.
pub(super) type Statuses = &'static [(&'static str, &'static str)];

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Filter {
    pub q: String,
    status: &'static str,
    statuses: Statuses,
}

impl Filter {
    fn new(statuses: Statuses, get: impl Fn(&str) -> Option<String>) -> Self {
        let mut filter = Self {
            q: get("q").unwrap_or_default(),
            status: "",
            statuses,
        };
        filter.set_status(&get("status").unwrap_or_default());
        filter
    }

    /// The filter in the address; tracks it.
    pub fn in_address(statuses: Statuses) -> Self {
        use_query_map().with(|query| Self::new(statuses, |key| query.get(key)))
    }

    /// A status there is not is as none.
    fn set_status(&mut self, status: &str) {
        let known = self.statuses.iter().find(|(known, _)| *known == status);
        self.status = known.unwrap_or(&self.statuses[0]).0;
    }

    pub fn query(&self) -> Vec<(&'static str, String)> {
        let status = (self.status != self.statuses[0].0).then(|| self.status.to_owned());
        [("q", opt_trimmed(&self.q)), ("status", status)]
            .into_iter()
            .filter_map(|(key, value)| Some((key, value?)))
            .collect()
    }

    /// The status to ask the server for.
    pub fn status(&self) -> Option<String> {
        (self.status != "all").then(|| self.status.to_owned())
    }
}

/// The fields of the filter. `path` is the address of the list, `target` the start of its test
/// targets.
#[component]
pub(super) fn FilterBar(
    filter: RwSignal<Filter>,
    offset: RwSignal<i64>,
    path: &'static str,
    target: &'static str,
    search: &'static str,
) -> impl IntoView {
    let navigate = StoredValue::new_local(use_navigate());
    let remember = move || {
        let address = filter.with_untracked(|f| with_query(path, &f.query()));
        let options = NavigateOptions {
            replace: true,
            scroll: false,
            ..Default::default()
        };
        navigate.with_value(|navigate| navigate(&address, options));
    };
    view! {
        <div class="tc-toolbar">
            <input type="search" class="tc-input tc-maxw-240" placeholder=search
                aria-label=search.trim_end_matches('.') data-target=format!("{target}-search")
                prop:value=move || filter.with(|f| f.q.clone())
                on:input=move |ev| { offset.set(0); filter.update(|f| f.q = event_target_value(&ev)); }
                on:change=move |_| remember() />
            <select class="tc-select tc-maxw-240" aria-label="Status" data-target=format!("{target}-status")
                on:change=move |ev| {
                    offset.set(0);
                    filter.update(|f| f.set_status(&event_target_value(&ev)));
                    remember();
                }>
                {filter.with_untracked(|f| f.statuses).iter().map(|(status, label)| view! {
                    <option value=*status selected=move || filter.with(|f| f.status == *status)>{*label}</option>
                }).collect_view()}
            </select>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STATUSES: Statuses = &[("open", "Open"), ("closed", "Closed"), ("all", "All")];

    #[test]
    fn the_first_status_is_what_it_shows_at_first() {
        let filter = Filter::new(STATUSES, |_| None);
        assert!(filter.query().is_empty());
        assert_eq!(filter.status().as_deref(), Some("open"));
        let gone = Filter::new(STATUSES, |key| (key == "status").then(|| "gone".to_owned()));
        assert_eq!(gone, filter);
    }

    #[test]
    fn the_address_holds_the_filter() {
        for (status, _) in STATUSES {
            let mut filter = Filter::new(STATUSES, |_| Some("L 1".into()));
            filter.set_status(status);
            let query = filter.query();
            let read = |key: &str| {
                let found = query.iter().find(|(k, _)| *k == key);
                found.map(|(_, value)| value.clone())
            };
            assert_eq!(Filter::new(STATUSES, read), filter);
            assert_eq!(filter.status().is_none(), *status == "all");
        }
    }
}
