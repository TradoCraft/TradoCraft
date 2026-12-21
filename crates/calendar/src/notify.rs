//! Mail to colleagues when a meeting they are invited to is created, changed or cancelled, in
//! their own language (the company's default when they have none), queued in the caller's
//! transaction. Outside people (contacts, free e-mail addresses), and colleagues who asked for
//! them, get an invitation with an iCalendar file instead (see [`crate::invites`]), whose text is
//! written here too. Nobody is mailed about what they did themselves, and a colleague who
//! switched the mail off in their calendar settings is not mailed.

use chrono::{DateTime, NaiveDate, Utc};
use sqlx::PgConnection;
use tradocraft_core::{mail, AppResult, Permission};
use uuid::Uuid;

use crate::people::{self, Person};
use crate::tz::to_local;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Invited,
    Changed,
    Cancelled,
    /// Shortly before it starts (sent by the worker, see `reminders`).
    Reminder,
}

/// What the mail is about.
#[derive(Clone, Copy)]
pub struct MeetingMail<'a> {
    pub title: &'a str,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub all_day: bool,
    pub location: &'a str,
    pub online_url: &'a str,
    pub organizer: &'a str,
    pub record_label: Option<&'a str>,
    /// The permission needed to read the linked record: recipients without it get the mail
    /// without [`Self::record_label`].
    pub record_permission: Option<Permission>,
    pub repeats: bool,
}

struct Texts {
    invited: &'static str,
    invited_line: &'static str,
    changed: &'static str,
    changed_line: &'static str,
    cancelled: &'static str,
    cancelled_line: &'static str,
    reminder: &'static str,
    reminder_line: &'static str,
    when: &'static str,
    place: &'static str,
    online: &'static str,
    about: &'static str,
    organizer: &'static str,
    repeats: &'static str,
    footer: &'static str,
    /// Under an invitation with an iCalendar file.
    answer: &'static str,
    /// Under a cancellation with an iCalendar file.
    remove: &'static str,
}

