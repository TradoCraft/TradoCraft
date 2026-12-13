use leptos::prelude::*;
use tradocraft_api_client::chatter::Inbox;
use tradocraft_api_client::todo::TodoCounts;
use tradocraft_api_client::{EnvironmentInfo, WorkerStatus};

use crate::api::{ConnectionMode, Me};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    Dark,
    Light,
}

impl ThemeMode {
    pub fn as_attr(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }

    pub fn toggle(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::Dark,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveSession {
    pub connection: ConnectionMode,
    pub me: Me,
}

/// Workspace tab metadata per ADR 0041 (Overview + open detail tabs).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceTab {
    pub id: String,
    pub title: String,
    pub route: String,
    pub subtitle: String,
}

#[derive(Clone, Copy)]
pub struct AppContext {
    pub session: RwSignal<Option<ActiveSession>>,
    /// True while a remembered session is being checked with the server after a page load. Pages
    /// that would send a signed-out user to sign in wait for this to turn false first.
    pub session_restoring: RwSignal<bool>,
    /// Bumped by every sign-in and sign-out, so a late answer to an older session check can tell
    /// that the user has acted since and must not override that.
    pub session_epoch: RwSignal<u64>,
    pub draft_connection: RwSignal<ConnectionMode>,
    pub theme: RwSignal<ThemeMode>,
    pub tabs: RwSignal<Vec<WorkspaceTab>>,
    pub active_tab: RwSignal<Option<String>>,
    pub environment: RwSignal<Option<EnvironmentInfo>>,
    pub worker_status: RwSignal<Option<WorkerStatus>>,
    pub inbox: RwSignal<Option<Inbox>>,
    pub inbox_nonce: RwSignal<u64>,
    pub todo_counts: RwSignal<Option<TodoCounts>>,
    pub todo_counts_nonce: RwSignal<u64>,
}

impl AppContext {
    pub fn new() -> Self {
        Self {
            session: RwSignal::new(None),
            session_restoring: RwSignal::new(crate::session_store::load().is_some()),
            session_epoch: RwSignal::new(0),
            draft_connection: RwSignal::new(ConnectionMode::default()),
            theme: RwSignal::new(ThemeMode::Dark),
            tabs: RwSignal::new(Vec::new()),
            active_tab: RwSignal::new(None),
            environment: RwSignal::new(None),
            worker_status: RwSignal::new(None),
            inbox: RwSignal::new(None),
            inbox_nonce: RwSignal::new(0),
            todo_counts: RwSignal::new(None),
            todo_counts_nonce: RwSignal::new(0),
        }
    }

    pub fn bump_inbox(&self) {
        self.inbox_nonce.try_update(|n| *n = n.wrapping_add(1));
    }

    pub fn bump_todo_counts(&self) {
        self.todo_counts_nonce
            .try_update(|n| *n = n.wrapping_add(1));
    }

    /// Inserts or refreshes a tab in `tabs` without changing `active_tab`.
    pub fn register_tab(&self, tab: WorkspaceTab) {
        self.tabs.update(|list| {
            if let Some(existing) = list.iter_mut().find(|t| t.id == tab.id) {
                existing.title = tab.title;
                existing.route = tab.route;
                existing.subtitle = tab.subtitle;
            } else {
                list.push(tab);
            }
        });
    }

    pub fn open_tab(&self, tab: WorkspaceTab) {
        let id = tab.id.clone();
        self.register_tab(tab);
        self.active_tab.set(Some(id));
    }

    pub fn close_tab(&self, id: &str) {
        let mut fallback: Option<String> = None;
        self.tabs.update(|list| {
            let removed_idx = list.iter().position(|t| t.id == id);
            list.retain(|t| t.id != id);
            if let Some(idx) = removed_idx
                && !list.is_empty()
            {
                let pick = idx.min(list.len() - 1);
                fallback = Some(list[pick].id.clone());
            }
        });
        if self.active_tab.get_untracked().as_deref() == Some(id) {
            self.active_tab.set(fallback);
        }
    }

    /// Makes `connection` the signed-in session and remembers it for the next page load.
    ///
    /// A live session is pinned to the company `/me` reported, so every later request names it and
    /// a deactivated membership is rejected rather than falling back to another company.
    pub fn start_session(&self, connection: ConnectionMode, me: Me) {
        let connection = match connection {
            ConnectionMode::Live(session) => ConnectionMode::Live(session.pinned_to(&me)),
            other => other,
        };
        if let ConnectionMode::Live(session) = &connection {
            crate::session_store::save(session);
        }
        self.draft_connection.set(connection.clone());
        self.session_epoch.update(|n| *n = n.wrapping_add(1));
        self.session.set(Some(ActiveSession { connection, me }));
    }

    pub fn sign_out(&self) {
        crate::session_store::clear();
        self.session_epoch.update(|n| *n = n.wrapping_add(1));
        self.session.set(None);
        self.tabs.set(Vec::new());
        self.active_tab.set(None);
        self.worker_status.set(None);
        self.inbox.set(None);
        self.todo_counts.set(None);
    }
}

impl Default for AppContext {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(target_arch = "wasm32")]
pub fn apply_theme_to_dom(mode: ThemeMode) {
    if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
        if let Some(root) = doc.document_element() {
            let _ = root.set_attribute("data-theme", mode.as_attr());
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn apply_theme_to_dom(_mode: ThemeMode) {}
