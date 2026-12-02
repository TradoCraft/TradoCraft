//! Optional, deployment-wide proofreading and writing-tool settings for staff composers.

use std::sync::LazyLock;
use std::time::Duration;

use axum::Json;
use reqwest::Url;
use serde::{Deserialize, Serialize};
use tradocraft_core::{AppError, AppResult, AppState, CurrentUser, Permission};
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

static HTTP: LazyLock<reqwest::Client> = LazyLock::new(|| {
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(8))
        .build()
        .expect("proofreading HTTP client")
});

#[derive(Serialize, Deserialize, ToSchema)]
struct WritingTool {
    label: String,
    url: String,
}

#[derive(Serialize, ToSchema)]
struct WritingSettings {
    proofreading: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    proofreading_language: Option<&'static str>,
    tools: Vec<WritingTool>,
}

#[derive(Deserialize, ToSchema)]
struct ProofreadingInput {
    text: String,
    language: String,
}

#[derive(Serialize, Deserialize, ToSchema)]
struct ProofreadingResult {
    matches: Vec<ProofreadingMatch>,
}

#[derive(Serialize, Deserialize, ToSchema)]
struct ProofreadingMatch {
    message: String,
    offset: usize,
    length: usize,
    replacements: Vec<Replacement>,
}

#[derive(Serialize, Deserialize, ToSchema)]
struct Replacement {
    value: String,
}

fn endpoint(variable: &str) -> Option<Url> {
    let url = Url::parse(&std::env::var(variable).ok()?).ok()?;
    (matches!(url.scheme(), "http" | "https")
        && url.host().is_some()
        && url.username().is_empty()
        && url.password().is_none()
        && url.query().is_none()
        && url.fragment().is_none())
    .then_some(url)
}

fn external_tools() -> Vec<WritingTool> {
    let configured = std::env::var("WRITING_TOOLS_JSON")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| {
            r#"[{"label":"DeepL Write","url":"https://www.deepl.com/en/products/write"}]"#.into()
        });
    serde_json::from_str::<Vec<WritingTool>>(&configured)
        .unwrap_or_default()
        .into_iter()
        .filter(|tool| {
            !tool.label.trim().is_empty()
                && Url::parse(&tool.url).is_ok_and(|url| {
                    url.scheme() == "https"
                        && url.host().is_some()
                        && url.username().is_empty()
                        && url.password().is_none()
                })
        })
        .collect()
}

#[utoipa::path(get, path = "/helpdesk/writing-settings", tag = "helpdesk",
    responses((status = 200, body = WritingSettings)))]
async fn settings(user: CurrentUser) -> AppResult<Json<WritingSettings>> {
    user.require(Permission::HelpdeskWrite)?;
    let has_language_tool = endpoint("LANGUAGETOOL_CHECK_URL").is_some();
    let has_grammalecte = endpoint("GRAMMALECTE_CHECK_URL").is_some();
    Ok(Json(WritingSettings {
        proofreading: has_language_tool || has_grammalecte,
        proofreading_language: (!has_language_tool && has_grammalecte).then_some("fr"),
        tools: external_tools(),
    }))
}

#[utoipa::path(post, path = "/helpdesk/proofreading", tag = "helpdesk",
    request_body = ProofreadingInput, responses((status = 200, body = ProofreadingResult)))]
async fn check(
    user: CurrentUser,
    Json(input): Json<ProofreadingInput>,
) -> AppResult<Json<ProofreadingResult>> {
    user.require(Permission::HelpdeskWrite)?;
    if input.text.trim().is_empty() || input.text.len() > 32_000 {
        return Err(AppError::Validation(
            "Enter between 1 and 32,000 bytes of text.".into(),
        ));
    }
    let language = match input.language.as_str() {
        "en" => "en-GB",
        "nl" => "nl",
        "fr" => "fr",
        "de" => "de-DE",
        "es" => "es",
        other
            if other.len() <= 16
                && !other.is_empty()
                && other.bytes().all(|b| b.is_ascii_alphabetic() || b == b'-') =>
        {
            other
        }
        _ => {
            return Err(AppError::Validation(
                "Choose a valid writing language.".into(),
            ))
        }
    };
    let unavailable = || {
        AppError::ConflictCode(
            "proofreading_unavailable",
            "The proofreading service is unavailable. Contact your TradoCraft administrator."
                .into(),
        )
    };
    let french = language
        .split('-')
        .next()
        .is_some_and(|code| code.eq_ignore_ascii_case("fr"));
    let grammalecte = french.then(|| endpoint("GRAMMALECTE_CHECK_URL")).flatten();
    let use_grammalecte = grammalecte.is_some();
    let url = grammalecte
        .or_else(|| endpoint("LANGUAGETOOL_CHECK_URL"))
        .ok_or_else(unavailable)?;
    let mut form = vec![("text", input.text.as_str())];
    if !use_grammalecte {
        form.push(("language", language));
    }
    let mut response = HTTP
        .post(url)
        .form(&form)
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|_| unavailable())?;
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| unavailable())? {
        if bytes.len() + chunk.len() > 2_000_000 {
            return Err(unavailable());
        }
        bytes.extend_from_slice(&chunk);
    }
    let mut result: ProofreadingResult = if use_grammalecte {
        grammalecte_result(&input.text, &bytes).ok_or_else(unavailable)?
    } else {
        serde_json::from_slice(&bytes).map_err(|_| unavailable())?
    };
    result.matches.truncate(100);
    for suggestion in &mut result.matches {
        suggestion.replacements.truncate(5);
    }
    Ok(Json(result))
}

