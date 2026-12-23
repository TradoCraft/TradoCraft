//! The few Microsoft Graph calls the calendar sync makes (ADR 0128), signed in as the company's
//! application with the client-credentials grant, like the helpdesk mailboxes (ADR 0054).

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::Context;
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::sync::Mutex;

const GRAPH_URL: &str = "https://graph.microsoft.com/v1.0";
const LOGIN_URL: &str = "https://login.microsoftonline.com";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(60);
/// A token is renewed this long before it expires.
const TOKEN_MARGIN: Duration = Duration::from_secs(120);
/// The largest JSON answer read.
const MAX_ANSWER_BYTES: usize = 2 * 1024 * 1024;
/// The longest id taken from Graph.
const MAX_ID: usize = 1_024;

/// The application a company signs in with.
#[derive(Clone)]
pub struct App {
    pub tenant_id: String,
    pub client_id: String,
    pub client_secret: String,
}

impl std::fmt::Debug for App {
    // Never the secret.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("App")
            .field("tenant_id", &self.tenant_id)
            .field("client_id", &self.client_id)
            .finish_non_exhaustive()
    }
}

/// Graph or the sign-in service answered with a status that is not a success.
#[derive(Debug)]
pub struct GraphStatus {
    pub status: u16,
    /// Graph's own error code, e.g. `ErrorOccurrenceCrossingBoundary`.
    code: Option<String>,
    text: String,
}

impl std::fmt::Display for GraphStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.text)
    }
}

impl std::error::Error for GraphStatus {}

/// The HTTP status of a failed call, when Graph gave one.
pub fn status_of(e: &anyhow::Error) -> Option<u16> {
    e.downcast_ref::<GraphStatus>().map(|s| s.status)
}

/// Graph's own code of a failed call, when it gave one.
pub fn code_of(e: &anyhow::Error) -> Option<&str> {
    e.downcast_ref::<GraphStatus>()
        .and_then(|s| s.code.as_deref())
}

/// An occurrence of a series in the mailbox.
#[derive(Debug, Clone)]
pub struct Instance {
    pub id: String,
    pub original_start: DateTime<Utc>,
}

/// An attendee's answer in the mailbox.
#[derive(Debug, Clone)]
pub struct Answer {
    pub email: String,
    pub response: String,
    pub time: Option<DateTime<Utc>>,
}

/// A meeting as the organizer's calendar holds it: the attendees' answers, and the fields the
/// organizer may have changed there (ADR 0138).
#[derive(Debug, Clone)]
pub struct Remote {
    pub answers: Vec<Answer>,
    pub title: String,
    /// The text, when Graph gives it as plain text.
    pub body: Option<String>,
    pub location: String,
    /// The times, unless the meeting there is all-day or they cannot be read.
    pub times: Option<(DateTime<Utc>, DateTime<Utc>)>,
    /// Whether the meeting there is marked private (or personal, or confidential).
    pub private: bool,
    /// Cancelled there, though Exchange still returns it.
    pub cancelled: bool,
}

struct Token {
    value: String,
    expires: Instant,
}

/// Which credential a token was obtained with: the tenant, the application and a hash of the
/// secret. A token is only handed to a connection with the same three, so a company whose secret
/// is wrong never borrows the token another company signed in for with the same application.
type TokenKey = (String, String, [u8; 32]);

fn token_key(app: &App) -> TokenKey {
    use sha2::Digest;
    (
        app.tenant_id.to_ascii_lowercase(),
        app.client_id.to_ascii_lowercase(),
        sha2::Sha256::digest(app.client_secret.as_bytes()).into(),
    )
}

/// The client; cheap to clone, and the tokens are shared.
#[derive(Clone)]
pub struct CalendarClient {
    http: reqwest::Client,
    graph_url: String,
    login_url: String,
    tokens: Arc<Mutex<HashMap<TokenKey, Token>>>,
}

impl Default for CalendarClient {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    expires_in: u64,
}

async fn check(res: reqwest::Response, what: &str) -> anyhow::Result<reqwest::Response> {
    let status = res.status();
    if status.is_success() {
        return Ok(res);
    }
    // Graph's own error text, cut short: it can be long, and is only for the administrator.
    let answer = res
        .text()
        .await
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok());
    let code = answer
        .as_ref()
        .and_then(|v| v["error"]["code"].as_str())
        .map(str::to_string);
    let detail = answer
        .and_then(|v| {
            let e = &v["error"];
            e["message"]
                .as_str()
                .or(v["error_description"].as_str())
                .or(e.as_str())
                .map(|m| m.chars().take(300).collect::<String>())
        })
        .unwrap_or_default();
    Err(GraphStatus {
        status: status.as_u16(),
        code,
        text: if detail.is_empty() {
            format!("{what}: HTTP {}", status.as_u16())
        } else {
            format!("{what}: HTTP {}: {detail}", status.as_u16())
        },
    }
    .into())
}

