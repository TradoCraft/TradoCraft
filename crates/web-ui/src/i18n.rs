//! Interface texts of the web UI at runtime (ADR 0101). The English texts stay in the code;
//! [`tr`] looks a key up in the catalogue of the chosen interface language (the `web` domain
//! of `core.translations`, uploaded by an administrator) and falls back to the English text.
//! [`source_catalogue`] lists every key with its English text: the template a translator gets.

use std::collections::{BTreeMap, HashMap};

use leptos::prelude::*;

use crate::components::async_ops::{set_alive, spawn_api};
use crate::components::shell::nav_source_texts;
use crate::state::AppContext;

/// Texts used through [`tr`] outside the navigation: `(key, English)`.
pub const SOURCE: &[(&str, &str)] = &[
    ("shell.tutorial", "Tutorial"),
    ("shell.light_mode", "Light mode"),
    ("shell.dark_mode", "Dark mode"),
    ("shell.sign_out", "Sign out"),
    ("shell.sign_out_everywhere", "Sign out everywhere"),
    (
        "shell.sign_out_everywhere_confirm",
        "Sign out on every device and browser where you are signed in now, this one included? \
         To go on working somewhere, sign in there again.",
    ),
    (
        "shell.sign_out_everywhere_failed",
        "Could not confirm signing out everywhere:",
    ),
    ("shell.no_answer", "The server did not answer in time."),
    ("shell.cancel", "Cancel"),
    ("shell.interface_language", "Interface language"),
    ("shell.search", "Search"),
    ("shell.inbox", "Inbox"),
    ("shell.menu", "Menu"),
    (
        "banner.worker_never_seen",
        "No background worker heartbeat has been recorded yet — outbound and inbound e-mail are paused.",
    ),
    ("customers.mobile", "Mobile"),
    ("customers.fax", "Fax"),
    ("customers.website", "Website"),
    ("customers.delivery_address", "Delivery address"),
    ("customers.delivery_same", "Same as the main address"),
    ("customers.street", "Street"),
    ("customers.postal_code", "Postal code"),
    ("customers.city", "City"),
    ("customers.country", "Country"),
    ("customers.blocked", "Blocked"),
    ("customers.blocked_lower", "blocked"),
    ("customers.blocked_yes", "Yes"),
    ("customers.not_blocked", "No"),
    ("customers.blocked_help", "No new quotations or orders. Existing documents stay available."),
    ("customers.blocked_reason", "Reason for blocking"),
    ("customers.blocked_filter", "Blocked"),
    ("customers.blocked_all", "Blocked or not"),
    ("customers.blocked_only", "Blocked only"),
    ("customers.not_blocked_only", "Not blocked only"),
    ("customers.group_blocked", "Group by blocked"),
    ("customers.err.website_long", "Website is at most 200 characters."),
    ("customers.err.mobile_long", "Mobile is at most 50 characters."),
    ("customers.err.fax_long", "Fax is at most 50 characters."),
    ("customers.err.reason_long", "The reason is at most 500 characters."),
    ("customers.err.delivery_street_long", "Street is at most 200 characters."),
    ("customers.err.delivery_postal_long", "Postal code is at most 30 characters."),
    ("customers.err.delivery_city_long", "City is at most 100 characters."),
    ("customers.err.delivery_country_required", "A delivery country is required when a delivery address is given."),
    ("customers.err.delivery_country_code", "Delivery country must be a 2-letter ISO code (e.g. BE)."),
    ("calendar.kind_meeting", "Meeting"),
    ("calendar.busy", "Busy"),
    ("calendar.kind_job", "Field job"),
    ("calendar.kind_activity", "Activity"),
    ("calendar.kind_absence", "Absence"),
    ("calendar.resp_needs_action", "No answer yet"),
    ("calendar.resp_accepted", "Accepted"),
    ("calendar.resp_declined", "Declined"),
    ("calendar.resp_tentative", "Maybe"),
    ("calendar.title", "Calendar"),
    ("calendar.subtitle", "Meetings, field jobs, activities and absences of you and your colleagues."),
    ("calendar.new_meeting", "New meeting"),
    ("calendar.settings", "Settings"),
    ("calendar.no_access", "You need the calendar.read permission to see the calendar."),
    ("calendar.previous", "Previous week"),
    ("calendar.today", "Today"),
    ("calendar.next", "Next week"),
    ("calendar.only_me", "Only me"),
    ("calendar.selected", "selected"),
    ("calendar.teams", "Teams"),
    ("calendar.colleagues", "Colleagues"),
    ("calendar.truncated", "Not everything is shown. Pick fewer people."),
    ("calendar.empty_day", "Nothing planned"),
    ("calendar.all_day", "All day"),
    ("calendar.agenda_list", "Agenda"),
    ("calendar.meeting", "Meeting"),
    ("calendar.change_meeting", "Change meeting"),
    ("calendar.settings_title", "Calendar settings"),
    ("calendar.answered", "Answer sent"),
    ("calendar.repeating", "Repeating meeting"),
    ("calendar.join", "Join online"),
    ("calendar.organizer", "Organizer"),
    ("calendar.open_record", "Open"),
    ("calendar.attendees", "Invited"),
    ("calendar.optional", "optional"),
    ("calendar.your_answer", "Your answer"),
    ("calendar.accept", "Accept"),
    ("calendar.maybe", "Maybe"),
    ("calendar.decline", "Decline"),
    ("calendar.applies_to", "Applies to"),
    ("calendar.scope_this", "This meeting only"),
    ("calendar.scope_following", "This and the following"),
    ("calendar.scope_all", "All meetings"),
    ("calendar.edit", "Change"),
    ("calendar.cancel_meeting", "Cancel meeting"),
    ("calendar.close", "Close"),
    ("calendar.my_zone", "My time zone (empty: the company zone)"),
    ("calendar.reminder", "Reminder before a meeting (minutes, empty: none)"),
    ("calendar.mail_me", "Mail me about invitations and changes"),
    ("calendar.mail_activities", "Mail me my due activities"),
    (
        "calendar.invite_mails",
        "Invitations as calendar files",
    ),
    (
        "calendar.invite_mails_hint",
        "Get a real invitation that your calendar program adds and answers, instead of a plain mail",
    ),
    (
        "calendar.microsoft_sync",
        "Put my meetings in my Microsoft 365 calendar",
    ),
    (
        "calendar.microsoft_sync_hint",
        "Meetings you organize from now on go to the Outlook calendar of your e-mail address in TradoCraft, and Outlook sends the invitations and collects the answers. A meeting that repeats in a way Outlook cannot (for example on the 31st) keeps its invitations by e-mail.",
    ),
    ("calendar.microsoft_title", "Microsoft 365 calendars"),
    (
        "calendar.microsoft_hint",
        "The company's Entra application (application permission Calendars.ReadWrite). The worker reads its secret from MAILBOX_SECRET_<name>, allowed by MAILBOX_BIND_<name>, as for a helpdesk mailbox.",
    ),
    ("calendar.microsoft_tenant", "Tenant (directory id or domain)"),
    ("calendar.microsoft_client", "Application (client) id"),
    ("calendar.microsoft_secret_ref", "Secret name"),
    ("calendar.microsoft_active", "Sync switched on"),
    ("calendar.microsoft_save", "Save connection"),
    ("calendar.microsoft_remove", "Remove connection"),
    ("calendar.microsoft_saved", "Saved."),
    ("calendar.microsoft_error", "Last attempt failed:"),
    ("calendar.microsoft_ok", "Last synced:"),
    ("calendar.microsoft_waiting", "Not synced yet."),
    (
        "calendar.google_sync",
        "Put my meetings in my Google calendar",
    ),
    (
        "calendar.google_sync_hint",
        "Meetings you organize from now on go to the Google calendar of your e-mail address in TradoCraft, and Google sends the invitations and collects the answers. Your meetings go to one calendar: Microsoft 365 or Google.",
    ),
    ("calendar.google_title", "Google calendars"),
    (
        "calendar.google_hint",
        "The company's Google Workspace service account, with domain-wide delegation for the scope https://www.googleapis.com/auth/calendar.events. The worker finds its key (the JSON key file) in MAILBOX_SECRET_<name>, allowed by MAILBOX_BIND_<name>.",
    ),
    ("calendar.google_account", "Service account (address)"),
    ("calendar.feed_title", "Subscribe in your calendar app"),
    (
        "calendar.feed_hint",
        "A private link to your meetings, from 30 days ago to a year ahead. Anyone who has the link can read them.",
    ),
    ("calendar.feed_shown_once", "Copy the link now and add it to your calendar app as a subscription: it is shown only once. A new link stops the old one."),
    ("calendar.feed_copy", "Copy link"),
    ("calendar.feed_copied", "Copied"),
    ("calendar.feed_active", "Link made on"),
    ("calendar.feed_none", "You have no link yet."),
    ("calendar.feed_create", "Create link"),
    ("calendar.feed_rotate", "New link"),
    ("calendar.feed_revoke", "Revoke link"),
    ("calendar.feed_revoked", "The link no longer works."),
    ("calendar.company_zone", "Company time zone"),
    ("calendar.save", "Save"),
    ("calendar.err_start", "Enter a start date."),
    ("calendar.err_end_missing", "Enter an end date."),
    ("calendar.err_end", "The end must be after the start."),
    ("calendar.all_free", "Everybody is free at this time."),
    ("calendar.busy_then", "Busy at this time"),
    ("calendar.outside_hours", "Outside working hours"),
    ("calendar.find_time", "Find a time"),
    ("calendar.resources", "Rooms and resources"),
    (
        "calendar.resources_hint",
        "Rooms, vehicles and equipment that can be booked with a meeting. Each is booked by one meeting at a time; switch one off to stop new bookings.",
    ),
    ("calendar.resource_room", "Room"),
    ("calendar.resource_vehicle", "Vehicle"),
    ("calendar.resource_equipment", "Equipment"),
    ("calendar.resource_name", "Name"),
    ("calendar.resource_capacity", "Seats"),
    ("calendar.resource_seats", "seats"),
    ("calendar.resource_add", "Add"),
    (
        "calendar.err_seats",
        "Enter the number of seats as a whole number of 1 or more.",
    ),
    ("calendar.free_times", "Free times"),
    (
        "calendar.find_length",
        "Free times are found for meetings of 5 minutes to a day.",
    ),
    (
        "calendar.no_free_time",
        "No times found within working hours in the two weeks from the chosen day.",
    ),
    ("calendar.err_title", "Enter a title."),
    ("calendar.err_url", "The link must start with http:// or https://."),
    ("calendar.err_email", "Not a valid e-mail address"),
    ("calendar.err_weekdays", "Pick at least one weekday."),
    ("calendar.err_count", "Enter a number of 1 or more."),
    ("calendar.err_until", "The last day must not be before the first meeting."),
    ("calendar.field_title", "Title"),
    ("calendar.starts", "Starts"),
    ("calendar.ends", "Ends"),
    ("calendar.first_day", "First day"),
    ("calendar.last_day", "Last day"),
    ("calendar.time_zone", "Time zone (empty: yours)"),
    ("calendar.times_in", "Times in"),
    (
        "calendar.zone_hint",
        "The calendar shows times in this zone. Change it in the calendar settings.",
    ),
    ("calendar.zone_unknown", "Choose a time zone from the list."),
    ("calendar.move_hint", "Drag one of your meetings to move it."),
    ("calendar.move_title", "Move meeting"),
    ("calendar.move_which", "This meeting repeats. Which meetings move?"),
    ("calendar.move", "Move"),
    ("calendar.moved_to", "Meeting moved to"),
    ("calendar.repeat", "Repeat"),
    ("calendar.repeat_none", "Does not repeat"),
    ("calendar.repeat_daily", "Daily"),
    ("calendar.repeat_weekly", "Weekly"),
    ("calendar.repeat_monthly", "Monthly"),
    ("calendar.repeat_custom", "Custom rule (kept as it is)"),
    ("calendar.every", "Every (number)"),
    ("calendar.ends_label", "Ends"),
    ("calendar.ends_never", "Never"),
    ("calendar.ends_until", "On a date"),
    ("calendar.ends_count", "After a number of times"),
    ("calendar.on_days", "On"),
    ("calendar.times", "Times"),
    ("calendar.location", "Place"),
    ("calendar.online_url", "Link to online meeting"),
    ("calendar.description", "Description"),
    ("calendar.private", "Private: others see only \"busy\""),
    ("calendar.add_team", "Add team"),
    ("calendar.outside_emails", "E-mail addresses of outside people (separated by commas)"),
    ("calendar.check_busy", "Check who is free"),
    ("calendar.create", "Plan meeting"),
    ("calendar.me", "Me"),
    (
        "calendar.series_only",
        "For this meeting only you can change its times and texts. To change all day, the time zone, the repeat, privacy or the invited people, choose \"This and the following\" or \"All meetings\".",
    ),
    ("home.title", "Overview"),
    (
        "home.subtitle",
        "Open workspace items, pending tasks, and recent records.",
    ),
    ("home.refresh", "Refresh"),
    ("home.see_all", "See all"),
    ("home.open_tabs", "Open tabs"),
    ("home.todo", "To-do"),
    ("home.helpdesk", "Helpdesk"),
    ("home.quotations", "Quotations"),
    ("home.purchasing", "Purchase orders"),
    (
        "home.empty",
        "No overview cards are available for your current permissions. Use the module navigation to open a section.",
    ),
    ("setup.title", "First-company setup"),
    (
        "setup.already_done",
        "This server already has a company configured.",
    ),
    ("setup.go_login", "Go to sign in"),
    ("admin.translations.title", "Interface translations"),
    (
        "admin.translations.help",
        "Upload a JSON catalogue (key → text) to add an interface language to the web UI or to correct texts. Texts missing in a language are shown in English.",
    ),
    ("admin.translations.export", "Export English template"),
    ("admin.translations.upload", "Upload catalogue"),
    ("admin.translations.remove", "Remove"),
    ("custom_fields.admin.active", "Active"),
    ("custom_fields.admin.add_option", "Add option"),
    ("custom_fields.admin.delete_btn", "Delete"),
    ("custom_fields.admin.delete_field", "Delete field"),
    ("custom_fields.admin.delete_hint", "If it is in use, deactivate it instead."),
    ("custom_fields.admin.delete_q", "Delete field"),
    ("custom_fields.admin.deleted", "Field deleted."),
    ("custom_fields.admin.edit", "Edit field"),
    ("custom_fields.admin.edit_btn", "Edit"),
    ("custom_fields.admin.edit_field", "Edit field"),
    ("custom_fields.admin.empty", "No additional fields defined yet."),
    ("custom_fields.admin.entity", "Fields of"),
    ("custom_fields.admin.help", "Fields that belong to your company only. They show in an Additional fields section on the record and can be imported as cf_<key>."),
    ("custom_fields.admin.key", "Key"),
    ("custom_fields.admin.key_help", "Used in the API, in import files and in exports, for example service_region. It cannot be changed later."),
    ("custom_fields.admin.kind", "Type"),
    ("custom_fields.admin.label", "Label"),
    ("custom_fields.admin.labels", "Label per language"),
    ("custom_fields.admin.loading", "Loading fields..."),
    ("custom_fields.admin.new", "New field"),
    ("custom_fields.admin.option", "Option"),
    ("custom_fields.admin.option_label", "Label of option"),
    ("custom_fields.admin.option_value", "Value of option"),
    ("custom_fields.admin.options", "Options"),
    ("custom_fields.admin.remove", "Remove"),
    ("custom_fields.admin.remove_option", "Remove option"),
    ("custom_fields.admin.retry", "Retry"),
    ("custom_fields.admin.save", "Save"),
    ("custom_fields.admin.saved", "Saved"),
    ("custom_fields.admin.sort", "Sort order"),
    ("custom_fields.admin.title", "Additional fields"),
    ("custom_fields.admin.value", "Value"),
    ("custom_fields.changed", "These fields were changed by someone else. The latest values are shown; make your change again."),
    ("custom_fields.entity.contact", "Contacts"),
    ("custom_fields.entity.customer", "Customers"),
    ("custom_fields.entity.product", "Products"),
    ("custom_fields.entity.supplier", "Suppliers"),
    ("custom_fields.err.boolean", "Choose yes or no."),
    ("custom_fields.err.fix", "Correct the marked fields and save again."),
    ("custom_fields.err.key", "The key must be lowercase letters, digits and underscores, start with a letter and have at most 64 characters."),
    ("custom_fields.err.label", "Give the field a label in at least one language."),
    ("custom_fields.err.number", "Enter a number, for example 12.5."),
    ("custom_fields.err.option_unique", "Option values must be unique."),
    ("custom_fields.err.option_value", "Every option needs a value."),
    ("custom_fields.err.options", "A choice needs between 1 and 200 options."),
    ("custom_fields.err.sort", "Sort order must be a whole number."),
    ("custom_fields.import.missing", "The saved mapping uses additional fields that no longer exist or are inactive, so those columns are set to Ignore and their fixed values are left out:"),
    ("custom_fields.import.unknown", "There is no active additional field for"),
    ("custom_fields.inactive", "inactive"),
    ("custom_fields.kind.boolean", "Yes/No"),
    ("custom_fields.kind.choice", "Choice"),
    ("custom_fields.kind.date", "Date"),
    ("custom_fields.kind.number", "Number"),
    ("custom_fields.kind.text", "Text"),
    ("custom_fields.loading", "Loading additional fields..."),
    ("custom_fields.no", "No"),
    ("custom_fields.open", "Open"),
    ("custom_fields.open_for", "Additional fields of"),
    ("custom_fields.retired", "inactive"),
    ("custom_fields.retry", "Retry"),
    ("custom_fields.save", "Save additional fields"),
    ("custom_fields.saved", "Additional fields saved."),
    ("custom_fields.saving", "Saving..."),
    ("custom_fields.section", "Additional fields"),
    ("custom_fields.unset", "Not set"),
    ("custom_fields.yes", "Yes"),
    ("imports.profile.export", "Export profile…"),
    ("imports.profile.import", "Import profile…"),
    ("imports.profile.export_title", "Export an import profile"),
    ("imports.profile.export_help", "A profile is one file with the saved mappings you choose (columns, changes to values, fixed values, conditions and rules) and the additional fields they use. It holds no imported records and no company details, but fixed values, conditions and translated values are copied as they are: check them before you share the file."),
    ("imports.profile.name", "Name of the profile"),
    ("imports.profile.choose_mappings", "Saved mappings to put in the profile"),
    ("imports.profile.no_mappings", "There are no saved mappings yet. Save a mapping in the Columns step first."),
    ("imports.profile.loading", "Loading saved mappings..."),
    ("imports.profile.too_many", "A profile takes at most 100 mappings."),
    ("imports.profile.export_save", "Export"),
    ("imports.profile.saved", "Profile saved."),
    ("imports.profile.close", "Close"),
    ("imports.profile.warnings", "Worth knowing:"),
    ("imports.profile.import_title", "Import an import profile"),
    ("imports.profile.import_help", "Choose a profile file to see what importing it would do. Nothing is stored until you choose Import. Additional fields that are missing are created; fields and mappings that exist are never changed without your say."),
    ("imports.profile.choose_file", "Profile file (.json)"),
    ("imports.profile.working", "Working..."),
    ("imports.profile.not_json", "This file is not a JSON document."),
    ("imports.profile.not_object", "This file is not an import profile: it must hold one JSON object."),
    ("imports.profile.apply", "Import"),
    ("imports.profile.existing", "Saved mappings with the same name that differ"),
    ("imports.profile.existing_skip", "Keep the mappings of this company"),
    ("imports.profile.existing_replace", "Replace them with the mappings of the profile"),
    ("imports.profile.fields", "Additional fields"),
    ("imports.profile.mappings", "Saved mappings"),
    ("imports.profile.col_item", "Item"),
    ("imports.profile.col_result", "Result"),
    ("imports.profile.col_note", "Note"),
    ("imports.profile.action_created", "Created"),
    ("imports.profile.action_replaced", "Replaced"),
    ("imports.profile.action_skipped", "Kept (differs from the profile)"),
    ("imports.profile.action_unchanged", "Already the same"),
    ("imports.profile.action_exists", "Exists already, kept as it is"),
    ("imports.profile.action_conflict", "Problem"),
    ("imports.profile.action_would_create", "Will be created"),
    ("imports.profile.action_would_replace", "Will be replaced"),
    ("imports.profile.verdict_applied", "The profile was imported."),
    ("imports.profile.verdict_conflicts", "The profile has problems and cannot be imported. Nothing was stored."),
    ("imports.profile.verdict_ready", "The profile can be imported. Nothing is stored yet."),
    ("imports.profile.verdict_nothing", "Importing this profile with the options chosen changes nothing."),
    ("imports.columns.suggested", "Suggested"),
    ("imports.columns.other_fields", "Other fields"),
    ("imports.new_field.open", "New additional field…"),
    ("imports.new_field.for", "New additional field for"),
    ("imports.new_field.bulk_open", "New additional fields for unpaired columns…"),
    ("imports.new_field.bulk_title", "New additional fields for unpaired columns"),
    ("imports.new_field.bulk_help", "Check the columns to create an additional field for. Each field is created in turn and chosen for its column."),
    ("imports.new_field.bulk_none", "Every column has a field."),
    ("imports.new_field.bulk_create", "Create checked fields"),
    ("imports.columns.language", "Language"),
    ("imports.errors.leave_row", "Leave this row out"),
    ("imports.errors.leave_row_help", "Adds a condition under Skip rows: every row where {column} is “{value}” is left out."),
    ("imports.errors.blank_value", "Import without this value"),
    ("imports.errors.blank_value_help", "Changes the values of {column}: “{value}” is read as an empty cell. On an existing record the field is cleared, or keeps its value if it cannot be empty."),
    ("imports.new_field.undo", "Undo (delete this field)"),
    ("imports.new_field.bulk_select", "Create an additional field for"),
    ("imports.new_field.key", "Key"),
    ("imports.new_field.label", "Label"),
    ("imports.new_field.kind", "Kind"),
    ("imports.new_field.options", "Options, one per line"),
    ("imports.new_field.kind_text", "Text"),
    ("imports.new_field.kind_number", "Number"),
    ("imports.new_field.kind_boolean", "Yes/No"),
    ("imports.new_field.kind_date", "Date"),
    ("imports.new_field.kind_choice", "Choice"),
    ("imports.new_field.reading", "Reading the values of the column…"),
    ("imports.new_field.values_failed", "The values of the column could not be read, so the kind is not proposed:"),
    ("imports.new_field.date_format", "The dates are written as this pattern, so the column will be read with it:"),
    ("imports.new_field.create", "Create"),
    ("imports.new_field.cancel", "Cancel"),
    ("imports.new_field.close", "Close"),
    ("imports.new_field.key_invalid", "The key must be lowercase letters, digits and underscores, start with a letter and have at most 64 characters."),
    ("imports.new_field.key_taken", "Another additional field of this entity has this key."),
    ("imports.new_field.label_invalid", "Give a label of 1 to 200 characters."),
    ("imports.new_field.options_invalid", "A choice needs 1 to 200 options of at most 200 characters each."),
    ("imports.new_field.created", "Additional field created and chosen for the column:"),
    ("imports.new_field.existed", "The additional field already existed and was chosen for the column:"),
    ("imports.new_field.not_paired", "The additional field is there, but the column was not paired with it; choose it in the column's list:"),
    ("imports.new_field.row_created", "Created"),
    ("imports.new_field.row_existed", "The field already existed and was chosen for the column."),
    ("imports.new_field.row_not_paired", "The field is there, but it was not chosen for the column: choose it in its list."),
    ("imports.new_field.row_failed", "Failed:"),
    ("imports.new_field.count_created", "created"),
    ("imports.new_field.count_failed", "failed"),
    ("imports.transform.none", "As is"),
    ("imports.transform.translate", "Translate"),
    ("imports.transform.date", "Date"),
    ("imports.transform.lookup", "Look up"),
    ("imports.transform.change", "Change values of"),
    ("imports.transform.needs_field", "Choose a field for this column first."),
    ("imports.transform.dropped", "The changes to values were removed because this column is now ignored:"),
    ("imports.transform.column_help", "Change values converts what a column holds while importing (for example NET30 to 30, 31/12/2026 to a date, or another system's id to our code). Ignoring a column removes its changes."),
    ("imports.transform.rules_original", "Conditions look at the values as they are in the file, before any changes made with Change values."),
    ("imports.transform.errors_help", "A problem with changed values names the column of your file and the value it could not change."),
    ("imports.transform.title", "Change values of"),
    ("imports.transform.remove", "Remove changes"),
    ("imports.transform.save", "Save"),
    ("imports.transform.intro_a", "The values of the file column"),
    ("imports.transform.intro_b", "are changed while importing, before they are stored in"),
    ("imports.transform.intro_c", "The file itself is not changed. Changing the field of the column keeps these changes; ignoring the column removes them."),
    ("imports.transform.kind", "What to do with the values"),
    ("imports.transform.kind_none", "Nothing, use the values as they are"),
    ("imports.transform.kind_translate", "Translate values"),
    ("imports.transform.kind_date", "Read a date format"),
    ("imports.transform.kind_lookup", "Look up another record"),
    ("imports.transform.date_hint", "This field is a date: choose a date format if the file writes dates in another way than 2026-12-31."),
    ("imports.transform.translate_help", "Each value in the first column is replaced by the value next to it. Capitals and spaces around the value do not matter."),
    ("imports.transform.load", "Load values from file"),
    ("imports.transform.add", "Add a row"),
    ("imports.transform.loading", "Loading the values of the file..."),
    ("imports.transform.loaded_a", "Added"),
    ("imports.transform.loaded_b", "values from the file. They are not applied until you change them or choose Apply all as they are: until then they follow Other values."),
    ("imports.transform.draft", "Not applied: follows Other values"),
    ("imports.transform.lookup_failed", "Look up is not available: the kinds of record it can name could not be read. Close this dialog and open it again to retry."),
    ("imports.transform.apply_all", "Apply all as they are"),
    ("imports.transform.truncated", "The file has more different values than can be listed; add the others by hand."),
    ("imports.transform.left_out", "values were left out (too long, or over the limit of 500 values)."),
    ("imports.transform.from", "File value"),
    ("imports.transform.to", "Becomes"),
    ("imports.transform.to_for", "Becomes, for file value"),
    ("imports.transform.actions", "Action"),
    ("imports.transform.row", "row"),
    ("imports.transform.rows", "rows"),
    ("imports.transform.remove_row", "Remove"),
    ("imports.transform.blank_hint", "A row with an empty file value gives a blank cell this value, for example a default."),
    ("imports.transform.otherwise", "Other values"),
    ("imports.transform.otherwise_keep", "Keep them as they are"),
    ("imports.transform.otherwise_empty", "Make them empty"),
    ("imports.transform.otherwise_error", "Report an error"),
    ("imports.transform.otherwise_help", "Applies to unlisted nonblank values. Blank cells stay blank unless you set a default."),
    ("imports.transform.date_help", "Choose how the file writes its dates. The dates are stored as year-month-day. A date that does not exist, such as 31/02, is reported as an error."),
    ("imports.transform.pattern", "Date format"),
    ("imports.transform.pattern_custom", "Another format..."),
    ("imports.transform.pattern_custom_label", "Your format (YYYY, YY, MM, M, DD, D and separators)"),
    ("imports.transform.time", "Drop times in text. Spreadsheet date-time cells keep their time."),
    ("imports.transform.preview", "Preview with values from the file:"),
    ("imports.transform.no_samples", "The file shows no values to try."),
    ("imports.transform.not_recognised", "not recognised"),
    ("imports.transform.lookup_help", "The file holds the id that another system gave to a customer, product or other record. It is replaced by the code of that record here; an id that is not known is reported as an error."),
    ("imports.transform.lookup_entity", "Kind of record"),
    ("imports.transform.lookup_source", "Name of the other system"),
    ("imports.transform.lookup_source_help", "The name you gave that system when its ids were imported, for example legacy."),
    ("imports.transform.sources_loading", "Looking up the names in use..."),
    ("imports.transform.sources_none", "No records of this kind have been imported with an id of another system yet. Import them first, with their external id and a name for the other system."),
    ("imports.transform.sources_in_use", "In use for this kind of record:"),
];

