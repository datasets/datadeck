# DataDeck design

## The Deck

The deck is the shell around everything else: one window that shows what you own (Mine), what you have captured (Found) and lets you post about either. The feel is quiet command: see where everything stands at a glance, and be one key away from sharing it. Direction chosen on 2026-11-28 from four mocked options; the mockups, critique and decision are kept in [docs/mockups](docs/mockups/index.html), and the chosen one is [chosen.html](docs/mockups/chosen.html).

**Look.** White surfaces, near-black ink, light grey 1px rules and one accent: DataHub's orange, used only for what needs you and for the primary action. Fills use `#fb923c` with ink text, as the hero buttons on datahub.io do; accent text and marks use the darker `#ea580c` so they stay readable on white; the selected row takes a `#fff7ed` wash. Type keeps the balance of mockup A: IBM Plex Mono for the brand, search field, counts, group headings, hosts, URLs, dates and key hints, and IBM Plex Sans for titles, buttons, view names and prose. Corners are square or 2 px. There are no cards, tinted backgrounds, gradients or large radii, and no dark mode. The charts supply the colour, so the chrome stays plain around them.

**Brand.** [docs/brand.md](docs/brand.md) on branch `site` agrees on paper, ink, rules, Plex and one signal colour. Two points to reconcile there: its signal is raspberry `#aa4169` and Rufus has since asked for DataHub orange; and it keeps colour out of resting states, whereas the deck uses the accent on rows and counts that are waiting for you.

**Top bar and tally.** One bar holds the search field, the view switch and Open file. Under it, one line of counts in mono with larger numerals states where things stand: stories, live, with copy ready, posted, in review, repos, broken pages, found. Counts that need you take the accent.

**Three views of the same items.** List (`⌘1`) is a ledger: Mine on the left in 34 px rows grouped by what needs you, Found on the right. Wall (`⌘2`) shows only items that have a chart, Mine and Found together, as a contact sheet of equal cells divided by rules. Triage (`⌘3`) shows one waiting item at a time, chart on the left, caption and channels on the right, with Post, Queue and Skip. The app opens on List the first time and afterwards reopens the last view used.

**A Mine row.** Stage marks, kind (S story, D dataset), chart thumbnail, short title, then the full title or description in grey, posted count, where it is live, open tasks and age of last change. Stage has two parts because real items are not on one line: three squares for draft, review and live, and a separate posted count such as 0/6 channels. A dataset shows a dash where a stage does not apply. Groups say the reason once in their heading (live with copy ready but not posted; stuck or out of step; page returns 404; datasets by last push), so rows do not repeat it. Healthy datasets beyond the first few stay behind search and "show all".

**A Found item.** Thumbnail, title, source host, discovered data files, the note and when it was captured. In the Wall it is the thumbnail with one mono line.

**Capture.** Capturing is as central as status. Paste anywhere on the Deck with nothing selected, or drop a link on the window: a web link becomes a card at the top of Found at once, and its title, thumbnail and data files fill in while you type or dictate a note beside it. Paste again for the next one. A link to a data file is saved and also opens in the viewer as a preview; copied cells open in the viewer directly. The Wall filtered to Found is the pinboard of everything you have collected. The capture shows in the right column: preview, title, link, data files (each opens in the viewer) and the note, with a mono "capturing…" line until the page has been read, or a plain line and Retry when it cannot be. Esc returns to Found with the capture still selected. While the note has focus, ⌘V pastes into it.

**Search.** One field, focused with `⌘K`. Results come from Mine and Found together and keep their two columns. A single link in the field is not searched: the results line says "↵ Capture host/path" and Enter saves it. Filters are words: `mine:`, `found:`, `is:review`, `is:unposted`, `is:404`, `is:live`. While searching, the tally line becomes the result counts, every matching item is listed (no group is capped, and items that need nothing appear under "Other matches") and matched words are marked.

**Post.** Post is an action on any item (`P`), not a separate place. It opens in the right column so the list stays visible: chart image, caption, character count (a link counts as 23 on X), alt text, a checklist of channels with their state, then Post or Queue. For a Factory story it loads the copy already written in `PROMOTION.md` and writes `approve:` and `posted:` back. For a Found item it drafts from the note.

