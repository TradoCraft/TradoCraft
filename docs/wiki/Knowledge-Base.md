# Knowledge base

The knowledge base holds help articles: explanations you would otherwise type again and again. Agents read them, insert them in ticket replies, and, where your company allows it, customers can read them too. Back to the [[User-Guide]].

## How do I search and read articles?

1. Open **Service > Knowledge base**.
2. Type in **Search articles**. Words, "phrases in quotes" and `-excluded` words all work. Results are ranked and show a short piece of text with your words highlighted.
3. Narrow the list with the filters: **All categories**, **Language**, **All audiences** and **All statuses**.
4. Click an article to read it.

An article shows its title, summary, text, tags, related articles and pictures. Staff also see how many people found it helpful ("N found this helpful, M did not") and how many views it had.

### Languages

An article can have a text in every language your company uses (see [[Translations-and-Languages]]). You read it in your language. If there is no text in your language, you see English instead, or another language. In the list such an article carries the code of its language, for example **EN**. A customer who reads it in the portal sees the note "Not available in your language; shown in {language}."

## Categories

Articles are sorted into categories, with one level of sub-categories. Use the **All categories** filter on the knowledge base page to browse one topic.

### How do I manage categories?

You need the right to administer the knowledge base.

1. On the knowledge base page click **Categories**.
2. Click **New category**.
3. Fill in the **Name per language**, the **Sort order**, and tick **Active**. Choose a **Main category** if it is a sub-category.
4. Save.

A sub-category cannot have its own sub-categories. A category that still holds articles cannot be deleted; make it inactive instead.

## How do I write an article?

You need the right to write articles.

1. On the knowledge base page click **New article**. The article is created as a **draft** that only staff can see.
2. Choose the **Category** and fill in the **Tags (comma separated)**.
3. There is one tab per language. A tick next to the language name means that language has a text. For each language you need, fill in:
   - **Title**,
   - **Summary**,
   - **Text (Markdown)**.
4. Use **Write** and **Preview** to switch between typing and seeing the result.
5. Choose the **Audience** (see below).
6. Click **Save**.

### Formatting the text

The text uses simple Markdown. The help text under the box says: use `#` for headings, `**bold**`, `*italic*`, `-` for lists, `[text](https://...)` for links. Pictures are added with the **Insert in text** button (see below), so you do not have to type their code.

### How do I add pictures?

1. Save the article first.
2. In the **Images** part click **Upload image**. Use JPEG, PNG or WebP files, up to 12 MB, 30 per article.
3. Click **Insert in text** under the picture to put it in the text.

### How do I link related articles?

Click **Add related article** and choose one. Related articles are shown at the bottom of the article.

## Who can see an article?

Two settings decide who sees an article: its **status** and its **audience**.

### Status

| Status | Meaning |
|---|---|
| draft | Work in progress. Only staff see it. |
| Published | Finished and live for its audience. |
| Archived | Retired. It no longer shows up for customers or in suggestions. |

### Audience

| Audience | Who can read a published article |
|---|---|
| Internal (staff only) | Staff only |
| Customer portal | Staff and logged-in customers |
| Public | Everybody |

A draft or archived article is never shown to customers or the public, whatever its audience.

### How do I publish an article?

Publishing decides what customers read, so it needs the right to administer the knowledge base.

1. Open the article.
2. Click **Publish**. The status becomes **Published**.
3. To take it back, click **Unpublish**. To retire it, click **Archive**.

Tip: changing the audience of an article that is already published also needs this right.

## Versions

Each time you publish, and each time you change the text of a published article, TradoCraft saves a version. Open **Version history** to see who changed what and when. Click **Restore this version** to bring an old text back. That is saved as a new version ("restored from version N"), so nothing is ever lost. Drafts have no versions.

## Using articles in tickets

- **Suggested articles.** When you reply to a ticket, the **Suggested articles** panel lists published articles that match the subject and the latest customer message, in the ticket's language. Articles in the ticket's category are ranked higher. **Insert text** puts the whole article in your reply, **Insert link** only its title and a link.
- **Insert article.** Click **Insert article** in a reply to add the article to your message. For an article customers can open, a link is included. For an internal article only the text is inserted.

See [[Helpdesk-Daily-Work]] for the full reply flow.

## The document library

Finished PDFs such as memos and presentations live in the library, reached with the **Documents** button on the knowledge base page. See [[Customers-and-Contacts]].