async fn json(res: reqwest::Response, what: &str) -> anyhow::Result<Value> {
    if res
        .content_length()
        .is_some_and(|n| n > MAX_ANSWER_BYTES as u64)
    {
        anyhow::bail!("{what} is too large");
    }
    let bytes = res
        .bytes()
        .await
        .with_context(|| format!("reading {what}"))?;
    if bytes.len() > MAX_ANSWER_BYTES {
        anyhow::bail!("{what} is too large");
    }
    serde_json::from_slice(&bytes).with_context(|| format!("{what} is not JSON"))
}

fn id_of(v: &Value, what: &str) -> anyhow::Result<String> {
    v["id"]
        .as_str()
        .filter(|s| !s.is_empty() && s.len() <= MAX_ID)
        .map(str::to_string)
        .with_context(|| format!("{what} has no usable id"))
}

fn graph_time(v: &Value) -> Option<DateTime<Utc>> {
    let s = v.as_str()?;
    if let Ok(t) = DateTime::parse_from_rfc3339(s) {
        return Some(t.with_timezone(&Utc));
    }
    // Graph also writes UTC without the offset, with up to seven decimals.
    chrono::NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S%.f")
        .ok()
        .map(|t| t.and_utc())
}

/// A `dateTimeTimeZone` of Graph: a wall-clock time in UTC (as asked for) or in an IANA zone.
fn zoned_time(v: &Value) -> Option<DateTime<Utc>> {
    let local =
        chrono::NaiveDateTime::parse_from_str(v["dateTime"].as_str()?, "%Y-%m-%dT%H:%M:%S%.f")
            .ok()?;
    match v["timeZone"].as_str().unwrap_or("UTC") {
        "UTC" | "Etc/UTC" | "" => Some(local.and_utc()),
        name => {
            let tz: chrono_tz::Tz = name.parse().ok()?;
            local
                .and_local_timezone(tz)
                .earliest()
                .map(|t| t.with_timezone(&Utc))
        }
    }
}

