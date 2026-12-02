//! Optional, deployment-wide proofreading and writing-tool settings for staff composers.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};
use std::time::Duration;

use axum::Json;
use harper_core::linting::{LintGroup, Linter, Suggestion};
use harper_core::parsers::PlainEnglish;
use harper_core::spell::FstDictionary;
use harper_core::{Dialect, Document};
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
    /// Languages the deployment can check; empty means every language (LanguageTool is set up).
    proofreading_languages: Vec<&'static str>,
    /// Deprecated: set only when exactly one language is supported. Use `proofreading_languages`.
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
    // Harper is built in, so English can always be checked. LanguageTool covers every language.
    let mut languages = Vec::new();
    if endpoint("LANGUAGETOOL_CHECK_URL").is_none() {
        languages.push("en");
        if endpoint("GRAMMALECTE_CHECK_URL").is_some() {
            languages.push("fr");
        }
    }
    Ok(Json(WritingSettings {
        proofreading: true,
        proofreading_language: match languages.as_slice() {
            [only] => Some(only),
            _ => None,
        },
        proofreading_languages: languages,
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
    let engines = select_engines(
        language,
        endpoint("GRAMMALECTE_CHECK_URL"),
        endpoint("LANGUAGETOOL_CHECK_URL"),
    );
    let mut result = None;
    for engine in engines {
        result = run_engine(engine, language, &input.text).await;
        if result.is_some() {
            break;
        }
    }
    let mut result = result.ok_or_else(unavailable)?;
    result.matches.truncate(100);
    for suggestion in &mut result.matches {
        suggestion.replacements.truncate(5);
    }
    Ok(Json(result))
}

/// A proofreading backend, tried in the order [`select_engines`] returns them.
#[derive(Debug, PartialEq)]
enum Engine {
    /// Built-in English checker; needs no external service.
    Harper(Dialect),
    Grammalecte(Url),
    LanguageTool(Url),
}

/// English goes to Harper first with LanguageTool as a fallback, French goes to Grammalecte
/// when it is configured, and every other language goes to LanguageTool.
fn select_engines(
    language: &str,
    grammalecte: Option<Url>,
    language_tool: Option<Url>,
) -> Vec<Engine> {
    let primary = language.split('-').next().unwrap_or_default();
    let mut engines = Vec::new();
    if primary.eq_ignore_ascii_case("en") {
        engines.push(Engine::Harper(harper_dialect(language)));
    } else if primary.eq_ignore_ascii_case("fr") {
        if let Some(url) = grammalecte {
            engines.push(Engine::Grammalecte(url));
            return engines;
        }
    }
    engines.extend(language_tool.map(Engine::LanguageTool));
    engines
}

fn harper_dialect(language: &str) -> Dialect {
    match language.to_ascii_lowercase().as_str() {
        "en-us" => Dialect::American,
        "en-ca" => Dialect::Canadian,
        "en-au" => Dialect::Australian,
        "en-in" => Dialect::Indian,
        _ => Dialect::British,
    }
}

/// Returns `None` when the engine is unavailable or its answer cannot be used.
async fn run_engine(engine: Engine, language: &str, text: &str) -> Option<ProofreadingResult> {
    let (url, use_grammalecte) = match engine {
        Engine::Harper(dialect) => {
            let text = text.to_owned();
            return tokio::task::spawn_blocking(move || harper_result(&text, dialect))
                .await
                .ok();
        }
        Engine::Grammalecte(url) => (url, true),
        Engine::LanguageTool(url) => (url, false),
    };
    let mut form = vec![("text", text)];
    if !use_grammalecte {
        form.push(("language", language));
    }
    let mut response = HTTP
        .post(url)
        .form(&form)
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .ok()?;
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.ok()? {
        if bytes.len() + chunk.len() > 2_000_000 {
            return None;
        }
        bytes.extend_from_slice(&chunk);
    }
    if use_grammalecte {
        grammalecte_result(text, &bytes)
    } else {
        serde_json::from_slice(&bytes).ok()
    }
}

/// Building the dictionary and lint group is expensive, so each dialect's linter is built once.
static HARPER: LazyLock<Mutex<HashMap<Dialect, LintGroup>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// Prefix sums of UTF-16 code units per `char`, so a char index maps to a UTF-16 offset.
fn utf16_offsets(text: &str) -> Vec<usize> {
    let mut offsets = Vec::with_capacity(text.len() + 1);
    let mut units = 0;
    offsets.push(0);
    for character in text.chars() {
        units += character.len_utf16();
        offsets.push(units);
    }
    offsets
}

fn harper_result(text: &str, dialect: Dialect) -> ProofreadingResult {
    let document = Document::new_curated(text, &PlainEnglish);
    let lints = {
        let mut linters = HARPER
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        linters
            .entry(dialect)
            .or_insert_with(|| LintGroup::new_curated(FstDictionary::curated(), dialect))
            .lint(&document)
    };

    let characters: Vec<char> = text.chars().collect();
    let offsets = utf16_offsets(text);
    let mut matches = Vec::new();
    for lint in lints {
        let (Some(&start), Some(&end)) = (offsets.get(lint.span.start), offsets.get(lint.span.end))
        else {
            continue;
        };
        let original: String = characters[lint.span.start..lint.span.end].iter().collect();
        let replacements = lint
            .suggestions
            .iter()
            .map(|suggestion| Replacement {
                value: match suggestion {
                    Suggestion::ReplaceWith(chars) => chars.iter().collect(),
                    Suggestion::InsertAfter(chars) => {
                        format!("{original}{}", chars.iter().collect::<String>())
                    }
                    Suggestion::Remove => String::new(),
                },
            })
            .collect();
        matches.push(ProofreadingMatch {
            message: lint.message,
            offset: start,
            length: end - start,
            replacements,
        });
    }
    matches.sort_by_key(|issue| issue.offset);
    ProofreadingResult { matches }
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
        let offsets = utf16_offsets(original);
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

    #[test]
    fn harper_flags_errors_with_utf16_offsets() {
        let result = harper_result("🛠 This is an test.", Dialect::British);
        let issue = result
            .matches
            .iter()
            .find(|issue| issue.replacements.iter().any(|r| r.value == "a"))
            .unwrap_or_else(|| panic!("article error is reported, got {}", result.matches.len()));
        // The emoji is two UTF-16 units, so "an" starts at 2 + 1 + 8 = 11.
        assert_eq!((issue.offset, issue.length), (11, 2));
    }

    #[test]
    fn routes_languages_to_engines() {
        let gram = Url::parse("http://gram.test/").unwrap();
        let lt = Url::parse("http://lt.test/").unwrap();
        assert_eq!(
            select_engines("en-GB", None, Some(lt.clone())),
            vec![
                Engine::Harper(Dialect::British),
                Engine::LanguageTool(lt.clone())
            ]
        );
        assert_eq!(
            select_engines("en-US", None, None),
            vec![Engine::Harper(Dialect::American)]
        );
        assert_eq!(
            select_engines("fr", Some(gram.clone()), Some(lt.clone())),
            vec![Engine::Grammalecte(gram)]
        );
        assert_eq!(
            select_engines("fr", None, Some(lt.clone())),
            vec![Engine::LanguageTool(lt.clone())]
        );
        assert_eq!(
            select_engines("nl", None, Some(lt.clone())),
            vec![Engine::LanguageTool(lt)]
        );
        assert!(select_engines("nl", None, None).is_empty());
    }
}
