# Product vision notes

Running log of what DataDeck is for. Newest first. Raw ideas go here before they harden into [PRODUCT.md](../PRODUCT.md) or Beads.

## 2026-11-28 — Rufus: direction approved, plus posting and site

- Approved the deck direction: Mine (status) plus Found (scrapbook), with the viewer secondary. Now in [PRODUCT.md](../PRODUCT.md).
- Mission control matters because looking at his own datasets often prompts a post about them.
- **Posting is the big gap**: a background social media manager for data. Routes: Zernio, his own X account, or automating Chrome to post. Also post stories to DataHub.
- **Build the website in parallel** with the product: write the offer, branding and feel. Plain HTML is fine, Flowershow optional. Hero animation inspired by https://code.storage/ (feel, not copy).
- Side story worth telling: built on GPUI (Zed's GPU UI framework), novel and extremely fast.

## 2026-11-28 — Rufus: direction check

What Rufus said (paraphrased from dictation):

- Rarely opens datasets to wrangle them by hand any more. AI does most wrangling now ("edit this column" is automated). Might still open data to tweak a diagram.
- More interested in DataDeck as a **deck**: overseeing the status of all his data stuff — GitHub `datasets/*` repos, the Factory, folders of open datasets on disk. Quickly search and get a status.
- Only wants to open datasets that are actually ours / being added to.
- **Quick capture** of datasets found online is the part done best so far — "Pinterest for my data files".
- Possible **quick posting** of data finds — to X, or to DataHub.
- Wants the UI to look really, really good ("sexy"). Keep things simple.
- Wants a clearer product vision, but not blocking existing Beads work.

Observations at the time:

- The capture inbox (`~/.config/datadeck/inbox/`) was empty: capture is built but not yet in daily use.
- Factory already tracks status in `SCORECARD.md`, `publications.csv` (129 rows) and `inventory/` CSVs — a status deck could read these rather than invent new state.
- PRODUCT.md still describes a table viewer; the app has drifted towards capture.

Candidate directions (from the playback):

1. **Data scrapbook** — capture, collect, share. Pinterest/Are.na for data: paste link → card with chart thumbnail, data files, note → post to X or a DataHub collection.
2. **Data mission control** — one place showing every dataset/story Rufus owns: repo, last commit, publish status, live URL, open Beads. Search-first.
3. **Viewer** — keep as a supporting surface (peek at a file, tweak a chart), not the headline.

Open question: is it one app with Capture + Deck tabs, or does the status deck live elsewhere (e.g. a Factory dashboard page)?