/// The chosen interface language and its loaded catalogue.
#[derive(Clone, Copy)]
pub struct I18n {
    /// ISO 639-1 code; `en` shows the texts of the code.
    pub language: RwSignal<String>,
    pub catalogue: RwSignal<HashMap<String, String>>,
}

impl I18n {
    pub fn new() -> Self {
        Self {
            language: RwSignal::new(stored_language().unwrap_or_else(|| "en".to_string())),
            catalogue: RwSignal::new(HashMap::new()),
        }
    }
}

impl Default for I18n {
    fn default() -> Self {
        Self::new()
    }
}

/// The text of `key` in the interface language, `english` when the catalogue has none. Reactive:
/// call it inside a view closure to follow a change of language.
pub fn tr(key: &str, english: &str) -> String {
    match use_context::<I18n>() {
        Some(i) => i
            .catalogue
            .with(|c| c.get(key).cloned())
            .unwrap_or_else(|| english.to_string()),
        None => english.to_string(),
    }
}

/// [`tr`] through a context captured while the component was built: a response handler runs
/// without a reactive owner, so `tr` there finds no context and always answers in English.
pub fn tr_in(i18n: Option<I18n>, key: &str, english: &str) -> String {
    i18n.and_then(|i| i.catalogue.with_untracked(|c| c.get(key).cloned()))
        .unwrap_or_else(|| english.to_string())
}

