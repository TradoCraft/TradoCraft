//! Shared HTTP security headers applied across `apps/api`, `apps/portal-api`, and `apps/mcp`.

use std::path::Path;

use axum::http::header::{HeaderMap, HeaderName, HeaderValue};
use base64::Engine as _;
use sha2::{Digest, Sha256};

const WEB_UI_SCRIPT_SRC_BASE: &str = "'self' 'wasm-unsafe-eval'";
const WEB_UI_CSP_TAIL: &str = "style-src 'self' 'unsafe-inline'; \
    img-src 'self' data: blob:; \
    media-src 'self' blob:; \
    font-src 'self' data:; \
    connect-src 'self' blob: https: http://localhost:* http://127.0.0.1:*; \
    frame-ancestors 'none'; \
    base-uri 'self'; \
    form-action 'self'";

/// Base Content-Security-Policy for the built Leptos WebAssembly UI served under `/app/`.
pub const WEB_UI_CSP: &str = "default-src 'self'; \
    script-src 'self' 'wasm-unsafe-eval'; \
    style-src 'self' 'unsafe-inline'; \
    img-src 'self' data: blob:; \
    media-src 'self' blob:; \
    font-src 'self' data:; \
    connect-src 'self' blob: https: http://localhost:* http://127.0.0.1:*; \
    frame-ancestors 'none'; \
    base-uri 'self'; \
    form-action 'self'";

/// Builds the `/app/` Content-Security-Policy for a Trunk-generated `index.html`, adding exact
/// `'sha256-...'` hashes for any inline `<script>` bootstrap blocks so Trunk's module loader runs
/// without enabling `'unsafe-inline'`.
pub fn web_ui_csp_for_index_html(html: &str) -> String {
    let hashes = inline_script_sha256_sources(html);
    if hashes.is_empty() {
        return WEB_UI_CSP.to_string();
    }
    format!(
        "default-src 'self'; script-src {WEB_UI_SCRIPT_SRC_BASE} {}; {WEB_UI_CSP_TAIL}",
        hashes.join(" ")
    )
}

/// Reads `<dir>/index.html` and returns the precomputed `Content-Security-Policy` header value for
/// the mounted `/app/` web UI.
pub fn web_ui_csp_for_dir(dir: &Path) -> HeaderValue {
    let policy = std::fs::read_to_string(dir.join("index.html"))
        .map(|html| web_ui_csp_for_index_html(&html))
        .unwrap_or_else(|_| WEB_UI_CSP.to_string());
    HeaderValue::from_str(&policy).unwrap_or_else(|_| HeaderValue::from_static(WEB_UI_CSP))
}

fn inline_script_sha256_sources(html: &str) -> Vec<String> {
    let mut sources = Vec::new();
    let lower = html.to_ascii_lowercase();
    let mut pos = 0;
    while let Some(rel_start) = lower[pos..].find("<script") {
        let start = pos + rel_start;
        let after_tag_name = start + "<script".len();
        // Ensure we matched `<script>` or `<script ...>`, not `<scriptfoo>`.
        if let Some(next_byte) = html.as_bytes().get(after_tag_name)
            && !matches!(next_byte, b'>' | b'/' | b' ' | b'\t' | b'\n' | b'\r')
        {
            pos = after_tag_name;
            continue;
        }
        let Some(rel_open_end) = html[after_tag_name..].find('>') else {
            break;
        };
        let open_end = after_tag_name + rel_open_end;
        let attrs = &lower[after_tag_name..open_end];
        let body_start = open_end + 1;
        let Some(rel_close) = lower[body_start..].find("</script>") else {
            break;
        };
        let body_end = body_start + rel_close;
        pos = body_end + "</script>".len();

        let has_src = attrs
            .split_whitespace()
            .any(|tok| tok.starts_with("src=") || tok == "src" || tok.contains("src="));
        if has_src {
            continue;
        }
        let body = &html[body_start..body_end];
        if body.is_empty() {
            continue;
        }
        let normalized = body.replace("\r\n", "\n");
        let digest = Sha256::digest(normalized.as_bytes());
        let b64 = base64::engine::general_purpose::STANDARD.encode(digest);
        let source = format!("'sha256-{b64}'");
        if !sources.contains(&source) {
            sources.push(source);
        }
    }
    sources
}

/// Inserts baseline security headers without overwriting stricter handler-specific values
/// (such as the SVG sandbox `Content-Security-Policy` on image endpoints or the hashed `/app/`
/// policy attached by `mount_web_ui`).
pub fn apply_security_headers(headers: &mut HeaderMap, path: &str) {
    headers
        .entry(HeaderName::from_static("x-content-type-options"))
        .or_insert(HeaderValue::from_static("nosniff"));
    headers
        .entry(HeaderName::from_static("referrer-policy"))
        .or_insert(HeaderValue::from_static("no-referrer"));
    headers
        .entry(HeaderName::from_static("x-frame-options"))
        .or_insert(HeaderValue::from_static("DENY"));
    if path == "/app" || path.starts_with("/app/") {
        headers
            .entry(HeaderName::from_static("content-security-policy"))
            .or_insert(HeaderValue::from_static(WEB_UI_CSP));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_inline_module_script_and_skips_external_scripts() {
        let html = r#"<!DOCTYPE html>
<html>
  <head>
    <script src="/app/external.js"></script>
    <script type="module">import init from '/app/app.js'; init();</script>
  </head>
</html>"#;
        let csp = web_ui_csp_for_index_html(html);
        let expected_hash = base64::engine::general_purpose::STANDARD
            .encode(Sha256::digest(b"import init from '/app/app.js'; init();"));
        assert!(csp.contains(&format!("'sha256-{expected_hash}'")));
        assert!(csp.contains("'wasm-unsafe-eval'"));
        assert!(csp.contains("connect-src 'self' blob:"));
        assert!(!csp.contains("script-src 'self' 'unsafe-inline'"));
        for policy in [csp.as_str(), WEB_UI_CSP] {
            let script_src = policy
                .split(';')
                .find(|directive| directive.trim_start().starts_with("script-src"))
                .expect("script-src");
            assert!(!script_src.contains("https:"), "{script_src}");
            assert!(!script_src.contains("http:"), "{script_src}");
        }
    }
}
