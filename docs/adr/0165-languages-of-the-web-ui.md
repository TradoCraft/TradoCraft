# 0165 — The web UI comes with its own languages

**Status:** Accepted (implemented in part: the shell, sign-in, home, to-do, the calendar, the shared components and the portal shell)

**Context.** The Flutter app comes in five languages. The web UI had a catalogue since
[ADR 0101](0101-open-content-and-interface-languages.md), but no texts other than English: a company had to upload every other language
itself, and only after signing in. Most pages did not use the catalogue at all, and nothing stopped new pages
from adding more fixed English.

**Decision.**

- The web UI comes with English, Dutch, French, German and Spanish. The texts are JSON files in `crates/web-ui/i18n`,
  served beside the program at `/app/i18n/<language>.json`. They need no sign-in, so the sign-in page and the customer
  portal have them too.
- The English text stays in the code, next to its key: `trs("todo.add", "Add")`. `scripts/web-texts` collects
  these into `en.json`. English therefore needs no file to be loaded, and is what shows when a text is missing.
- The texts of a company (ADR 0101, domain `web`) lie on top, text by text, once somebody is signed in, also in English.
  A company can still add a language that does not come with the web UI.
- The chosen language is kept in the browser. English stays the default until every page is translated; the
  language of the browser is not followed yet, because a page would then be half in one language.
- CI runs `scripts/web-texts --check`. It fails when a text is missing or still English in one of the languages, when a
  translation has other `{names}` than the English text, when a text is no longer used, and when the code has a fixed
  English text that is not in `crates/web-ui/fixed-texts.json`. That list only gets shorter, so the pages can be moved one
  by one and none slips back.
- A text in a view follows the chosen language at once: `trs`, or `tr` inside a closure.

**Alternatives.** Building the texts into the program makes everybody download five languages. Serving them
from the API needs a public route for what is a static file. Sharing the ARB files of the app would tie the keys
of two user interfaces together; the texts that are equal were taken from there once.

**Consequences.**

- Adding a text to the web UI means adding it in four more languages before CI passes.
- Plurals have two forms, one and other (in French 0 counts as one). A language that needs more forms, such as
  Polish, will not read well.
- Changing the words of a fixed text means moving it to the catalogue.
- The check cannot tell a single lowercase word such as `"paid"` from a code, except where the markup shows it directly.
- Customers in the portal get the five languages, but not the texts or languages that a company uploaded: the portal
  signs in separately and its server offers only the texts of the app.
- Not covered: messages that come from the server, and the way dates and numbers are written.
- Text on pages that were not moved yet stays English in every language.
