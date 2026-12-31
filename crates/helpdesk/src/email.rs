//! Parsing incoming e-mail (RFC 5322) into the fields the helpdesk needs.

use mail_parser::{AddressList, MessageParser, PartKind};

#[derive(Debug, Clone, PartialEq)]
pub struct InboundEmail {
    /// Without angle brackets.
    pub message_id: Option<String>,
    /// In-Reply-To and References, without angle brackets, most recent last.
    pub references: Vec<String>,
    pub from_address: String,
    pub from_name: String,
    pub to: Vec<String>,
    pub cc: Vec<String>,
    pub subject: String,
    /// A machine-generated message or one requesting no automated response.
    pub auto_submitted: bool,
    /// Plain text body (HTML converted to text when there is no text part).
    pub body: String,
    /// Files attached to the message (name as sent, may be empty).
    pub attachments: Vec<InboundAttachment>,
    /// The receiving mail server says the From address failed its checks (the topmost
    /// `Authentication-Results`: DMARC failed, or SPF failed without a passing DKIM signature).
    /// A mail without that header counts as not failed: there is nothing to go on.
    pub sender_failed_check: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct InboundAttachment {
    pub filename: String,
    /// `type/subtype` in lower case, without parameters (`application/octet-stream` when absent).
    pub content_type: String,
    pub data: Vec<u8>,
}

impl InboundEmail {
    /// The iCalendar answer to an invitation (`text/calendar` with `METHOD:REPLY`) the mail
    /// carries, if any (ADR 0126).
    pub fn calendar_reply(&self) -> Option<&str> {
        self.attachments
            .iter()
            .filter(|a| {
                a.content_type == "text/calendar" || a.filename.to_lowercase().ends_with(".ics")
            })
            .filter_map(|a| std::str::from_utf8(&a.data).ok())
            .find(|text| is_calendar_reply(text))
    }
}

/// A calendar whose METHOD is REPLY (the line may be folded or in any case).
pub fn is_calendar_reply(text: &str) -> bool {
    let unfolded = text
        .replace("\r\n ", "")
        .replace("\r\n\t", "")
        .replace("\n ", "");
    unfolded.lines().any(|l| {
        let l = l.trim();
        // `get` and not slicing: the line may start with multi-byte characters.
        l.get(..7)
            .is_some_and(|m| m.eq_ignore_ascii_case("METHOD:"))
            && l[7..].trim().eq_ignore_ascii_case("REPLY")
    })
}

fn content_type_of(part: &mail_parser::MessagePart<'_>) -> String {
    part.content_type()
        .map(|c| match c.subtype() {
            Some(sub) => format!("{}/{}", c.ctype(), sub),
            None => c.ctype().to_string(),
        })
        .unwrap_or_else(|| "application/octet-stream".into())
        .to_ascii_lowercase()
}

fn addresses(a: Option<AddressList<'_>>) -> Vec<String> {
    a.into_iter()
        .flat_map(|list| list.mailboxes())
        .filter_map(|x| x.address())
        .map(|s| s.to_lowercase())
        .collect()
}

/// More than any real conversation refers to. Each one is looked up, and anyone can send a header
/// full of them.
const MAX_REFERENCES: usize = 100;

fn strip_brackets(s: &str) -> String {
    s.trim()
        .trim_start_matches('<')
        .trim_end_matches('>')
        .to_string()
}

fn auto_submitted_kind(value: &str) -> String {
    let mut kind = String::new();
    let mut comment_depth = 0;
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        match c {
            '(' => {
                if comment_depth == 0 {
                    kind.push(' ');
                }
                comment_depth += 1;
            }
            ')' if comment_depth > 0 => comment_depth -= 1,
            '\\' if comment_depth > 0 => {
                chars.next();
            }
            ';' if comment_depth == 0 => break,
            _ if comment_depth == 0 => kind.push(c),
            _ => {}
        }
    }
    kind
}

