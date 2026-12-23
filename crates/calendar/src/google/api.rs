//! The few Google Calendar API calls the calendar sync makes (ADR 0130), as the organizer, with
//! the company's service account and domain-wide delegation: a JWT signed with the account's key
//! is exchanged for a token for one organizer at a time.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::Context;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::Mutex;

const API_URL: &str = "https://www.googleapis.com/calendar/v3";
const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
/// The one scope asked for: the events of the calendars, nothing else of the account.
const SCOPE: &str = "https://www.googleapis.com/auth/calendar.events";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(60);
/// A token is renewed this long before it expires.
const TOKEN_MARGIN: Duration = Duration::from_secs(120);
/// The largest JSON answer read.
const MAX_ANSWER_BYTES: usize = 2 * 1024 * 1024;
/// The longest id taken from Google.
const MAX_ID: usize = 1_024;

/// The service account a company signs in with.
#[derive(Clone)]
pub struct Account {
    pub client_email: String,
    /// The PEM private key.
    pub private_key: String,
}

impl std::fmt::Debug for Account {
    // Never the key.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Account")
            .field("client_email", &self.client_email)
            .finish_non_exhaustive()
    }
}

impl Account {
    /// The account from the worker's secret: the JSON key file Google gives (its `private_key`,
    /// and its `client_email`, which must be the connection's), or the PEM key alone. A key whose
    /// line ends were written as `\n` in an environment variable is read as well.
    pub fn from_secret(client_email: &str, secret: &str) -> anyhow::Result<Self> {
        let secret = secret.trim();
        let pem = if secret.starts_with('{') {
            let file: Value =
                serde_json::from_str(secret).context("the key file is not valid JSON")?;
            if let Some(owner) = file["client_email"].as_str()
                && !owner.eq_ignore_ascii_case(client_email)
            {
                anyhow::bail!(
                    "the key file belongs to {owner}, not to the connection's {client_email}"
                );
            }
            file["private_key"]
                .as_str()
                .context("the key file has no private_key")?
                .to_string()
        } else {
            secret.replace("\\n", "\n")
        };
        jsonwebtoken::EncodingKey::from_rsa_pem(pem.as_bytes())
            .map_err(|e| anyhow::anyhow!("the service account key cannot be read: {e}"))?;
        Ok(Self {
            client_email: client_email.to_string(),
            private_key: pem,
        })
    }
}

/// Google answered with a status that is not a success.
#[derive(Debug)]
pub struct GoogleStatus {
    pub status: u16,
    pub message: String,
}

impl std::fmt::Display for GoogleStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for GoogleStatus {}

/// The HTTP status of a failed call, when Google gave one.
pub fn status_of(e: &anyhow::Error) -> Option<u16> {
    e.downcast_ref::<GoogleStatus>().map(|s| s.status)
}

/// Gone from the calendar: deleted for good, or never there.
pub fn is_gone(e: &anyhow::Error) -> bool {
    matches!(status_of(e), Some(404 | 410))
}

/// An attendee's answer in the calendar.
#[derive(Debug, Clone)]
pub struct Answer {
    pub email: String,
    pub response: String,
}

/// A meeting as the organizer's calendar holds it: the attendees' answers, when the event last
/// changed (Google gives no time per answer), and the fields the organizer may have changed
/// there (ADR 0138).
#[derive(Debug, Clone)]
pub struct Remote {
    pub answers: Vec<Answer>,
    pub updated: Option<DateTime<Utc>>,
    /// Deleted in Google, which keeps it as cancelled for a while.
    pub cancelled: bool,
    pub title: String,
    pub body: String,
    pub location: String,
    /// The times, unless the meeting there is all-day or they cannot be read.
    pub times: Option<(DateTime<Utc>, DateTime<Utc>)>,
    /// Whether the meeting there is marked private (or confidential).
    pub private: bool,
}

fn time_of(v: &Value) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(v["dateTime"].as_str()?)
        .ok()
        .map(|t| t.with_timezone(&Utc))
}

