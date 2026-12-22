//! The Peppol access point that hands our electronic invoices to the network (ADR 0134).
//!
//! What matters about an answer is not whether it is an error but what it says about the invoice:
//! it was taken, it was refused, it certainly did not go out, or nobody knows. Only the last one is
//! dangerous, because sending again could give the customer the invoice twice. So everything that is
//! not clearly one of the first three is [`SendOutcome::Unknown`].

use std::future::Future;
use std::time::Duration;

use chrono::{DateTime, Utc};
use serde_json::{json, Value};
use uuid::Uuid;

/// Whose account at the provider, and its secret.
#[derive(Clone, PartialEq, Eq)]
pub struct Account {
    /// The provider's own id of our company.
    pub company_id: String,
    /// `<key>:<secret>`.
    pub secret: String,
}

impl std::fmt::Debug for Account {
    // Never the secret.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Account")
            .field("company_id", &self.company_id)
            .finish_non_exhaustive()
    }
}

/// An invoice to hand over.
#[derive(Debug, Clone, Copy)]
pub struct Parcel<'a> {
    /// The same for every attempt, so that the provider recognizes a repeated one.
    pub key: Uuid,
    pub recipient_id: &'a str,
    pub xml: &'a str,
}

/// What to look for when an answer was lost.
#[derive(Debug, Clone)]
pub struct Search<'a> {
    /// The number of the invoice or credit note.
    pub number: &'a str,
    pub recipient_id: &'a str,
    /// Only what was handed over since then.
    pub since: DateTime<Utc>,
    /// Documents of earlier attempts that were refused or rejected: they carry the same number.
    pub known: &'a [String],
}

