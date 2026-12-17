//! Keeps the signed-in session across page loads of one browser tab, so a reload does not sign out.
//!
//! Security: the credential (dev e-mail or bearer token) is stored in the tab's `sessionStorage`,
//! not `localStorage`: tabs and windows opened separately do not see it, and it does not outlive the
//! browser session. It is not guaranteed gone when the tab closes: browsers bring `sessionStorage`
//! back when they reopen a closed tab or restore the last session, and a tab opened from this one
//! (with an opener) starts with a copy. Only signing out, or the server rejecting the credential,
//! removes it. A tab opened separately or a link opened from another application (for example a
//! 3CX call pop) starts signed out; the call page sends the user to sign-in and back. Scripts on the origin can still read it, which the CSP limits to the web
//! UI's own scripts. Mock-demo sessions are never stored, and [`clear`] runs on sign-out and
//! whenever the server rejects the stored credential. Earlier versions kept the session in
//! `localStorage` under the same key; [`load`] and [`clear`] delete that copy.

use tradocraft_api_client::Session;

#[cfg(target_arch = "wasm32")]
const KEY: &str = "tradocraft.session.v1";

/// JSON for `session`, or `None` when there is nothing worth keeping (no credential).
pub fn encode(session: &Session) -> Option<String> {
    session.auth.as_ref()?;
    serde_json::to_string(session).ok()
}

/// The session in `raw`, or `None` when it is not valid or holds no credential.
pub fn decode(raw: &str) -> Option<Session> {
    let session: Session = serde_json::from_str(raw).ok()?;
    session.auth.as_ref()?;
    Some(session)
}

#[cfg(target_arch = "wasm32")]
fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.session_storage().ok().flatten()
}

/// Deletes the session earlier versions kept in `localStorage`, so no token stays there.
#[cfg(target_arch = "wasm32")]
fn forget_legacy() {
    if let Some(local) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = local.remove_item(KEY);
    }
}

/// Remembers `session` for the next page load.
#[cfg(target_arch = "wasm32")]
pub fn save(session: &Session) {
    match (storage(), encode(session)) {
        (Some(storage), Some(json)) => {
            let _ = storage.set_item(KEY, &json);
        }
        _ => clear(),
    }
}

/// The remembered session, if any.
#[cfg(target_arch = "wasm32")]
pub fn load() -> Option<Session> {
    forget_legacy();
    decode(&storage()?.get_item(KEY).ok()??)
}

/// Forgets the remembered session.
#[cfg(target_arch = "wasm32")]
pub fn clear() {
    forget_legacy();
    if let Some(storage) = storage() {
        let _ = storage.remove_item(KEY);
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn save(_session: &Session) {}

#[cfg(not(target_arch = "wasm32"))]
pub fn load() -> Option<Session> {
    None
}

#[cfg(not(target_arch = "wasm32"))]
pub fn clear() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_credentialed_session_round_trips() {
        let s = Session::bearer("https://tc.example", "tok123");
        let raw = encode(&s).expect("encodes");
        assert_eq!(decode(&raw), Some(s));
    }

    #[test]
    fn a_session_without_a_credential_is_not_kept() {
        let s = Session::anonymous("https://tc.example");
        assert_eq!(encode(&s), None);
        assert_eq!(decode(r#"{"base_url":"https://tc.example"}"#), None);
    }

    #[test]
    fn garbage_is_ignored() {
        assert_eq!(decode("not json"), None);
        assert_eq!(decode(""), None);
    }
}