/// The meeting's fields as Graph shows them.
fn remote_of(v: &Value) -> Remote {
    let answers = v["attendees"]
        .as_array()
        .map(|list| {
            list.iter()
                .filter_map(|a| {
                    Some(Answer {
                        email: a["emailAddress"]["address"].as_str()?.trim().to_lowercase(),
                        response: a["status"]["response"].as_str()?.to_string(),
                        time: graph_time(&a["status"]["time"]).filter(|t| t.timestamp() > 0),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    let body = v["body"]["content"]
        .as_str()
        .filter(|_| {
            v["body"]["contentType"]
                .as_str()
                .is_none_or(|t| t.eq_ignore_ascii_case("text"))
        })
        .map(str::to_string);
    let times = (!v["isAllDay"].as_bool().unwrap_or(false))
        .then(|| zoned_time(&v["start"]).zip(zoned_time(&v["end"])))
        .flatten();
    Remote {
        answers,
        title: v["subject"].as_str().unwrap_or_default().to_string(),
        body,
        location: v["location"]["displayName"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
        times,
        private: v["sensitivity"]
            .as_str()
            .is_some_and(|s| !s.eq_ignore_ascii_case("normal")),
        cancelled: v["isCancelled"].as_bool().unwrap_or(false),
    }
}

impl CalendarClient {
    pub fn new() -> Self {
        Self::with_urls(GRAPH_URL, LOGIN_URL)
    }

    /// For tests and national clouds: other base URLs for Graph (with its version) and sign-in.
    pub fn with_urls(graph_url: &str, login_url: &str) -> Self {
        Self {
            http: reqwest::Client::builder()
                .timeout(REQUEST_TIMEOUT)
                .redirect(reqwest::redirect::Policy::none())
                .build()
                .expect("the HTTP client builds"),
            graph_url: graph_url.trim_end_matches('/').to_string(),
            login_url: login_url.trim_end_matches('/').to_string(),
            tokens: Arc::default(),
        }
    }

    async fn token(&self, app: &App) -> anyhow::Result<String> {
        let key = token_key(app);
        let mut tokens = self.tokens.lock().await;
        if let Some(t) = tokens.get(&key)
            && t.expires > Instant::now()
        {
            return Ok(t.value.clone());
        }
        let mut url = reqwest::Url::parse(&self.login_url).context("the sign-in address")?;
        url.path_segments_mut()
            .map_err(|_| anyhow::anyhow!("the sign-in address cannot have a path"))?
            .extend([app.tenant_id.as_str(), "oauth2", "v2.0", "token"]);
        let res = self
            .http
            .post(url)
            .form(&[
                ("grant_type", "client_credentials"),
                ("client_id", app.client_id.as_str()),
                ("client_secret", app.client_secret.as_str()),
                ("scope", "https://graph.microsoft.com/.default"),
            ])
            .send()
            .await
            .context("reaching the Microsoft sign-in service")?;
        let res = check(res, "signing in to Microsoft 365").await?;
        let t: TokenResponse = serde_json::from_value(json(res, "the sign-in answer").await?)
            .context("the sign-in answer has no token")?;
        let lifetime = Duration::from_secs(t.expires_in).saturating_sub(TOKEN_MARGIN);
        tokens.insert(
            key,
            Token {
                value: t.access_token.clone(),
                expires: Instant::now() + lifetime,
            },
        );
        Ok(t.access_token)
    }

    /// Signs in, so that a wrong application is reported once for the company.
    pub async fn sign_in(&self, app: &App) -> anyhow::Result<()> {
        self.token(app).await.map(|_| ())
    }

    /// `{graph}/users/{mailbox}/events[/{id}[/{rest}]]`, every part escaped.
    fn url(&self, mailbox: &str, parts: &[&str]) -> anyhow::Result<reqwest::Url> {
        let mut url =
            reqwest::Url::parse(&format!("{}/", self.graph_url)).context("the Graph address")?;
        {
            let mut p = url
                .path_segments_mut()
                .map_err(|_| anyhow::anyhow!("the Graph address cannot have a path"))?;
            p.pop_if_empty().extend(["users", mailbox, "events"]);
            p.extend(parts);
        }
        Ok(url)
    }

    async fn call(
        &self,
        app: &App,
        method: reqwest::Method,
        url: reqwest::Url,
        body: Option<&Value>,
        what: &str,
    ) -> anyhow::Result<reqwest::Response> {
        self.call_preferring(app, method, url, body, what, &[])
            .await
    }

    /// A call with more `Prefer` headers than the immutable ids every call asks for.
    async fn call_preferring(
        &self,
        app: &App,
        method: reqwest::Method,
        url: reqwest::Url,
        body: Option<&Value>,
        what: &str,
        prefer: &[&str],
    ) -> anyhow::Result<reqwest::Response> {
        let token = self.token(app).await?;
        let mut req = self
            .http
            .request(method, url)
            .bearer_auth(token)
            .header("Prefer", "IdType=\"ImmutableId\"");
        for p in prefer {
            req = req.header("Prefer", *p);
        }
        if let Some(b) = body {
            req = req.json(b);
        }
        let res = req
            .send()
            .await
            .with_context(|| format!("reaching Microsoft Graph for {what}"))?;
        let res = check(res, what).await;
        if let Err(e) = &res
            && status_of(e) == Some(401)
        {
            self.tokens.lock().await.remove(&token_key(app));
        }
        res
    }

    /// Creates the event in the mailbox's calendar; Exchange sends the invitations. The
    /// transaction id makes a create that is tried again after a lost answer find the first.
    pub async fn create(
        &self,
        app: &App,
        mailbox: &str,
        event: &Value,
        transaction_id: &str,
    ) -> anyhow::Result<String> {
        let mut body = event.clone();
        body["transactionId"] = json!(transaction_id);
        let res = self
            .call(
                app,
                reqwest::Method::POST,
                self.url(mailbox, &[])?,
                Some(&body),
                "creating the meeting",
            )
            .await?;
        id_of(
            &json(res, "the created meeting").await?,
            "the created meeting",
        )
    }

    /// Changes the event (or one occurrence); Exchange sends the update.
    pub async fn update(
        &self,
        app: &App,
        mailbox: &str,
        id: &str,
        changes: &Value,
    ) -> anyhow::Result<()> {
        self.call(
            app,
            reqwest::Method::PATCH,
            self.url(mailbox, &[id])?,
            Some(changes),
            "changing the meeting",
        )
        .await
        .map(|_| ())
    }

    /// Cancels the event (or one occurrence); Exchange tells the attendees. One that is already
    /// gone counts as cancelled.
    /// Cancels a meeting or an occurrence. Returns whether it was there (one already gone is not
    /// an error).
    pub async fn cancel(&self, app: &App, mailbox: &str, id: &str) -> anyhow::Result<bool> {
        match self
            .call(
                app,
                reqwest::Method::POST,
                self.url(mailbox, &[id, "cancel"])?,
                Some(&json!({ "comment": "" })),
                "cancelling the meeting",
            )
            .await
        {
            Err(e) if status_of(&e) == Some(404) => Ok(false),
            r => r.map(|_| true),
        }
    }

    /// The occurrences of a series that start between `from` and `to`.
    pub async fn instances(
        &self,
        app: &App,
        mailbox: &str,
        id: &str,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
    ) -> anyhow::Result<Vec<Instance>> {
        let mut url = self.url(mailbox, &[id, "instances"])?;
        url.query_pairs_mut()
            .append_pair(
                "startDateTime",
                &from.format("%Y-%m-%dT%H:%M:%SZ").to_string(),
            )
            .append_pair("endDateTime", &to.format("%Y-%m-%dT%H:%M:%SZ").to_string())
            .append_pair("$select", "id,originalStart")
            .append_pair("$top", "50");
        let res = self
            .call(
                app,
                reqwest::Method::GET,
                url,
                None,
                "reading the occurrences",
            )
            .await?;
        let v = json(res, "the occurrences").await?;
        Ok(v["value"]
            .as_array()
            .map(|list| {
                list.iter()
                    .filter_map(|i| {
                        Some(Instance {
                            id: id_of(i, "an occurrence").ok()?,
                            original_start: graph_time(&i["originalStart"])?,
                        })
                    })
                    .collect()
            })
            .unwrap_or_default())
    }

    /// The answers of the attendees.
    /// Reads the meeting: its attendees' answers and the fields the organizer may have changed,
    /// with the times in UTC and the text as plain text.
    pub async fn read(&self, app: &App, mailbox: &str, id: &str) -> anyhow::Result<Remote> {
        let mut url = self.url(mailbox, &[id])?;
        url.query_pairs_mut().append_pair(
            "$select",
            "attendees,subject,body,location,start,end,isAllDay,sensitivity,isCancelled",
        );
        let res = self
            .call_preferring(
                app,
                reqwest::Method::GET,
                url,
                None,
                "reading the meeting",
                &[
                    "outlook.timezone=\"UTC\"",
                    "outlook.body-content-type=\"text\"",
                ],
            )
            .await?;
        Ok(remote_of(&json(res, "the meeting").await?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_meeting_reads_back_in_utc_or_in_its_zone() {
        let v = json!({
            "subject": "Review",
            "body": {"contentType": "text", "content": "Agenda"},
            "location": {"displayName": "Room 2"},
            "start": {"dateTime": "2027-04-06T10:00:00.0000000", "timeZone": "Europe/Brussels"},
            "end": {"dateTime": "2027-04-06T09:00:00.0000000", "timeZone": "UTC"},
            "isAllDay": false,
        });
        let r = remote_of(&v);
        let (s, e) = r.times.unwrap();
        assert_eq!(s.to_rfc3339(), "2027-04-06T08:00:00+00:00");
        assert_eq!(e.to_rfc3339(), "2027-04-06T09:00:00+00:00");
        assert_eq!(r.body.as_deref(), Some("Agenda"));
        // A text in HTML is not compared, nor are the days of an all-day meeting.
        let mut html = v.clone();
        html["body"]["contentType"] = json!("html");
        html["isAllDay"] = json!(true);
        let r = remote_of(&html);
        assert_eq!((r.body, r.times), (None, None));
    }

    #[test]
    fn a_token_belongs_to_the_secret_it_was_obtained_with() {
        let app = |secret: &str| App {
            tenant_id: "Contoso.onmicrosoft.com".into(),
            client_id: "11111111-2222-3333-4444-555555555555".into(),
            client_secret: secret.into(),
        };
        assert_eq!(token_key(&app("a")), token_key(&app("a")));
        assert_ne!(token_key(&app("a")), token_key(&app("b")));
        let mut upper = app("a");
        upper.tenant_id = upper.tenant_id.to_uppercase();
        assert_eq!(token_key(&upper), token_key(&app("a")));
    }
}