/// How far a document is that the provider has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Progress {
    /// On its way.
    Pending,
    /// The customer's access point has it. That does not say that the customer accepts it.
    Delivered,
    /// It did not arrive and will not.
    Rejected { code: String, message: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Handed {
    /// The provider's id of the document.
    pub id: String,
    pub progress: Progress,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SendOutcome {
    Accepted(Handed),
    /// Refused because of the document or the recipient. Nothing went out.
    Refused {
        code: String,
        message: String,
    },
    /// Nothing went out, and trying again can help.
    NotSent {
        message: String,
        /// Not before this long.
        retry_after: Option<Duration>,
        /// The account is the problem, so every other invoice fails too.
        account: bool,
    },
    /// It may have gone out.
    Unknown {
        message: String,
    },
}

/// A provider. The worker is the only one that talks to it.
pub trait AccessPoint: Sync {
    /// The server the secret is sent to.
    fn host(&self) -> &str;
    /// How long after the first attempt the provider surely still knows its key.
    fn key_lifetime(&self) -> Duration;
    /// Whether the account works and belongs to the company with this Peppol address.
    fn check(
        &self,
        account: &Account,
        seller_id: &str,
        test_account: bool,
    ) -> impl Future<Output = anyhow::Result<()>> + Send;
    /// Whether the account's company has this Peppol address.
    fn has_address(
        &self,
        account: &Account,
        address: &str,
    ) -> impl Future<Output = anyhow::Result<bool>> + Send;
    fn send(
        &self,
        account: &Account,
        parcel: Parcel<'_>,
    ) -> impl Future<Output = SendOutcome> + Send;
    fn progress(
        &self,
        account: &Account,
        id: &str,
    ) -> impl Future<Output = anyhow::Result<Progress>> + Send;
    /// Looks a document up that was handed over without an answer.
    fn find(
        &self,
        account: &Account,
        search: Search<'_>,
    ) -> impl Future<Output = anyhow::Result<Option<Handed>>> + Send;
}

const RECOMMAND_URL: &str = "https://app.recommand.eu/api/v1";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const MAX_ANSWER_BYTES: usize = 8 * 1024 * 1024;
const PAGE: usize = 100;

/// Recommand (<https://recommand.eu>), written after its published source code.
#[derive(Clone)]
pub struct Recommand {
    http: reqwest::Client,
    url: String,
    host: String,
}

impl Default for Recommand {
    fn default() -> Self {
        Self::with_url(RECOMMAND_URL, REQUEST_TIMEOUT)
    }
}

impl Recommand {
    /// For tests: another address and time limit.
    pub fn with_url(url: &str, timeout: Duration) -> Self {
        let url = url.trim_end_matches('/').to_string();
        let host = url
            .split_once("://")
            .map_or(url.as_str(), |(_, rest)| rest)
            .split(['/', ':'])
            .next()
            .unwrap_or_default()
            .to_string();
        Self {
            http: reqwest::Client::builder()
                .timeout(timeout)
                .connect_timeout(CONNECT_TIMEOUT)
                // A redirect would carry the secret and the invoice to another server.
                .redirect(reqwest::redirect::Policy::none())
                .build()
                .expect("the HTTP client builds"),
            url,
            host,
        }
    }

    fn request(
        &self,
        account: &Account,
        method: reqwest::Method,
        path: &str,
    ) -> reqwest::RequestBuilder {
        let (key, secret) = account
            .secret
            .split_once(':')
            .unwrap_or((account.secret.as_str(), ""));
        self.http
            .request(method, format!("{}/{path}", self.url))
            .basic_auth(key.trim(), Some(secret.trim()))
    }

    /// Whether the key belongs to a playground. Recommand answers 404 for any other team.
    async fn is_playground(&self, account: &Account) -> anyhow::Result<bool> {
        let what = "reading the kind of account at Recommand";
        let response = self
            .request(account, reqwest::Method::GET, "playgrounds/current")
            .send()
            .await
            .map_err(|e| anyhow::anyhow!("{what}: {}", plain(&e)))?;
        let status = response.status();
        let body = read(response)
            .await
            .map_err(|e| anyhow::anyhow!("{what}: {e}"))?;
        match (
            status.as_u16(),
            body["playground"]["isPlayground"].as_bool(),
        ) {
            (200, Some(is)) => Ok(is),
            (404, _) => Ok(false),
            _ => anyhow::bail!("{what}: {}", said(status.as_u16(), &body)),
        }
    }

    async fn company(&self, account: &Account) -> anyhow::Result<Value> {
        let path = format!("companies/{}", account.company_id);
        let mut body = self
            .get(
                self.request(account, reqwest::Method::GET, &path),
                "reading the company at Recommand",
            )
            .await?;
        let company = body["company"].take();
        anyhow::ensure!(
            company["id"].as_str() == Some(account.company_id.as_str()),
            "Recommand does not know a company {}",
            account.company_id
        );
        Ok(company)
    }

    /// Any address other than a Belgian enterprise or VAT number has to be registered there.
    async fn registered(
        &self,
        account: &Account,
        company: &Value,
        address: &str,
    ) -> anyhow::Result<bool> {
        if is_belgian_number_of(company, address) {
            return Ok(true);
        }
        let path = format!("companies/{}/identifiers", account.company_id);
        let body = self
            .get(
                self.request(account, reqwest::Method::GET, &path),
                "reading the Peppol addresses of the company at Recommand",
            )
            .await?;
        Ok(body["identifiers"].as_array().is_some_and(|all| {
            all.iter().any(|i| {
                let part = |field: &str| i[field].as_str().unwrap_or_default().to_owned();
                format!("{}:{}", part("scheme"), part("identifier")).eq_ignore_ascii_case(address)
            })
        }))
    }

    async fn get(&self, request: reqwest::RequestBuilder, what: &str) -> anyhow::Result<Value> {
        let response = request
            .send()
            .await
            .map_err(|e| anyhow::anyhow!("{what}: {}", plain(&e)))?;
        let status = response.status();
        let body = read(response)
            .await
            .map_err(|e| anyhow::anyhow!("{what}: {e}"))?;
        if !status.is_success() || body["success"] == json!(false) {
            anyhow::bail!("{what}: {}", said(status.as_u16(), &body));
        }
        Ok(body)
    }
}

impl AccessPoint for Recommand {
    fn host(&self) -> &str {
        &self.host
    }

    /// Recommand does not publish how long it keeps a key, so this stays far below the day that is
    /// usual. After it, a lost invoice is only looked up, never sent again by itself.
    fn key_lifetime(&self) -> Duration {
        Duration::from_secs(3600)
    }

    async fn check(
        &self,
        account: &Account,
        seller_id: &str,
        test_account: bool,
    ) -> anyhow::Result<()> {
        // Another company's account would send our invoices in its name.
        let company = self.company(account).await?;
        let ours = self.registered(account, &company, seller_id).await?;
        anyhow::ensure!(
            ours,
            "the company at Recommand is {}, not the one with Peppol address {seller_id}",
            company["name"].as_str().unwrap_or("another one")
        );
        let is_test = self.is_playground(account).await?;
        anyhow::ensure!(
            is_test == test_account,
            if is_test {
                "this is a test account (playground) at Recommand, not a real one"
            } else {
                "this is a real account at Recommand, not a test account (playground)"
            }
        );
        Ok(())
    }

    async fn has_address(&self, account: &Account, address: &str) -> anyhow::Result<bool> {
        let company = self.company(account).await?;
        self.registered(account, &company, address).await
    }

    async fn send(&self, account: &Account, parcel: Parcel<'_>) -> SendOutcome {
        let request = self
            .request(
                account,
                reqwest::Method::POST,
                &format!("{}/send", account.company_id),
            )
            .header("Idempotency-Key", parcel.key.to_string())
            .json(&json!({
                "recipient": parcel.recipient_id,
                "documentType": "xml",
                "document": parcel.xml,
            }));
        let response = match request.send().await {
            Ok(r) => r,
            // Without a connection the invoice cannot have arrived.
            Err(e) if e.is_connect() || e.is_builder() => {
                return SendOutcome::NotSent {
                    message: plain(&e),
                    retry_after: None,
                    account: false,
                };
            }
            Err(e) => return SendOutcome::Unknown { message: plain(&e) },
        };
        let status = response.status().as_u16();
        let retry_after = response
            .headers()
            .get(reqwest::header::RETRY_AFTER)
            .and_then(|v| v.to_str().ok()?.trim().parse().ok())
            .map(Duration::from_secs);
        match read(response).await {
            Ok(body) => sent(status, retry_after, &body),
            Err(message) => SendOutcome::Unknown { message },
        }
    }

    async fn progress(&self, account: &Account, id: &str) -> anyhow::Result<Progress> {
        let body = self
            .get(
                self.request(account, reqwest::Method::GET, &format!("documents/{id}")),
                "reading the document at Recommand",
            )
            .await?;
        anyhow::ensure!(
            body["document"]["id"].as_str() == Some(id),
            "Recommand does not know document {id}"
        );
        Ok(progress(&body["document"]))
    }

    async fn find(&self, account: &Account, search: Search<'_>) -> anyhow::Result<Option<Handed>> {
        let since = search
            .since
            .to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
        let limit = PAGE.to_string();
        let request = self
            .request(account, reqwest::Method::GET, "documents")
            .query(&[
                ("companyId", account.company_id.as_str()),
                ("direction", "outgoing"),
                ("search", search.number),
                ("from", since.as_str()),
                ("limit", limit.as_str()),
                ("excludeAttachments", "true"),
            ]);
        let body = self
            .get(request, "looking the document up at Recommand")
            .await?;
        let documents = body["documents"]
            .as_array()
            .ok_or_else(|| anyhow::anyhow!("Recommand sent no list of documents"))?;
        let found = documents.iter().find_map(|d| {
            let id = d["id"].as_str()?;
            let parsed = &d["parsed"];
            let number = parsed["invoiceNumber"]
                .as_str()
                .or_else(|| parsed["creditNoteNumber"].as_str());
            (number == Some(search.number)
                && d["receiverId"].as_str() == Some(search.recipient_id)
                && !search.known.iter().any(|k| k == id))
            .then(|| Handed {
                id: id.to_string(),
                progress: progress(d),
            })
        });
        // "Not found" allows sending again, so it must cover everything.
        anyhow::ensure!(
            found.is_some() || documents.len() < PAGE,
            "too many documents at Recommand match {}",
            search.number
        );
        Ok(found)
    }
}

/// What Recommand's answer to a send says about the invoice.
fn sent(status: u16, retry_after: Option<Duration>, body: &Value) -> SendOutcome {
    let message = said(status, body);
    let not_sent = |account| SendOutcome::NotSent {
        message: message.clone(),
        retry_after,
        account,
    };
    match status {
        200..=299 => match body["id"].as_str() {
            Some(id) if !id.is_empty() && body["success"] != json!(false) => {
                SendOutcome::Accepted(Handed {
                    id: id.to_string(),
                    progress: progress(body),
                })
            }
            _ => SendOutcome::Unknown { message },
        },
        // The account: a wrong or limited key, no subscription, an unknown company.
        401..=404 => not_sent(true),
        429 => not_sent(false),
        // Recommand answers 500 itself only when it failed before anything went out. A 500 of a
        // server in between has no such body.
        500 if body["success"] == json!(false) => not_sent(false),
        400 => SendOutcome::Refused {
            code: "refused".into(),
            message,
        },
        // `outcomeUnknown` is on every 422 of a failed send. Without it, it is a key that was used
        // for something else, which must not happen and says nothing about the invoice.
        422 if body["outcomeUnknown"] == json!(false) => SendOutcome::Refused {
            code: body["deliveryFailure"]["category"]
                .as_str()
                .unwrap_or("refused")
                .to_string(),
            message,
        },
        _ => SendOutcome::Unknown { message },
    }
}

/// Where the Peppol delivery of a document stands. We never ask for e-mail, so other channels do
/// not count.
fn progress(document: &Value) -> Progress {
    let delivery = document["deliveries"]
        .as_array()
        .and_then(|all| all.iter().rev().find(|d| d["channel"] == json!("peppol")));
    let status = match delivery {
        Some(d) => &d["status"],
        None => &document["deliveryStatus"],
    };
    match status.as_str() {
        Some("delivered") => Progress::Delivered,
        Some("failed") => {
            let failure = delivery.map_or(&Value::Null, |d| &d["failure"]);
            Progress::Rejected {
                code: failure["category"].as_str().unwrap_or("other").to_string(),
                message: short(
                    failure["message"]
                        .as_str()
                        .unwrap_or("the invoice did not arrive"),
                ),
            }
        }
        _ => Progress::Pending,
    }
}

async fn read(mut response: reqwest::Response) -> Result<Value, String> {
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|e| plain(&e))? {
        if bytes.len() + chunk.len() > MAX_ANSWER_BYTES {
            return Err("the answer is too large".into());
        }
        bytes.extend_from_slice(&chunk);
    }
    // A page of a server in between is not JSON; the status then has to do.
    Ok(serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

/// The provider's own words for an error: a text, a list, or a list per field.
fn said(status: u16, body: &Value) -> String {
    fn collect(v: &Value, into: &mut Vec<String>) {
        match v {
            Value::String(s) if !s.is_empty() => into.push(s.clone()),
            Value::Array(items) => items.iter().for_each(|i| collect(i, into)),
            Value::Object(fields) => fields.values().for_each(|f| collect(f, into)),
            _ => {}
        }
    }
    let mut words = Vec::new();
    collect(&body["errors"], &mut words);
    collect(&body["message"], &mut words);
    if words.is_empty() {
        return format!("the access point answered with status {status}");
    }
    short(&format!("{} (status {status})", words.join("; ")))
}

/// A failed call without its address, which is of no use to a person.
fn plain(e: &reqwest::Error) -> String {
    if e.is_connect() {
        "no connection to the access point".into()
    } else if e.is_timeout() {
        "the access point did not answer in time".into()
    } else {
        "the connection to the access point was lost".into()
    }
}

fn short(text: &str) -> String {
    text.chars().take(500).collect()
}

/// Whether a Peppol address is the Belgian enterprise number (`0208`) or VAT number (`9925`) of the
/// company. The same digits under another scheme or of another country are another company.
fn is_belgian_number_of(company: &Value, address: &str) -> bool {
    let Some(("0208" | "9925", ours)) = address.split_once(':') else {
        return false;
    };
    let enterprise = company["enterpriseNumber"].as_str().filter(|_| {
        matches!(
            company["enterpriseNumberScheme"].as_str(),
            None | Some("0208")
        )
    });
    let vat = company["vatNumber"]
        .as_str()
        .filter(|v| v.trim().to_ascii_uppercase().starts_with("BE"));
    let ours = digits(ours);
    !ours.is_empty()
        && [enterprise, vat]
            .into_iter()
            .flatten()
            .any(|theirs| digits(theirs) == ours)
}

fn digits(text: &str) -> String {
    text.chars().filter(char::is_ascii_digit).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn outcome(status: u16, body: Value) -> SendOutcome {
        sent(status, None, &body)
    }

    #[test]
    fn only_a_clear_answer_allows_sending_again() {
        let unknown = |status, body: Value| {
            assert!(
                matches!(outcome(status, body.clone()), SendOutcome::Unknown { .. }),
                "{status} {body}"
            );
        };
        unknown(200, json!({ "success": true }));
        unknown(200, Value::Null);
        unknown(302, Value::Null);
        unknown(
            409,
            json!({ "success": false, "code": "idempotency_in_progress" }),
        );
        unknown(
            422,
            json!({ "success": false, "code": "idempotency_conflict" }),
        );
        unknown(422, json!({ "success": false, "outcomeUnknown": true }));
        unknown(500, Value::Null);
        unknown(502, json!({ "success": false }));
        unknown(504, Value::Null);

        for (status, account) in [(401, true), (403, true), (404, true), (429, false)] {
            assert!(matches!(
                outcome(status, Value::Null),
                SendOutcome::NotSent { account: a, .. } if a == account
            ));
        }
        assert!(matches!(
            outcome(
                500,
                json!({ "success": false, "errors": { "root": ["x"] } })
            ),
            SendOutcome::NotSent { account: false, .. }
        ));
    }

    #[test]
    fn a_refusal_keeps_its_reason() {
        assert_eq!(
            outcome(
                422,
                json!({ "success": false, "errors": { "root": ["Not registered."] }, "outcomeUnknown": false,
                        "deliveryFailure": { "channel": "peppol", "category": "recipient_not_found" } })
            ),
            SendOutcome::Refused {
                code: "recipient_not_found".into(),
                message: "Not registered. (status 422)".into()
            }
        );
        assert!(matches!(
            outcome(
                400,
                json!({ "success": false, "errors": { "document": ["BR-1"] } })
            ),
            SendOutcome::Refused { .. }
        ));
    }

    #[test]
    fn the_peppol_delivery_counts() {
        let d = |status: &str| {
            json!({ "id": "doc_1", "success": true, "deliveryStatus": "delivered", "deliveries": [
                { "channel": "email", "status": "delivered" },
                { "channel": "peppol", "status": status, "failure": { "category": "transport", "message": "gone" } } ] })
        };
        assert_eq!(progress(&d("pending")), Progress::Pending);
        assert_eq!(progress(&d("delivered")), Progress::Delivered);
        assert_eq!(
            outcome(200, d("failed")),
            SendOutcome::Accepted(Handed {
                id: "doc_1".into(),
                progress: Progress::Rejected {
                    code: "transport".into(),
                    message: "gone".into()
                }
            })
        );
        assert_eq!(
            progress(&json!({ "deliveryStatus": null })),
            Progress::Pending
        );
    }

    #[test]
    fn the_secret_goes_to_one_host_and_is_never_printed() {
        assert_eq!(Recommand::default().host(), "app.recommand.eu");
        let account = Account {
            company_id: "c_1".into(),
            secret: "key:hush".into(),
        };
        assert!(!format!("{account:?}").contains("hush"));
    }

    #[test]
    fn the_same_digits_under_another_scheme_are_another_company() {
        let ours = json!({ "enterpriseNumber": "0403170701", "vatNumber": "BE0403170701" });
        for address in ["0208:0403170701", "9925:BE0403170701"] {
            assert!(is_belgian_number_of(&ours, address), "{address}");
        }
        for address in [
            "9944:NL0403170701",
            "0088:0403170701",
            "0208:0123456749",
            "0208:",
        ] {
            assert!(!is_belgian_number_of(&ours, address), "{address}");
        }
        let dutch = json!({ "enterpriseNumberScheme": "0106", "enterpriseNumber": "0403170701",
                            "vatNumber": "NL0403170701" });
        assert!(!is_belgian_number_of(&dutch, "0208:0403170701"));
    }
}