#[derive(Deserialize)]
struct GrammalecteResponse {
    error: String,
    data: Vec<GrammalecteParagraph>,
}

#[derive(Deserialize)]
struct GrammalecteParagraph {
    #[serde(rename = "iParagraph")]
    number: usize,
    #[serde(rename = "lGrammarErrors")]
    grammar: Vec<GrammalecteIssue>,
    #[serde(rename = "lSpellingErrors")]
    spelling: Vec<GrammalecteIssue>,
}

#[derive(Deserialize)]
struct GrammalecteIssue {
    #[serde(rename = "nStart")]
    start: usize,
    #[serde(rename = "nEnd")]
    end: usize,
    #[serde(rename = "sMessage")]
    message: Option<String>,
    #[serde(rename = "aSuggestions", default)]
    suggestions: Vec<String>,
}

fn grammalecte_result(text: &str, bytes: &[u8]) -> Option<ProofreadingResult> {
    let response: GrammalecteResponse = serde_json::from_slice(bytes).ok()?;
    if !response.error.is_empty() {
        return None;
    }

    // Grammalecte counts paragraphs after normalizing CRLF and CR to LF.
    // Its offsets count Python characters. Both clients expect document-wide UTF-16 offsets.
    let mut paragraphs = Vec::new();
    let mut rest = text;
    let mut offset = 0;
    loop {
        let end = rest.find(['\r', '\n']).unwrap_or(rest.len());
        let (paragraph, tail) = rest.split_at(end);
        paragraphs.push((offset, paragraph));
        if tail.is_empty() {
            break;
        }
        let separator = if tail.starts_with("\r\n") { 2 } else { 1 };
        offset += paragraph.encode_utf16().count() + separator;
        rest = &tail[separator..];
    }

    let mut matches = Vec::new();
    for paragraph in response.data {
        let (base, original) = paragraphs.get(paragraph.number.checked_sub(1)?)?;
        let mut offsets = vec![0];
        let mut units = 0;
        for character in original.chars() {
            units += character.len_utf16();
            offsets.push(units);
        }
        for issue in paragraph.grammar.into_iter().chain(paragraph.spelling) {
            let (Some(start), Some(end)) = (offsets.get(issue.start), offsets.get(issue.end))
            else {
                continue;
            };
            if start > end {
                continue;
            }
            matches.push(ProofreadingMatch {
                message: issue.message.unwrap_or_else(|| "Mot inconnu".into()),
                offset: base + start,
                length: end - start,
                replacements: issue
                    .suggestions
                    .into_iter()
                    .map(|value| Replacement { value })
                    .collect(),
            });
        }
    }
    matches.sort_by_key(|issue| issue.offset);
    Some(ProofreadingResult { matches })
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(settings))
        .routes(routes!(check))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_sparse_paragraphs_and_unicode_offsets() {
        let result = grammalecte_result(
            "Sans faute\r\n\r🛠 Il es là.",
            br#"{"error":"","data":[{"iParagraph":3,"lGrammarErrors":[
                {"nStart":5,"nEnd":7,"sMessage":"Accord","aSuggestions":["est"]}
            ],"lSpellingErrors":[{"nStart":99,"nEnd":100}]}]}"#,
        )
        .unwrap();
        assert_eq!(result.matches.len(), 1);
        let issue = &result.matches[0];
        assert_eq!((issue.offset, issue.length), (19, 2));
        assert_eq!(issue.replacements[0].value, "est");
    }
}