/// The meeting's fields as Google shows them.
fn remote_of(v: &Value) -> Remote {
    let answers = v["attendees"]
        .as_array()
        .map(|list| {
            list.iter()
                .filter(|a| !a["organizer"].as_bool().unwrap_or(false))
                .filter_map(|a| {
                    Some(Answer {
                        email: a["email"].as_str()?.trim().to_ascii_lowercase(),
                        response: a["responseStatus"].as_str()?.to_string(),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    let updated = v["updated"]
        .as_str()
        .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
        .map(|t| t.with_timezone(&Utc));
    Remote {
        answers,
        updated,
        cancelled: v["status"].as_str() == Some("cancelled"),
        title: v["summary"].as_str().unwrap_or_default().to_string(),
        body: v["description"].as_str().unwrap_or_default().to_string(),
        location: v["location"].as_str().unwrap_or_default().to_string(),
        times: time_of(&v["start"]).zip(time_of(&v["end"])),
        private: matches!(v["visibility"].as_str(), Some("private" | "confidential")),
    }
}

struct Token {
    value: String,
    expires: Instant,
}

/// Which credential and which person a token is for: the account, a hash of its key and the
/// organizer it acts as.
type TokenKey = (String, [u8; 32], String);

fn token_key(account: &Account, subject: &str) -> TokenKey {
    use sha2::Digest;
    (
        account.client_email.to_ascii_lowercase(),
        sha2::Sha256::digest(account.private_key.as_bytes()).into(),
        subject.to_ascii_lowercase(),
    )
}

/// The client; cheap to clone, and the tokens are shared.
#[derive(Clone)]
pub struct GoogleClient {
    http: reqwest::Client,
    api_url: String,
    token_url: String,
    tokens: Arc<Mutex<HashMap<TokenKey, Token>>>,
}

impl Default for GoogleClient {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Serialize)]
struct Claims<'a> {
    iss: &'a str,
    sub: &'a str,
    scope: &'a str,
    aud: &'a str,
    iat: i64,
    exp: i64,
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
    let text = res.text().await.unwrap_or_default();
    let parsed: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    // The Calendar API: {"error": {"message": ...}}; the token endpoint: {"error_description"}.
    let detail = parsed["error"]["message"]
        .as_str()
        .or(parsed["error_description"].as_str())
        .or(parsed["error"].as_str())
        .unwrap_or("")
        .chars()
        .take(300)
        .collect::<String>();
    Err(GoogleStatus {
        status: status.as_u16(),
        message: if detail.is_empty() {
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

impl GoogleClient {
    pub fn new() -> Self {
        Self::with_urls(API_URL, TOKEN_URL)
    }

    /// For tests: other addresses for the Calendar API (with its version) and the token endpoint.
    pub fn with_urls(api_url: &str, token_url: &str) -> Self {
        Self {
            http: reqwest::Client::builder()
                .timeout(REQUEST_TIMEOUT)
                .redirect(reqwest::redirect::Policy::none())
                .build()
                .expect("the HTTP client builds"),
            api_url: api_url.trim_end_matches('/').to_string(),
            token_url: token_url.to_string(),
            tokens: Arc::default(),
        }
    }

    /// A token to act as `subject` (the organizer).
    async fn token(&self, account: &Account, subject: &str) -> anyhow::Result<String> {
        let key = token_key(account, subject);
        let mut tokens = self.tokens.lock().await;
        if let Some(t) = tokens.get(&key)
            && t.expires > Instant::now()
        {
            return Ok(t.value.clone());
        }
        let now = Utc::now().timestamp();
        let claims = Claims {
            iss: &account.client_email,
            sub: subject,
            scope: SCOPE,
            aud: TOKEN_URL,
            iat: now,
            exp: now + 3600,
        };
        let signing = jsonwebtoken::EncodingKey::from_rsa_pem(account.private_key.as_bytes())
            .map_err(|e| anyhow::anyhow!("the service account key cannot be read: {e}"))?;
        let assertion = jsonwebtoken::encode(
            &jsonwebtoken::Header::new(jsonwebtoken::Algorithm::RS256),
            &claims,
            &signing,
        )
        .context("signing the sign-in request")?;
        let res = self
            .http
            .post(&self.token_url)
            .form(&[
                ("grant_type", "urn:ietf:params:oauth:grant-type:jwt-bearer"),
                ("assertion", assertion.as_str()),
            ])
            .send()
            .await
            .context("reaching the Google sign-in service")?;
        let res = check(res, &format!("signing in to Google as {subject}")).await?;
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

    /// `{api}/calendars/{calendar}/events[/{id}[/{rest}]]`, every part escaped.
    fn url(&self, calendar: &str, parts: &[&str]) -> anyhow::Result<reqwest::Url> {
        let mut url = reqwest::Url::parse(&format!("{}/", self.api_url))
            .context("the Calendar API address")?;
        {
            let mut p = url
                .path_segments_mut()
                .map_err(|_| anyhow::anyhow!("the Calendar API address cannot have a path"))?;
            p.pop_if_empty().extend(["calendars", calendar, "events"]);
            p.extend(parts);
        }
        Ok(url)
    }

    async fn call(
        &self,
        account: &Account,
        calendar: &str,
        method: reqwest::Method,
        mut url: reqwest::Url,
        body: Option<&Value>,
        what: &str,
    ) -> anyhow::Result<reqwest::Response> {
        let token = self.token(account, calendar).await?;
        if method != reqwest::Method::GET {
            // Google mails the attendees about every change it is told of.
            url.query_pairs_mut().append_pair("sendUpdates", "all");
        }
        let mut req = self.http.request(method, url).bearer_auth(token);
        if let Some(b) = body {
            req = req.json(b);
        }
        let res = req
            .send()
            .await
            .with_context(|| format!("reaching Google Calendar for {what}"))?;
        let res = check(res, what).await;
        if let Err(e) = &res
            && status_of(e) == Some(401)
        {
            self.tokens
                .lock()
                .await
                .remove(&token_key(account, calendar));
        }
        res
    }

    /// Creates the event, under the id TradoCraft chose; Google sends the invitations. Returns
    /// false when an event with that id exists already (a create whose answer was lost).
    pub async fn insert(
        &self,
        account: &Account,
        calendar: &str,
        event: &Value,
    ) -> anyhow::Result<bool> {
        match self
            .call(
                account,
                calendar,
                reqwest::Method::POST,
                self.url(calendar, &[])?,
                Some(event),
                "creating the meeting",
            )
            .await
        {
            Ok(_) => Ok(true),
            Err(e) if status_of(&e) == Some(409) => Ok(false),
            Err(e) => Err(e),
        }
    }

    /// Changes the event (or one occurrence); Google sends the update.
    pub async fn patch(
        &self,
        account: &Account,
        calendar: &str,
        id: &str,
        changes: &Value,
    ) -> anyhow::Result<()> {
        self.call(
            account,
            calendar,
            reqwest::Method::PATCH,
            self.url(calendar, &[id])?,
            Some(changes),
            "changing the meeting",
        )
        .await
        .map(|_| ())
    }

    /// Deletes the event (or one occurrence); Google tells the attendees. One that is gone
    /// already counts as deleted.
    /// Deletes an event or an occurrence. Returns whether it was there (one already gone is not
    /// an error).
    pub async fn delete(
        &self,
        account: &Account,
        calendar: &str,
        id: &str,
    ) -> anyhow::Result<bool> {
        match self
            .call(
                account,
                calendar,
                reqwest::Method::DELETE,
                self.url(calendar, &[id])?,
                None,
                "cancelling the meeting",
            )
            .await
        {
            Err(e) if is_gone(&e) => Ok(false),
            r => r.map(|_| true),
        }
    }

    /// The id of the occurrence of the series `id` that was to start at `original_start`, if the
    /// series has one there.
    pub async fn instance(
        &self,
        account: &Account,
        calendar: &str,
        id: &str,
        original_start: DateTime<Utc>,
        all_day: bool,
        tz: chrono_tz::Tz,
    ) -> anyhow::Result<Option<String>> {
        let mut url = self.url(calendar, &[id, "instances"])?;
        let start = if all_day {
            original_start
                .with_timezone(&tz)
                .date_naive()
                .format("%Y-%m-%d")
                .to_string()
        } else {
            original_start.format("%Y-%m-%dT%H:%M:%SZ").to_string()
        };
        url.query_pairs_mut()
            .append_pair("originalStart", &start)
            .append_pair("showDeleted", "true")
            .append_pair("maxResults", "5");
        let res = self
            .call(
                account,
                calendar,
                reqwest::Method::GET,
                url,
                None,
                "finding an occurrence",
            )
            .await?;
        let v = json(res, "the occurrences").await?;
        Ok(v["items"]
            .as_array()
            .and_then(|items| items.first())
            .and_then(|i| i["id"].as_str())
            .filter(|s| !s.is_empty() && s.len() <= MAX_ID)
            .map(str::to_string))
    }

    /// The attendees' answers to the event.
    pub async fn read(
        &self,
        account: &Account,
        calendar: &str,
        id: &str,
    ) -> anyhow::Result<Remote> {
        let res = self
            .call(
                account,
                calendar,
                reqwest::Method::GET,
                self.url(calendar, &[id])?,
                None,
                "reading the meeting",
            )
            .await?;
        Ok(remote_of(&json(res, "the meeting").await?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_meeting_reads_back_with_its_times_unless_all_day() {
        let v = serde_json::json!({
            "status": "confirmed", "summary": "Review", "description": "Agenda",
            "location": "Room 2",
            "start": {"dateTime": "2027-04-06T10:00:00+02:00", "timeZone": "Europe/Brussels"},
            "end": {"dateTime": "2027-04-06T11:00:00+02:00"},
        });
        let r = remote_of(&v);
        assert!(!r.cancelled);
        let (s, e) = r.times.unwrap();
        assert_eq!(s.to_rfc3339(), "2027-04-06T08:00:00+00:00");
        assert_eq!(e.to_rfc3339(), "2027-04-06T09:00:00+00:00");
        let all_day = serde_json::json!({
            "status": "cancelled", "start": {"date": "2027-04-06"}, "end": {"date": "2027-04-07"},
        });
        let r = remote_of(&all_day);
        assert!(r.cancelled);
        assert_eq!(r.times, None);
    }

    #[test]
    fn a_key_file_must_belong_to_the_connection() {
        let file = serde_json::json!({
            "client_email": "sync@acme.iam.gserviceaccount.com",
            "private_key": "not a key",
        })
        .to_string();
        let e = Account::from_secret("other@acme.iam.gserviceaccount.com", &file).unwrap_err();
        assert!(e.to_string().contains("belongs to"), "{e}");
        let e = Account::from_secret("sync@acme.iam.gserviceaccount.com", &file).unwrap_err();
        assert!(e.to_string().contains("cannot be read"), "{e}");
    }

    #[test]
    fn a_token_is_for_one_key_and_one_organizer() {
        let a = Account {
            client_email: "sync@acme.iam.gserviceaccount.com".into(),
            private_key: "one".into(),
        };
        let b = Account {
            private_key: "two".into(),
            ..a.clone()
        };
        assert_ne!(
            token_key(&a, "jan@acme.test"),
            token_key(&b, "jan@acme.test")
        );
        assert_ne!(
            token_key(&a, "jan@acme.test"),
            token_key(&a, "els@acme.test")
        );
        assert_eq!(
            token_key(&a, "Jan@Acme.test"),
            token_key(&a, "jan@acme.test")
        );
    }
}