/// Every key the web UI translates, with its English text.
pub fn source_catalogue() -> BTreeMap<String, String> {
    SOURCE
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .chain(nav_source_texts())
        .collect()
}

/// Loads the `web` catalogue of the chosen language (none for English) into `i18n`.
pub fn load_catalogue(ctx: AppContext, i18n: I18n) {
    let language = i18n.language.get_untracked();
    if language == "en" {
        i18n.catalogue.set(HashMap::new());
        return;
    }
    let requested = language.clone();
    spawn_api(
        ctx,
        move |c| async move { c.get_catalogue("web", &language).await },
        move |res| {
            // The user may have picked another language while this one loaded.
            if i18n.language.try_get_untracked().as_deref() != Some(requested.as_str()) {
                return;
            }
            let entries = res
                .map(|d| d.entries.into_iter().collect())
                .unwrap_or_default();
            set_alive(i18n.catalogue, entries);
        },
    );
}

/// Chooses the interface language: English (the texts of the code) or a language an
/// administrator installed for the web UI.
#[component]
pub fn InterfaceLanguagePicker() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let Some(i18n) = use_context::<I18n>() else {
        return view! { <span></span> }.into_any();
    };
    let installed = RwSignal::new(Vec::<String>::new());
    spawn_api(
        ctx,
        |c| async move { c.list_catalogues("web").await },
        move |res| {
            if let Ok(list) = res {
                set_alive(
                    installed,
                    list.into_iter()
                        .filter(|c| c.company_entries > 0)
                        .map(|c| c.language)
                        .collect(),
                );
            }
        },
    );
    view! {
        <select
            class="tc-select tc-select-sm"
            data-target="interface-language"
            aria-label=move || tr("shell.interface_language", "Interface language")
            prop:value=move || i18n.language.get()
            on:change=move |ev| {
                let code = event_target_value(&ev);
                store_language(&code);
                i18n.language.set(code);
                load_catalogue(ctx, i18n);
            }
        >
            <option value="en">"English"</option>
            {move || installed.get().into_iter().filter(|c| c != "en").map(|c| view! {
                <option value=c.clone()>{c.to_uppercase()}</option>
            }).collect_view()}
        </select>
    }
    .into_any()
}

