//! In `view!`, a bare `>` in an attribute ends the tag: `disabled=move || busy.get() > 0` compiles,
//! disables the button for good and shows the rest as text. Such a comparison needs braces.
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

/// Whether an attribute on this line has a closure with a `>` or `>=` outside brackets.
fn bare_comparison(line: &str) -> bool {
    line.match_indices("=move |").any(|(at, _)| {
        let value = &line.as_bytes()[at + 1..];
        let mut depth = 0;
        let mut quoted = false;
        for (i, c) in value.iter().enumerate() {
            match c {
                b'"' if value[i - 1] != b'\\' => quoted = !quoted,
                _ if quoted => {}
                b'(' | b'{' | b'[' => depth += 1,
                b')' | b'}' | b']' => depth -= 1,
                // Without a space before it, it is the end of the tag or an arrow.
                b'>' if depth == 0 => {
                    return value[i - 1] == b' ' && matches!(value.get(i + 1), Some(b' ' | b'='))
                }
                _ => {}
            }
            if depth < 0 {
                return false;
            }
        }
        false
    })
}

fn scan(dir: &Path, found: &mut Vec<String>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            scan(&path, found);
        } else if path.extension().is_some_and(|e| e == "rs") {
            let text = std::fs::read_to_string(&path).unwrap();
            for (n, line) in text.lines().enumerate() {
                if bare_comparison(line) {
                    found.push(format!("{}:{}: {}", path.display(), n + 1, line.trim()));
                }
            }
        }
    }
}

#[test]
fn comparisons_in_attributes_have_braces() {
    assert!(bare_comparison(
        r#"<b disabled=move || n.get() > 0>"x"</b>"#
    ));
    assert!(bare_comparison(
        "disabled=move || n.get() + 1 >= total.get()"
    ));
    assert!(!bare_comparison(
        r#"<b disabled={move || n.get() > 0}>"x"</b>"#
    ));
    assert!(!bare_comparison(
        "<b disabled=move || n.with(|n| *n > 1)>{a}</b>"
    ));

    let mut found = Vec::new();
    scan(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut found,
    );
    assert!(found.is_empty(), "put braces around:\n{}", found.join("\n"));
}
