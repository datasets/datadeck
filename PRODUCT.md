# DataDeck

**Mission control and social manager for your data.** One fast native deck shows every dataset and data story you own and every dataset you've found, and turns any of them into a post.

## Who it's for

A person who runs many datasets and stories (repos, a publishing pipeline, folders on disk) and finds interesting data online every week. AI now does most of the wrangling. What's left for the person is knowing what they have, where each item stands, and getting it in front of people.

## Three jobs

1. **Mine — status at a glance.** Search everything you own: GitHub `datasets/*` repos, the Factory, local folders. Each item shows its last change, publish state (draft, review, live), live URL and open tasks. Read existing state such as Factory's `publications.csv` and `inventory/`; don't invent a new database.
2. **Found — capture.** Paste or drop a link and it becomes a card with title, chart thumbnail, discovered data files and a dictated note. Pinterest or Are.na for data, stored as portable Markdown.
3. **Post — share.** From any card, Mine or Found, draft a post with chart image, link and caption, then send it to X and other networks (via Zernio, direct accounts or browser automation), or publish it to DataHub as a story or collection. A background social media manager for data.

The **viewer** (grid, column profiles, SQL, recipes) remains a supporting surface for peeking at a file or tweaking a chart. It isn't the headline.

## Principles

- Search first. One box finds anything in Mine or Found.
- Instant and native. Built on GPUI, Zed's GPU-rendered UI framework; speed is part of the pitch.
- Beautiful. It should feel like a premium tool you want to open.
- Files over databases. Captures are Markdown; status comes from the repos themselves.

See [vision notes](docs/vision-notes.md) for how this direction was reached.
