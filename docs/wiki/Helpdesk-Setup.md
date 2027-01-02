# Helpdesk setup

**Purpose:** set up the helpdesk once: teams, service levels, business hours, automatic rules, answer
templates, checklists, mailboxes and customer notices.

**Who can do it:** `helpdesk.admin`, held by the `admin` role only, for everything on this page except
prepared answers, which need `answers.write` (admin, sales_manager, support). The Helpdesk module
must be switched on ([[Users-Roles-and-Modules]]).

**Where:** web app, **Helpdesk**, then the sub-navigation: **Tickets**, **Settings & SLA**
(`/app/helpdesk/settings`), **Calendar** (`/app/helpdesk/calendar`), **Automation**
(`/app/helpdesk/automation`), **Reports**, **Prepared Answers** (`/app/helpdesk/answers`).
Flutter: Helpdesk, **Helpdesk settings**, with buttons for **Business hours** and **Automation rules**.

The Flutter app has the complete editors for teams, checklist templates and automation rules. The web
app shows what it can edit and notes where it is limited; see each section.

## Teams

A team is a queue. A ticket has at most one team and one owner (the person working on it). Teams are
retired (made inactive), never deleted.

**Where:** Flutter, Helpdesk settings, **Teams**, **New team**. The web app lists teams in pickers but
has **no screen to create or edit teams** (not documented yet for the web).

1. **Team name**, **Active**, and **Require checklist done before closing** (see Checklists below).
2. Pick the members and mark who is a **Lead**.
3. Save.

Leads and members matter for notices: when a first-response or resolution time runs out, staff are told
by e-mail: the owner and the team's leads; without an owner, all members of the team; without a team,
the company's administrators.