/// Subjects hold `{t}`, the title.
fn texts(lang: &str) -> Texts {
    match lang {
        "nl" => Texts {
            invited: "Uitnodiging: {t}",
            invited_line: "{who} nodigt u uit voor een afspraak.",
            changed: "Gewijzigd: {t}",
            changed_line: "{who} heeft een afspraak gewijzigd waarvoor u bent uitgenodigd.",
            cancelled: "Geannuleerd: {t}",
            cancelled_line: "{who} heeft een afspraak geannuleerd waarvoor u was uitgenodigd.",
            reminder: "Herinnering: {t}",
            reminder_line: "Een afspraak waarvoor u bent uitgenodigd begint zo.",
            when: "Wanneer",
            place: "Plaats",
            online: "Online",
            about: "Betreft",
            organizer: "Organisator",
            repeats: "Herhaalde afspraak: de tijd geldt voor de eerste keer.",
            footer: "Zet in de agenda-instellingen van de app de e-mails over afspraken uit om ze te stoppen.",
            answer: "Antwoord met Accepteren, Misschien of Weigeren in uw agendaprogramma; de bijlage invite.ics zet de afspraak in elke agenda.",
            remove: "Uw agendaprogramma haalt de afspraak met de bijlage uit uw agenda.",
        },
        "fr" => Texts {
            invited: "Invitation : {t}",
            invited_line: "{who} vous invite à une réunion.",
            changed: "Modifié : {t}",
            changed_line: "{who} a modifié une réunion à laquelle vous êtes invité.",
            cancelled: "Annulé : {t}",
            cancelled_line: "{who} a annulé une réunion à laquelle vous étiez invité.",
            reminder: "Rappel : {t}",
            reminder_line: "Une réunion à laquelle vous êtes invité commence bientôt.",
            when: "Quand",
            place: "Lieu",
            online: "En ligne",
            about: "Concerne",
            organizer: "Organisateur",
            repeats: "Réunion récurrente : l'horaire est celui de la première occurrence.",
            footer: "Pour ne plus recevoir ces e-mails, désactivez-les dans les paramètres de l'agenda de l'application.",
            answer: "Répondez par Accepter, Provisoire ou Refuser dans votre agenda ; la pièce jointe invite.ics ajoute la réunion à tout agenda.",
            remove: "Votre agenda retire la réunion grâce à la pièce jointe.",
        },
        "de" => Texts {
            invited: "Einladung: {t}",
            invited_line: "{who} lädt Sie zu einem Termin ein.",
            changed: "Geändert: {t}",
            changed_line: "{who} hat einen Termin geändert, zu dem Sie eingeladen sind.",
            cancelled: "Abgesagt: {t}",
            cancelled_line: "{who} hat einen Termin abgesagt, zu dem Sie eingeladen waren.",
            reminder: "Erinnerung: {t}",
            reminder_line: "Ein Termin, zu dem Sie eingeladen sind, beginnt gleich.",
            when: "Wann",
            place: "Ort",
            online: "Online",
            about: "Betrifft",
            organizer: "Organisator",
            repeats: "Wiederkehrender Termin: Die Zeit gilt für das erste Mal.",
            footer: "Um diese E-Mails abzuschalten, deaktivieren Sie sie in den Kalendereinstellungen der App.",
            answer: "Antworten Sie in Ihrem Kalenderprogramm mit Annehmen, Vorläufig oder Ablehnen; der Anhang invite.ics trägt den Termin in jeden Kalender ein.",
            remove: "Ihr Kalenderprogramm entfernt den Termin mit dem Anhang aus Ihrem Kalender.",
        },
        "es" => Texts {
            invited: "Invitación: {t}",
            invited_line: "{who} le invita a una reunión.",
            changed: "Modificada: {t}",
            changed_line: "{who} ha modificado una reunión a la que está invitado.",
            cancelled: "Cancelada: {t}",
            cancelled_line: "{who} ha cancelado una reunión a la que estaba invitado.",
            reminder: "Recordatorio: {t}",
            reminder_line: "Una reunión a la que está invitado empieza pronto.",
            when: "Cuándo",
            place: "Lugar",
            online: "En línea",
            about: "Sobre",
            organizer: "Organizador",
            repeats: "Reunión periódica: la hora es la de la primera vez.",
            footer: "Para dejar de recibir estos correos, desactívelos en los ajustes del calendario de la aplicación.",
            answer: "Responda con Aceptar, Quizás o Rechazar en su programa de calendario; el adjunto invite.ics añade la reunión a cualquier calendario.",
            remove: "Su programa de calendario quita la reunión con el adjunto.",
        },
        _ => Texts {
            invited: "Invitation: {t}",
            invited_line: "{who} invites you to a meeting.",
            changed: "Updated: {t}",
            changed_line: "{who} changed a meeting you are invited to.",
            cancelled: "Cancelled: {t}",
            cancelled_line: "{who} cancelled a meeting you were invited to.",
            reminder: "Reminder: {t}",
            reminder_line: "A meeting you are invited to starts soon.",
            when: "When",
            place: "Where",
            online: "Online",
            about: "About",
            organizer: "Organizer",
            repeats: "Repeating meeting: the time is that of the first occurrence.",
            footer: "To stop these e-mails, switch them off in the calendar settings of the app.",
            answer: "Answer with Accept, Maybe or Decline in your calendar program; the attachment invite.ics adds the meeting to any calendar.",
            remove: "Your calendar program removes the meeting with the attachment.",
        },
    }
}

/// "06/04/2027 09:00-10:00 (Europe/Brussels)" in the recipient's zone; days only for all-day.
pub(crate) fn when_text(m: &MeetingMail<'_>, tz: chrono_tz::Tz) -> String {
    let (s, e) = (to_local(tz, m.starts_at), to_local(tz, m.ends_at));
    if m.all_day {
        let last: NaiveDate = (e - chrono::Duration::seconds(1)).date().max(s.date());
        return if last == s.date() {
            s.format("%d/%m/%Y").to_string()
        } else {
            format!("{} - {}", s.format("%d/%m/%Y"), last.format("%d/%m/%Y"))
        };
    }
    let zone = tz.name();
    if s.date() == e.date() {
        format!(
            "{} {}-{} ({zone})",
            s.format("%d/%m/%Y"),
            s.format("%H:%M"),
            e.format("%H:%M")
        )
    } else {
        format!(
            "{} - {} ({zone})",
            s.format("%d/%m/%Y %H:%M"),
            e.format("%d/%m/%Y %H:%M")
        )
    }
}

pub(crate) fn render(kind: Kind, p: &Person, m: &MeetingMail<'_>, actor: &str) -> (String, String) {
    render_text(kind, &p.language, p.tz(), m, actor, Footer::Settings)
}

/// What ends a mail.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Footer {
    /// A colleague's notice: how to switch it off.
    Settings,
    /// An invitation with an iCalendar file: how to answer (or, for a cancellation, that the
    /// calendar program removes it). A colleague's also says how to switch the mail off.
    Invite { colleague: bool },
}