fn suppress_automatic_reply(name: &str, value: &str) -> bool {
    if name.eq_ignore_ascii_case("Auto-Submitted") {
        let kind = auto_submitted_kind(value);
        let kind = kind.trim();
        return !kind.is_empty() && !kind.eq_ignore_ascii_case("no");
    }
    if name.eq_ignore_ascii_case("Return-Path") {
        return value.trim() == "<>";
    }
    if name.eq_ignore_ascii_case("X-Auto-Response-Suppress") {
        return value.split(',').map(str::trim).any(|kind| {
            ["all", "autoreply", "oof"]
                .iter()
                .any(|token| kind.eq_ignore_ascii_case(token))
        });
    }
    if name.eq_ignore_ascii_case("Content-Type") {
        let mut parts = value.split(';');
        let mime_type = parts.next().unwrap_or_default().trim();
        if mime_type.eq_ignore_ascii_case("message/delivery-status")
            || mime_type.eq_ignore_ascii_case("message/global-delivery-status")
        {
            return true;
        }
        return mime_type.eq_ignore_ascii_case("multipart/report")
            && parts
                .filter_map(|part| part.split_once('='))
                .any(|(key, value)| {
                    key.trim().eq_ignore_ascii_case("report-type")
                        && [
                            "delivery-status",
                            "global-delivery-status",
                            "disposition-notification",
                        ]
                        .iter()
                        .any(|kind| value.trim().trim_matches('"').eq_ignore_ascii_case(kind))
                });
    }
    false
}

pub fn parse(raw: &[u8]) -> Option<InboundEmail> {
    let m = MessageParser::default().parse(raw)?;
    let from = m.from().and_then(|a| a.mailboxes().next());
    let mut references: Vec<String> = m
        .references()
        .into_iter()
        .flat_map(|list| list.iter())
        .map(strip_brackets)
        .collect();
    // The most recent ones are last.
    references.drain(..references.len().saturating_sub(MAX_REFERENCES));
    for r in m
        .in_reply_to()
        .into_iter()
        .flat_map(|list| list.iter())
        .take(MAX_REFERENCES)
    {
        let r = strip_brackets(r);
        if !references.contains(&r) {
            references.push(r);
        }
    }
    // Phones send text, picture, text as separate parts: all of it is the message.
    let mut body = join_parts(m.text_bodies().map(|b| b.into_owned()));
    if body.is_empty() {
        body = join_parts(m.html_bodies().map(|h| html_to_text(&h)));
    }
    let mut mail = InboundEmail {
        message_id: m.message_id().map(strip_brackets),
        references,
        from_address: from
            .and_then(|a| a.address())
            .unwrap_or_default()
            .to_lowercase(),
        from_name: from.and_then(|a| a.name()).unwrap_or_default().to_string(),
        to: addresses(m.to()),
        cc: addresses(m.cc()),
        subject: m.subject().unwrap_or_default().trim().to_string(),
        sender_failed_check: m
            .headers()
            .iter()
            .find(|h| h.raw_name().eq_ignore_ascii_case("Authentication-Results"))
            .and_then(|h| std::str::from_utf8(h.raw_value()).ok())
            .is_some_and(authentication_failed),
        auto_submitted: m.headers().iter().any(|header| {
            std::str::from_utf8(header.raw_value())
                .is_ok_and(|value| suppress_automatic_reply(header.raw_name(), value))
        }),
        body: body
            .replace("\r\n", "\n")
            .replace('\u{a0}', " ")
            .trim()
            .to_string(),
        attachments: {
            let attached: Vec<_> = m.attachments().collect();
            // The parser counts a picture between two texts as part of the body, not as an
            // attachment.
            let inline: Vec<_> = m
                .text_body()
                .filter(|p| {
                    !matches!(p.kind(), PartKind::Text | PartKind::Html)
                        && attached.iter().all(|a| a.id() != p.id())
                })
                .collect();
            let mut files: Vec<InboundAttachment> = attached
                .iter()
                .chain(&inline)
                .map(|a| InboundAttachment {
                    filename: a.attachment_name().unwrap_or_default().to_string(),
                    content_type: content_type_of(a),
                    data: a.decoded().into_owned(),
                })
                .collect();
            // A calendar part inside multipart/alternative is a body, not an attachment, for
            // the parser; keep it too, so an answer to an invitation is seen.
            for part in m.parts() {
                if part.is_multipart() || content_type_of(&part) != "text/calendar" {
                    continue;
                }
                let data = part.decoded().into_owned();
                // Only a calendar copy counts as the same part: the same bytes sent as an
                // attachment of another type would not be read as an answer.
                if !files
                    .iter()
                    .any(|f| f.content_type == "text/calendar" && f.data == data)
                {
                    files.push(InboundAttachment {
                        filename: part.attachment_name().unwrap_or_default().to_string(),
                        content_type: "text/calendar".into(),
                        data,
                    });
                }
            }
            files
        },
    };
    // PostgreSQL stores no NUL characters; the mail would fail on every pass.
    for s in [
        &mut mail.from_address,
        &mut mail.from_name,
        &mut mail.subject,
        &mut mail.body,
    ]
    .into_iter()
    .chain(&mut mail.message_id)
    .chain(&mut mail.references)
    .chain(&mut mail.to)
    .chain(&mut mail.cc)
    {
        s.retain(|c| c != '\0');
    }
    Some(mail)
}