**Building it in GPUI.** Everything is a fixed-height row, a grid of equal cells or a side panel, which `uniform_list` and flex cover. Draw the selection bar as a 2 px child rather than an inset shadow. Bundle Plex Sans as TTF beside Plex Mono. Reuse the notes editor for the caption.

**Not yet designed.** First run and empty states, posted and failed states, the outbox, per-channel caption editing and narrow windows.

## Reading a dataset

Give the table most of the window. Use IBM Plex Mono for field names, values, row positions and counts. Use the platform sans for actions and explanations. Right-align numeric values so a change in magnitude is visible down a column. White surfaces, black type and light grey rules carry the resting view. The default table uses 11 px type in 24 px rows. A darker header rule, pale column tint and directly labelled chart marks connect the selected field to its profile. Keep the filename and commands in a single bar to leave more room for data. The font pairing draws on Zed's separation of interface and editor typography and IBM's related Plex families. Tad provides a reference for a desktop viewer centered on one open table. [Zed typography](https://zed.dev/docs/visual-customization) · [IBM Plex](https://www.ibm.com/design/language/typography/typeface/) · [Tad](https://www.tadviewer.com/)

Editorial uses restrained raspberry, sky, lilac and ochre for chart marks. Monochrome uses the same shapes and labels in greys. These choices draw on the close-set type, labelled amounts and white gutters in *Billion-Dollar-O-Gram* in David McCandless’s 2013 revised edition of *Information Is Beautiful*. The chart labels sit beside the marks they describe. The selected column name provides the heading and the observed values provide its scale. This follows the direct labelling and detail-on-demand approach of Information Is Beautiful. [Billion Dollar-o-Gram](https://informationisbeautiful.net/visualizations/the-billion-dollar-gram/) · [Mountains Out of Molehills](https://informationisbeautiful.net/visualizations/mountains-out-of-molehills/)

## Column summaries

A histogram answers “where are the values concentrated?” Frequency bars answer “which labels dominate?” Both belong next to the selected column so a reader can compare them with the underlying rows. Bound the initial calculation to the first 1,024 rows, label its coverage, and provide exact full-data aggregation through SQL. This makes switching columns interactive while a large file is arriving. [Positron Data Explorer](https://positron.posit.co/data-explorer-summary-panel.html) · [MotherDuck Column Explorer](https://motherduck.com/blog/introducing-column-explorer/)

## SQL

Open the query field on demand. Build the database lazily, on a worker, so a user who only wants to view a file pays no SQL import cost. Queries always refer to the full open source or selected sheet, including when viewing a previous result. Preserve the source grid and show a distinct result view. Apply a preview limit on the desktop and stream the complete result from the CLI.

## Plain-language questions

Support quick, predictable questions about row counts, common categories and numeric aggregates. Bind column names against the actual schema and display the translated SQL in the editor. A question with an ambiguous column needs a correction before execution. This path runs locally. An external AI can supply arbitrary SQLite SELECT queries through the same interface.

## Repeatable wrangling

Use SQL projection for choosing columns, functions such as trim for cleaning text, and ORDER BY for repeatable ordering. Save the last successful query as a plain SQL file. The desktop and CLI use the same importer, type conversion and execution code. This gives the user small reusable primitives while keeping the main window focused on inspection.

## Bookmark Library (current build, to be replaced by the Deck)

Saved shows the newest captures in a full-width list on launch. File, Folder and URL open data directly from the title bar. A saved title opens its notes, and All saved returns to the list.

Pasting a link commits it to the local capture log. A sentence pasted with the URL becomes the note. The reader can type or dictate immediately while workers retrieve the title, thumbnail and linked resources. Metadata and notes have independent writes so a slow preview cannot replace a paragraph. The log orders entries by capture time, including repeat captures. Selecting an entry or editing its note preserves the order. Links to data open in the viewer, and page, chart and image links open in the browser. Switching surfaces retains the open table and query.

Each capture is a Markdown file. The Library reads the same YAML frontmatter and note body that the user sees in a text editor. Thumbnails use relative paths so a copied inbox stays portable. Only the visible Library monitors the inbox for external changes.