/// The subject and text of a meeting mail in `lang`, with times in `tz`.
pub(crate) fn render_text(
    kind: Kind,
    lang: &str,
    tz: chrono_tz::Tz,
    m: &MeetingMail<'_>,
    actor: &str,
    footer: Footer,
) -> (String, String) {
    let t = texts(lang);
    let (subject, line) = match kind {
        Kind::Invited => (t.invited, t.invited_line),
        Kind::Changed => (t.changed, t.changed_line),
        Kind::Cancelled => (t.cancelled, t.cancelled_line),
        Kind::Reminder => (t.reminder, t.reminder_line),
    };
    let mut body = format!("{}\n\n{}\n", line.replace("{who}", actor), m.title);
    body.push_str(&format!("{}: {}\n", t.when, when_text(m, tz)));
    if !m.location.is_empty() {
        body.push_str(&format!("{}: {}\n", t.place, m.location));
    }
    if !m.online_url.is_empty() {
        body.push_str(&format!("{}: {}\n", t.online, m.online_url));
    }
    if let Some(label) = m.record_label {
        body.push_str(&format!("{}: {label}\n", t.about));
    }
    body.push_str(&format!("{}: {}\n", t.organizer, m.organizer));
    if m.repeats {
        body.push_str(&format!("\n{}\n", t.repeats));
    }
    match footer {
        Footer::Settings => body.push_str(&format!("\n{}\n", t.footer)),
        Footer::Invite { colleague } => {
            let first = if kind == Kind::Cancelled {
                t.remove
            } else {
                t.answer
            };
            body.push_str(&format!("\n{first}\n"));
            if colleague {
                body.push_str(&format!("{}\n", t.footer));
            }
        }
    }
    (subject.replace("{t}", m.title), body)
}

/// Queues the mail for each of `recipients` who may read the calendar and wants it. `actor` is
/// the person who made the change; they are skipped. Returns the number of mails queued.
pub async fn send(
    conn: &mut PgConnection,
    company_id: Uuid,
    actor: Uuid,
    actor_name: &str,
    kind: Kind,
    meeting: &MeetingMail<'_>,
    recipients: &[Uuid],
) -> AppResult<usize> {
    let others: Vec<Uuid> = recipients.iter().copied().filter(|r| *r != actor).collect();
    if others.is_empty() {
        return Ok(0);
    }
    let mut sent = 0;
    for p in people::load_for_mail(conn, company_id, &others).await? {
        if !p.email_notifications || !p.as_user().can(Permission::CalendarRead) {
            continue;
        }
        // They get the invitation with the iCalendar file instead (ADR 0126).
        if p.invite_mails && kind != Kind::Reminder {
            continue;
        }
        let mut m = *meeting;
        if m.record_permission
            .is_some_and(|perm| !p.as_user().can(perm))
        {
            m.record_label = None;
        }
        let (subject, body) = render(kind, &p, &m, actor_name);
        mail::enqueue(conn, company_id, &p.email, &subject, &body).await?;
        sent += 1;
    }
    Ok(sent)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn utc(s: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(s).unwrap().with_timezone(&Utc)
    }

    fn meeting(all_day: bool, s: &str, e: &str) -> MeetingMail<'static> {
        MeetingMail {
            title: "Review",
            starts_at: utc(s),
            ends_at: utc(e),
            all_day,
            location: "",
            online_url: "",
            organizer: "Ann",
            record_label: None,
            record_permission: None,
            repeats: false,
        }
    }

    #[test]
    fn the_time_is_written_in_the_readers_zone() {
        let m = meeting(false, "2027-04-06T07:00:00Z", "2027-04-06T08:30:00Z");
        assert_eq!(
            when_text(&m, chrono_tz::Europe::Brussels),
            "06/04/2027 09:00-10:30 (Europe/Brussels)"
        );
        assert_eq!(
            when_text(&m, chrono_tz::America::New_York),
            "06/04/2027 03:00-04:30 (America/New_York)"
        );
    }

    #[test]
    fn an_all_day_meeting_names_its_days_and_the_end_is_the_last_day() {
        let tz = chrono_tz::Europe::Brussels;
        let m = meeting(true, "2027-04-05T22:00:00Z", "2027-04-07T22:00:00Z");
        assert_eq!(when_text(&m, tz), "06/04/2027 - 07/04/2027");
        let one = meeting(true, "2027-04-05T22:00:00Z", "2027-04-06T22:00:00Z");
        assert_eq!(when_text(&one, tz), "06/04/2027");
    }

    #[test]
    fn every_language_has_its_own_subject() {
        let subjects: Vec<&str> = ["en", "nl", "fr", "de", "es"]
            .into_iter()
            .map(|l| texts(l).invited)
            .collect();
        for (i, a) in subjects.iter().enumerate() {
            assert!(a.contains("{t}"));
            assert!(subjects.iter().skip(i + 1).all(|b| a != b));
        }
        assert_eq!(texts("xx").invited, texts("en").invited);
    }
}