#[path = "../../core/src/languages/names_table.rs"]
mod names;

/// The language's own name, or the code when unknown.
/// Every ISO 639-1 code with its name in that language.
pub fn language_choices() -> impl Iterator<Item = (&'static str, &'static str)> {
    names::LANGUAGE_NAMES
        .iter()
        .map(|(code, _, own)| (*code, *own))
}

pub fn language_name(code: &str) -> String {
    names::LANGUAGE_NAMES
        .binary_search_by(|(c, _, _)| (*c).cmp(code))
        .map(|i| names::LANGUAGE_NAMES[i].2.to_string())
        .unwrap_or_else(|_| code.to_string())
}

/// Whether `code` is an ISO 639-1 language code (the server's list).
pub fn is_language_code(code: &str) -> bool {
    names::LANGUAGE_NAMES
        .binary_search_by(|(c, _, _)| (*c).cmp(code))
        .is_ok()
}

/// The content languages a server from before ADR 0101 supports (it sends no list).
const LEGACY_LANGUAGES: [&str; 5] = ["nl", "fr", "en", "de", "es"];

/// The company's content languages in their order (ADR 0101); those of a server from before
/// ADR 0101 when it sent no list.
pub fn content_languages(ctx: &AppContext) -> Vec<String> {
    ctx.session
        .with_untracked(|s| s.as_ref().map(|a| a.me.company.languages.clone()))
        .filter(|l| !l.is_empty())
        .unwrap_or_else(|| LEGACY_LANGUAGES.map(String::from).to_vec())
}