**General settings** (**Settings & SLA**, section **General**): **Default team** ("Default team for new
tickets", or "(None)") and **Enable CSAT surveys on ticket resolution**. With a default team, tickets from
e-mail, the portal, phone and manual entry start in it. With CSAT on, closing a ticket queues one
satisfaction survey with a "good" and a "bad" link to the portal. Addresses of robots, such as `noreply@`, get none. (It needs the portal address, see
[[Company-Settings]] and [[Customer-Portal-Setup]]). Save with **Save settings**.

## Service levels (SLA)

In **Settings & SLA**, section **SLA Policies**: one row per priority (low, normal, high, urgent) with
**First response (min)** and **Resolution (min)**. Defaults are urgent 1 h / 8 h, high 4 h / 24 h,
normal 8 h / 72 h, low 24 h / 120 h. **Save SLA policies**; the change applies to open tickets.

How the clock works:

- First response is the first outgoing e-mail reply or outgoing call; a ticket closed without any answer
  counts as answered when closed. Resolution is met when the ticket is closed.
- The clock stops while the ticket waits for the customer.
- A target is "at risk" when less than 25 % of its window is left.
- Internal tickets have no service level.
- With business hours configured (next section) the windows count business time only; without a
  calendar they count plain elapsed time.

## Business hours and holidays

**Where:** **Calendar**. Choose the scope: **Global default** (the company calendar) or one team. A team
without its own calendar uses the company's.

1. Tick **Business hours enabled**.
2. Set the **time zone** (IANA name, for example `Europe/Brussels`, the default).
3. For each weekday (1 = Monday ... 7 = Sunday) tick **Active** and set **Start** and **End**. One opening
   interval per day.
4. **Save calendar**. All open, non-internal tickets the change concerns are recalculated, which can make
   some tickets late at once.
5. **Holidays**: enter a date (YYYY-MM-DD) and a name, **Add holiday**; **Delete** removes one.

A team that has its own calendar observes its own holidays plus the company's holidays. A team cannot hold
holidays until it has a calendar of its own. Switching a calendar off keeps its settings. Background:
[ADR 0021](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0021-helpdesk-business-hours-automation-reporting.md).

## Automation rules

A rule runs when a ticket event happens, in the order of the list; a rule applies when all its conditions
match; later rules see the changes of earlier ones. A rule with **Stop on match** ends the run. Rules
run once per event and never trigger each other.

**Triggers:** a ticket is created; a ticket is updated by staff; the customer replies; a ticket is linked
(both tickets of a new link are evaluated, and a rule can be limited to link relations such as "Has child
in bundle", "Belongs to a bundle", "Related", "Duplicate of", "Has duplicate").

**Conditions** (all that are given must hold): priority, category, status, customer, customer language,
ticket language, channel (e-mail, portal, phone, manual, internal), subject contains, sender domain, tag,
team, owner empty or set, link relation.

**Actions:** set owner, set team, set priority, set category, add tag, set internal flag, **Send e-mail**
and **Apply checklist**.

- **Send e-mail**: recipient is the customer (never on internal tickets), the assignee, a team (every active
  member) or a fixed address. Write the **Subject** and message with the placeholders `{ticket_number}`,
  `{subject}`, `{customer}` and `{agent}` (a lower-case word in braces that is not one of them is refused
  when the rule is saved), or choose a **Template** (a prepared answer: its text in the ticket's language is
  sent, and every language it holds must have a subject). **At most one mail per ticket in (hours)** limits
  repeats (default 24, 1 to 2160) per rule and ticket. Over all rules together the customer of a ticket gets at most ten
  automatic mails an hour; a fixed address, the owner and the team get at most a hundred. That slows down two systems
  that keep answering each other. The mail is system mail, not part of the ticket
  thread, so put `{ticket_number}` in the text. Outside a live environment mail is written to files and
  never sent. Background:
  [ADR 0066](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0066-helpdesk-send-email-action.md).
- **Apply checklist**: adds a checklist template's items to the ticket, once per ticket and template.
  If the template has since been deleted or made inactive, the action is skipped quietly.

**Dry run** shows which rules would apply to a ticket and what they would change; nothing is changed.

**Where:** Flutter, **Automation rules**, **New rule** has all of this (**When**, **Conditions (all must
match)**, **Actions**, **Stop on match**, move up and down to order). The web **Automation** page lists rules
with their position, trigger and active state, can reorder and delete them, and has a **Dry run** form (ticket
id and trigger). Its **Create rule** form is basic: a rule name, the trigger, one action kind typed as text
(for example `add_tag`, `set_priority`, `set_category`, `set_team`, `set_owner` and `apply_checklist` with the id of
the team, user or checklist template, or `set_internal` with `true` or `false`)
and its value, and no conditions. It cannot make a Send e-mail action.
Use the Flutter app for anything beyond that.

## Prepared answers (reply templates)

One template model serves replies, internal notes, hand-overs and customer notices.

**Where:** **Prepared Answers** (needs `answers.write` to change; `helpdesk.read` to use).

1. **New answer**: **Code** (the shortcut, typed as `/code` in a reply), **Name**, **Category**, **Kind**
   (Reply, Internal note, Hand-over, Notice), **Keywords** (a ticket subject containing a keyword ranks the
   answer higher), **Active**.
2. For each language you want, write a **Subject** and **Text**. At least one language is needed, and a
   language with text needs a subject. The web editor has fixed slots for Dutch, French, English, German and
   Spanish; the Flutter editor offers the company's languages.
3. Click a placeholder to insert it. Available: `{{customer.name}}`, `{{contact.name}}`,
   `{{contact.first_name}}`, `{{contact.last_name}}`, `{{contact.salutation}}`, `{{ticket.number}}`,
   `{{ticket.subject}}`, `{{agent.name}}`, `{{team.name}}`, `{{company.name}}`, `{{quotation.number}}`,
   `{{quotation.revision}}`, `{{quotation.total}}`, `{{order.number}}`, `{{order.reference}}`; in Notice
   answers also `{{sla.first_response_deadline}}` and `{{sla.first_response_target}}`.
4. **Save**. An agent always reads and can edit the filled-in text before sending. Use the answer's team
   scope (Flutter) to keep a template to one team.

## SLA customer notices

By default the customer hears nothing about service levels. You can switch on two automatic mails:
an acknowledgement when a ticket is created, and a late notice when the first response is overdue.

**Where:** **Settings & SLA**, section **SLA Notices** (Flutter: a card on Helpdesk settings).

1. **Add rule**. Choose the **Team** (or "All teams") and **Priority** (or "All priorities"). The most
   specific rule for a ticket applies; **no rule means no notice**.
2. Tick **Send acknowledgement** and/or **Send breach notice**.
3. Optionally choose an **Acknowledgement template** and **Breach template** (prepared answers of kind
   Notice, active, and either for all teams or this team). "Built-in message" keeps the fixed text.
4. **Save SLA notices**.

Rules to know: only tickets from customers (channels e-mail and portal) get notices, not internal, merged
or split tickets and not tickets staff create by phone or manually; a notice goes to a valid address only
(not `noreply@`, `mailer-daemon@` and similar) and at most five notices per address per hour; each kind is
sent once per ticket; the late notice is sent only while the business is open; the language is the ticket's.
A rule switched on later also notifies tickets that are already late, once. Background:
[ADR 0064](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0064-helpdesk-sla-customer-notices.md).

## Checklists

A checklist template is a list of steps an agent ticks off on a ticket (for a return, an installation
question, a complaint).

**Where:** **Settings & SLA**, section **Checklist templates**. Web: **Template name** and **Items (one per
line)**, **Create template**; **Delete** removes one. Flutter: **New checklist template** also has **Team**,
**Category** and **Active**, which only describe where a template fits (nothing is applied automatically
because of them).

- Agents apply a template from the ticket, or an automation rule does (Apply checklist). A template is
  copied: later changes to it do not reach tickets that already have it.
- Switch on **Require checklist done before closing** on a team to refuse closing its tickets while an item
  is open (message `checklist_incomplete`). Merging a ticket into another bypasses the check.
- Checklists are internal; customers do not see them.

Background: [ADR 0093](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0093-helpdesk-ticket-checklists.md).

## Mailboxes

**Where:** **Settings & SLA**, section **Mailboxes**. The full procedure, including the Microsoft 365
registration, is in [[Mail-and-Mailboxes]].

The table shows **Name**, **Address**, **Kind**, **Active** and **Last status** ("OK" or the last error; it also
says when an e-mail had to be skipped, and the worker log then tells which one).
To add one: **Name**, **Address**, **Kind** (IMAP / SMTP or Microsoft Graph) and a **Secret ref**
(upper-case letters, digits and underscores). The password or client secret is never entered in the
app; whoever runs the server provides it as `MAILBOX_SECRET_<ref>` for the worker. IMAP/SMTP also
needs a **Username** (and optionally **IMAP host** and **SMTP host**); Graph needs **Tenant ID** and
**Client ID**. One mailbox per company can be the default; it carries system mail and replies on tickets
without a mailbox (set in the Flutter editor).

## Writing tools (spelling and grammar)

Agents can check spelling and grammar in the reply editor and open external writing sites. These are
**server settings, not Administration screens**: the integrator sets `LANGUAGETOOL_CHECK_URL`
(a self-hosted LanguageTool), optionally `GRAMMALECTE_CHECK_URL` (French only; then French uses
Grammalecte and other languages LanguageTool) and `WRITING_TOOLS_JSON` (the list of external sites;
default DeepL Write, `[]` switches the menu off). See [[Configuration-Reference]]. If neither checker
is configured, the check answers "The proofreading service is unavailable. Contact your TradoCraft
administrator." and agents need `helpdesk.write` to use any of it.

## Common problems

- **Customers get no acknowledgement.** There is no SLA notice rule matching the ticket, the ticket came
  in by phone or manually, or mail is not being sent (check the worker strip, see
  [[Audit-Trail-and-Worker-Health]]).
- **Tickets breach at once after saving the calendar.** Saving recalculates open tickets; check the
  hours and time zone.
- **A rule does nothing.** Check its trigger, conditions, and position; a rule above it with **Stop on
  match** may end the run. Use the dry run.
- **"checklist_incomplete" when closing.** The ticket's team requires its checklist to be done.
- **Mailbox shows an error under Last status.** See [[Mail-and-Mailboxes]].

Day-to-day work with tickets is in [[Helpdesk-Daily-Work]].