/// The non-empty parts, with an empty line between them.
fn join_parts(parts: impl Iterator<Item = String>) -> String {
    parts
        .map(|p| p.trim().to_string())
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Whether an `Authentication-Results` value says the sender's address failed: DMARC failed, or
/// SPF failed and no DKIM signature passed. The header allows comments in parentheses and
/// spaces around `=` (RFC 8601), so `spf = fail (not permitted)` is read as `spf=fail`.
fn authentication_failed(value: &str) -> bool {
    let mut v = String::with_capacity(value.len());
    let mut depth = 0usize;
    let mut quoted = false;
    let mut escaped = false;
    for c in value.chars() {
        if escaped {
            escaped = false;
            if depth == 0 {
                v.push(c);
            }
            continue;
        }
        match c {
            '\\' if quoted || depth > 0 => escaped = true,
            '"' if depth == 0 => {
                quoted = !quoted;
                v.push(c);
            }
            '(' if !quoted => {
                depth += 1;
                // A comment separates words.
                v.push(' ');
            }
            ')' if !quoted && depth > 0 => depth -= 1,
            _ if depth == 0 => v.push(c.to_ascii_lowercase()),
            _ => {}
        }
    }
    let mut words: Vec<String> = Vec::new();
    let mut joining = false;
    for w in v.split(|c: char| c == ';' || c.is_whitespace()) {
        if w.is_empty() {
            continue;
        }
        // Glue `spf`, `=`, `fail` (or `spf=`, `fail`) back together.
        match words.last_mut() {
            Some(last) if joining || w.starts_with('=') => last.push_str(w),
            _ => words.push(w.to_string()),
        }
        joining = w.ends_with('=');
    }
    let has = |result: &str| words.iter().any(|w| w == result);
    has("dmarc=fail") || (has("spf=fail") && !has("dkim=pass"))
}

/// Very small HTML-to-text conversion for HTML-only mails: drops tags, keeps line breaks.
fn html_to_text(html: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    let mut tag = String::new();
    for c in html.chars() {
        match c {
            '<' => {
                in_tag = true;
                tag.clear();
            }
            '>' if in_tag => {
                in_tag = false;
                let t = tag.trim_start_matches('/').to_lowercase();
                if t.starts_with("br")
                    || t.starts_with("p")
                    || t.starts_with("div")
                    || t.starts_with("li")
                {
                    out.push('\n');
                }
            }
            _ if in_tag => tag.push(c),
            _ => out.push(c),
        }
    }
    out.replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
}

#[cfg(test)]
mod tests {
    #[test]
    fn authentication_results_are_read_with_comments_and_spaces() {
        use super::authentication_failed as failed;
        assert!(failed(
            "mx.example; spf=fail smtp.mailfrom=a.example; dkim=none; dmarc=fail"
        ));
        assert!(!failed("mx.example; spf=pass; dkim=pass; dmarc=pass"));
        assert!(failed(
            "mx.example; dmarc = fail (p=reject) header.from=a.example"
        ));
        assert!(failed(
            "mx.example; dmarc=(policy says no)fail header.from=a.example"
        ));
        assert!(failed("mx.example; spf= fail; dkim =none"));
        assert!(!failed(
            "mx.example; spf=fail; dkim = pass (good signature)"
        ));
        assert!(!failed(
            "mx.example; spf=pass (sender is not dmarc=fail) smtp.mailfrom=a.example"
        ));
        assert!(failed("mx.example; SPF=Fail (\\) dmarc=pass); DMARC=Fail"));
    }

    use super::*;

    /// What a phone sends when somebody puts a picture between two paragraphs.
    #[test]
    fn a_picture_between_two_texts_loses_nothing() {
        let raw = b"From: a@b.example\r\nSubject: x\r\nMIME-Version: 1.0\r\n\
Content-Type: multipart/mixed; boundary=q\r\n\r\n\
--q\r\nContent-Type: text/plain\r\n\r\nThis is leaking:\r\n\
--q\r\nContent-Type: image/jpeg; name=pump.jpg\r\nContent-Disposition: inline; filename=pump.jpg\r\n\
Content-Transfer-Encoding: base64\r\n\r\n/9j/4AAQ\r\n\
--q\r\nContent-Type: text/plain\r\n\r\nCan you come?\r\n--q--\r\n";
        let m = parse(raw).unwrap();
        assert_eq!(m.body, "This is leaking:\n\nCan you come?");
        assert_eq!(m.attachments.len(), 1);
        assert_eq!(m.attachments[0].filename, "pump.jpg");
        assert_eq!(m.attachments[0].content_type, "image/jpeg");
    }

    #[test]
    fn nul_characters_and_endless_references_are_dropped() {
        let many: String = (0..5_000).map(|n| format!("<r{n}@b.example> ")).collect();
        let raw = format!(
            "From: a@b.example\r\nSubject: x\r\nReferences: {many}\r\n\
Content-Type: text/plain\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\nbe=00fore\r\n"
        );
        let m = parse(raw.as_bytes()).unwrap();
        assert_eq!(m.body, "before");
        assert_eq!(m.references.len(), 100);
        assert_eq!(m.references.last().unwrap(), "r4999@b.example");
    }

    #[test]
    fn parses_a_reply() {
        let raw = b"From: Anna Peeters <Anna@Alpha.example>\r\n\
To: sales@example.com\r\n\
Cc: boss@alpha.example\r\n\
Subject: Re: Offerte Q2026-00001 [Ticket#T2026-00003]\r\n\
Message-ID: <abc123@alpha.example>\r\n\
In-Reply-To: <out-1@example.com>\r\n\
References: <first@example.com> <out-1@example.com>\r\n\
Content-Type: text/plain; charset=utf-8\r\n\
\r\n\
Akkoord, u mag leveren.\r\n";
        let e = parse(raw).unwrap();
        assert_eq!(e.from_address, "anna@alpha.example");
        assert_eq!(e.from_name, "Anna Peeters");
        assert_eq!(e.message_id.as_deref(), Some("abc123@alpha.example"));
        assert_eq!(e.references, vec!["first@example.com", "out-1@example.com"]);
        assert_eq!(e.cc, vec!["boss@alpha.example"]);
        assert_eq!(e.body, "Akkoord, u mag leveren.");
        assert!(!e.auto_submitted);
    }

    #[test]
    fn detects_automatic_replies_and_bounces_from_mime_headers() {
        for headers in [
            "Auto-Submitted: Auto-Replied",
            "Auto-Submitted:\r\n auto-generated; owner-email=\"office@example.com\"",
            "Return-Path: <>",
            "Content-Type: multipart/report;\r\n report-type=\"delivery-status\"; boundary=b",
            "Content-Type: message/delivery-status",
            "X-Auto-Response-Suppress: OOF, AutoReply",
        ] {
            let raw = format!("From: x@y.example\r\n{headers}\r\n\r\nMessage");
            assert!(parse(raw.as_bytes()).unwrap().auto_submitted, "{headers}");
        }
        for value in [
            "no; reason=manual",
            "no (manual)",
            r"(note; (nested \) comment)) NO (manual); reason=manual",
        ] {
            let raw = format!("From: x@y.example\r\nAuto-Submitted: {value}\r\n\r\nMessage");
            assert!(!parse(raw.as_bytes()).unwrap().auto_submitted, "{value}");
        }
    }

    #[test]
    fn attachments_are_extracted() {
        let raw = b"From: x@y.example\r\nSubject: Photo\r\nMIME-Version: 1.0\r\n\
Content-Type: multipart/mixed; boundary=\"b1\"\r\n\r\n\
--b1\r\nContent-Type: text/plain\r\n\r\nSee attached\r\n\
--b1\r\nContent-Type: application/pdf; name=\"plan.pdf\"\r\n\
Content-Disposition: attachment; filename=\"plan.pdf\"\r\n\
Content-Transfer-Encoding: base64\r\n\r\nJVBERi0xLjQK\r\n--b1--\r\n";
        let e = parse(raw).unwrap();
        assert_eq!(e.body, "See attached");
        assert_eq!(e.attachments.len(), 1);
        assert_eq!(e.attachments[0].filename, "plan.pdf");
        assert_eq!(e.attachments[0].content_type, "application/pdf");
        assert!(e.calendar_reply().is_none());
        assert_eq!(e.attachments[0].data, b"%PDF-1.4\n");
    }

    #[test]
    fn html_only_mail_becomes_text() {
        let raw = b"From: x@y.example\r\nSubject: Hi\r\nContent-Type: text/html\r\n\r\n<p>Hello&nbsp;there</p><p>Second</p>";
        assert_eq!(parse(raw).unwrap().body, "Hello there\nSecond");
    }

    /// As Outlook answers an invitation: the calendar part is an alternative of the text.
    const OUTLOOK_REPLY: &[u8] = b"From: Jan <jan@alpha.example>\r\nTo: office@example.com\r\n\
Subject: Accepted: Review\r\nMIME-Version: 1.0\r\n\
Content-Type: multipart/alternative; boundary=\"b1\"\r\n\r\n\
--b1\r\nContent-Type: text/plain; charset=utf-8\r\n\r\nSee you there\r\n\
--b1\r\nContent-Type: text/calendar; charset=\"utf-8\"; method=REPLY\r\n\
Content-Transfer-Encoding: base64\r\n\r\n\
QkVHSU46VkNBTEVOREFSDQpNRVRIT0Q6UkVQTFkNClZFUlNJT046Mi4wDQpCRUdJTjpWRVZFTlQNClVJRDp4QHRyYWRvY3JhZnQNCkVORDpWRVZFTlQNCkVORDpWQ0FMRU5EQVINCg==\r\n\
--b1--\r\n";

    #[test]
    fn a_calendar_answer_is_kept_with_its_type_and_recognised() {
        let e = parse(OUTLOOK_REPLY).unwrap();
        assert_eq!(e.body, "See you there");
        let cal: Vec<_> = e
            .attachments
            .iter()
            .filter(|a| a.content_type == "text/calendar")
            .collect();
        assert_eq!(cal.len(), 1, "{:?}", e.attachments);
        let reply = e.calendar_reply().unwrap();
        assert!(reply.contains("UID:x@tradocraft"));
        // An invitation is not an answer.
        assert!(!is_calendar_reply(
            "BEGIN:VCALENDAR\r\nMETHOD:REQUEST\r\nEND:VCALENDAR"
        ));
        assert!(is_calendar_reply(
            "BEGIN:VCALENDAR\r\nmethod:reply\r\nEND:VCALENDAR"
        ));
        assert!(is_calendar_reply(
            "BEGIN:VCALENDAR\r\nMETH\r\n OD:REPLY\r\nEND:VCALENDAR"
        ));
        // Lines starting with multi-byte characters are no reason to stop.
        assert!(!is_calendar_reply(
            "BEGIN:VCALENDAR\r\néééé\r\nEND:VCALENDAR"
        ));
        assert!(is_calendar_reply("éééé\r\nMETHOD:REPLY"));
    }

    #[test]
    fn a_calendar_part_is_kept_when_the_same_bytes_come_as_another_attachment() {
        let ics = "BEGIN:VCALENDAR\r\nMETHOD:REPLY\r\nBEGIN:VEVENT\r\nUID:y@tradocraft\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
        let raw = format!(
            "From: a@b.example\r\nTo: s@x.example\r\nSubject: x\r\nMIME-Version: 1.0\r\n\
Content-Type: multipart/mixed; boundary=\"m\"\r\n\r\n--m\r\n\
Content-Type: application/octet-stream\r\n\
Content-Disposition: attachment\r\n\r\n{ics}--m\r\n\
Content-Type: text/calendar; method=REPLY\r\n\r\n{ics}--m--\r\n"
        );
        let e = parse(raw.as_bytes()).unwrap();
        assert!(e.calendar_reply().is_some(), "{:?}", e.attachments);
    }

    #[test]
    fn the_receiving_servers_verdict_on_the_sender_is_read() {
        let mail = |headers: &str| {
            parse(format!("{headers}From: a@b.example\r\nSubject: x\r\n\r\nHi\r\n").as_bytes())
                .unwrap()
                .sender_failed_check
        };
        assert!(!mail(""));
        assert!(!mail(
            "Authentication-Results: mx; spf=pass; dkim=pass; dmarc=pass\r\n"
        ));
        assert!(mail(
            "Authentication-Results: mx; spf=pass; dkim=fail; dmarc=fail\r\n"
        ));
        assert!(mail("Authentication-Results: mx; spf=fail; dkim=none\r\n"));
        assert!(!mail("Authentication-Results: mx; spf=fail; dkim=pass\r\n"));
        // Only the topmost one, added by the receiving server, counts.
        assert!(!mail(
            "Authentication-Results: mx; dmarc=pass\r\nAuthentication-Results: forged; dmarc=fail\r\n"
        ));
    }
}