/// The company's content languages in their order (ADR 0101), plus `current` when it is not one
/// of them, as `(code, "Name (code)")` for a select.
pub fn language_options(ctx: &AppContext, current: Option<&str>) -> Vec<(String, String)> {
    let mut codes = content_languages(ctx);
    if let Some(c) = current.filter(|c| !c.is_empty())
        && !codes.iter().any(|x| x == c)
    {
        codes.push(c.to_string());
    }
    codes
        .into_iter()
        .map(|c| {
            let label = format!("{} ({c})", language_name(&c));
            (c, label)
        })
        .collect()
}

#[cfg(target_arch = "wasm32")]
const STORAGE_KEY: &str = "tradocraft.web.language";

#[cfg(target_arch = "wasm32")]
fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

/// The interface language chosen earlier in this browser.
#[cfg(target_arch = "wasm32")]
pub fn stored_language() -> Option<String> {
    storage()?.get_item(STORAGE_KEY).ok().flatten()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn stored_language() -> Option<String> {
    None
}

/// Remembers the interface language in this browser.
#[cfg(target_arch = "wasm32")]
pub fn store_language(code: &str) {
    if let Some(s) = storage() {
        let _ = s.set_item(STORAGE_KEY, code);
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn store_language(_code: &str) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_come_from_the_shared_table() {
        assert_eq!(language_name("pt"), "Português");
        assert_eq!(language_name("zz"), "zz");
        assert!(is_language_code("es"));
        assert!(!is_language_code("sp"));
        assert!(!is_language_code("xx"));
    }

    #[test]
    fn falls_back_to_english_without_a_context() {
        assert_eq!(tr("shell.sign_out", "Sign out"), "Sign out");
    }

    #[test]
    fn a_captured_context_translates_outside_the_component() {
        let owner = Owner::new();
        owner.with(|| {
            let i18n = I18n::new();
            i18n.catalogue.set(HashMap::from([(
                "shell.sign_out".to_string(),
                "Afmelden".to_string(),
            )]));
            assert_eq!(tr_in(Some(i18n), "shell.sign_out", "Sign out"), "Afmelden");
            assert_eq!(tr_in(Some(i18n), "shell.other", "Other"), "Other");
            assert_eq!(tr_in(None, "shell.sign_out", "Sign out"), "Sign out");
        });
    }

    #[test]
    fn the_source_has_navigation_and_shell_texts() {
        let s = source_catalogue();
        assert_eq!(
            s.get("shell.sign_out").map(String::as_str),
            Some("Sign out")
        );
        assert_eq!(s.get("nav.products").map(String::as_str), Some("Products"));
        assert!(s.keys().all(|k| k
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'))));
    }
}
