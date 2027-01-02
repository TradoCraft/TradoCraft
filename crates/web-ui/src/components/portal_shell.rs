//! Standalone Customer Portal shell and context, separate from the staff `AppShell`.

use crate::i18n::{trs, InterfaceLanguagePicker};
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use tradocraft_api_client::portal::PortalProfile;
use tradocraft_api_client::{Client, Session};

use crate::api::resolve_base_url;
use crate::components::shell::app_href;
use crate::state::AppContext;

/// Reads a key from `window.location.hash` (`#token=...&rating=...`).
pub(crate) fn fragment_param(name: &str) -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(hash) = web_sys::window().and_then(|w| w.location().hash().ok()) {
            let trimmed = hash.trim_start_matches('#');
            for part in trimmed.split('&') {
                if let Some((k, v)) = part.split_once('=') {
                    if k == name && !v.trim().is_empty() {
                        return Some(v.trim().to_string());
                    }
                }
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = name;
    None
}

/// Builds a portal [`Client`] using the given base URL and optional portal bearer token.
pub fn portal_api_client(base_url: &str, token: Option<&str>) -> Client {
    let resolved = resolve_base_url(base_url);
    match token {
        Some(t) if !t.trim().is_empty() => Client::from_session(Session::bearer(resolved, t)),
        _ => Client::from_session(Session::anonymous(resolved)),
    }
}

/// Shared portal session state across `/portal/*` routes.
#[derive(Clone, Copy)]
pub struct PortalContext {
    pub base_url: RwSignal<String>,
    pub token: RwSignal<Option<String>>,
    pub profile: RwSignal<Option<PortalProfile>>,
    pub session_gen: RwSignal<u64>,
}

impl PortalContext {
    pub fn new(initial_base_url: String) -> Self {
        Self {
            base_url: RwSignal::new(initial_base_url),
            token: RwSignal::new(None),
            profile: RwSignal::new(None),
            session_gen: RwSignal::new(0),
        }
    }

    pub fn client(&self) -> Client {
        portal_api_client(
            &self.base_url.get_untracked(),
            self.token.get_untracked().as_deref(),
        )
    }

    pub fn sign_out(&self) {
        let tok = self.token.get_untracked();
        let base = self.base_url.get_untracked();
        self.forget_session();
        if let Some(t) = tok {
            let client = portal_api_client(&base, Some(&t));
            spawn_local(async move {
                let _ = client.delete_portal_session().await;
            });
        }
    }

    /// Drops the session here without telling the server, for when the server already ended it.
    pub fn forget_session(&self) {
        self.session_gen.update(|g| *g = g.wrapping_add(1));
        self.token.set(None);
        self.profile.set(None);
    }
}

/// Standalone Customer Portal shell (no staff sidebar, inbox/todo/worker probes, or staff nav).
#[component]
pub fn PortalShell(children: Children) -> impl IntoView {
    let app_ctx = expect_context::<AppContext>();
    let initial_base = app_ctx.draft_connection.with_untracked(|c| match c {
        crate::api::ConnectionMode::Live(s) => s.base_url.clone(),
        crate::api::ConnectionMode::MockDemo => String::new(),
    });
    let portal = use_context::<PortalContext>().unwrap_or_else(|| {
        let p = PortalContext::new(initial_base);
        provide_context(p);
        p
    });

    view! {
        <div class="tc-portal-shell" data-target="portal-shell">
            <header class="tc-portal-header">
                <div class="tc-portal-header-start">
                    <strong data-target="portal-brand">{trs("portal_shell.tradocraft_customer_portal", "TradoCraft Customer Portal")}</strong>
                    <nav class="tc-portal-nav" aria-label=trs("portal_shell.portal_navigation", "Portal navigation") data-target="portal-nav">
                        <A href=app_href("/portal") attr:class="tc-btn tc-btn-sm tc-btn-ghost">{trs("portal_shell.orders_tickets", "Orders & Tickets")}</A>
                        <A href=app_href("/portal/repairs") attr:class="tc-btn tc-btn-sm tc-btn-ghost" attr:data-target="portal-nav-repairs">{trs("portal_shell.repairs", "Repairs")}</A>
                        <A href=app_href("/portal/help") attr:class="tc-btn tc-btn-sm tc-btn-ghost" attr:data-target="portal-nav-help">{trs("portal_shell.help_kb", "Help & KB")}</A>
                        <A href=app_href("/portal/profile") attr:class="tc-btn tc-btn-sm tc-btn-ghost" attr:data-target="portal-nav-profile">{trs("portal_shell.profile", "Profile")}</A>
                    </nav>
                </div>
                <div class="tc-portal-header-end">
                    {move || portal.profile.get().map(|p| view! {
                        <span class="tc-muted tc-fs-12" data-target="portal-user-label">
                            {format!("{} ({})", p.full_name, p.customer_name)}
                        </span>
                    })}
                    <InterfaceLanguagePicker />
                    <Show when=move || portal.token.with(Option::is_some)>
                        <button
                            type="button"
                            class="tc-btn tc-btn-sm"
                            data-target="portal-shell-signout"
                            on:click=move |_| portal.sign_out()
                        >
                            {trs("portal_shell.sign_out", "Sign out")}
                        </button>
                    </Show>
                </div>
            </header>
            <main class="tc-portal-main">
                {children()}
            </main>
        </div>
    }
}

/// Minimal unauthenticated public shell for `/csat/:token` and `/unsubscribe`.
#[component]
pub fn PublicShell(children: Children) -> impl IntoView {
    view! {
        <div class="tc-public-shell" data-target="public-shell">
            <header class="tc-portal-header">
                <strong>"TradoCraft"</strong>
            </header>
            <main class="tc-portal-main tc-portal-main-narrow">
                {children()}
            </main>
        </div>
    }
}
