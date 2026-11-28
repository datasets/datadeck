# DataDeck narrative (draft 3)

Stage 1 of the site work: what we are trying to say, before content or design. Written as the press release for launch day, describing the product as it will be, not as it is today. Quotes are illustrative. Draft 3 was critiqued by a subagent; its points are applied (an honest meaning for "update", a real change in place of a capture in the morning scene, fixes for Mac-only and "no accounts" contradictions, a narrower page reader, a less generic opening).

Decided by Rufus (2026-11-28): the reader is **data curators**, with people who wrangle data in public as the inner ring; the big idea is **one live collection** (the A+B pairing from the first session) holding the data you track and the data you make on one deck, each item marked as yours or tracked; **no separate shelves**. DataDeck is a **native desktop app, not Mac-only**: GPUI targets macOS, Windows and Linux. Draft 2's "Strava for your data" is folded in as a benefit ("the post is already written"), not the frame.

## Press release from the future

**DataDeck: Pinterest for data. The pins update.**

*A fast desktop app for the data you follow and the data you make. Paste a link, and DataDeck tells you when the numbers change, with the post already drafted.*

**Launch day, 2027.** The UN put out new population figures in July. You found out in October, from someone else's chart. If you follow data, you know the feeling: the series you care about live in bookmarks, tabs and a notes app, and they go stale without telling you. When you do notice, sharing means hunting for the chart, taking a screenshot and writing a caption. Today we're releasing DataDeck: one deck for all the data you care about, which notices when it changes.

**One morning with DataDeck.** You open the deck. Three things moved overnight. The World Bank GDP series you pinned last spring has a new year. The CO₂ series on your climate board has a new monthly reading. The `un-population` dataset you maintain on GitHub went live as 2.1.0. Each card shows what changed, and each has a post ready: the chart drawn from the new data, a one-line caption, the link. You change one word on the GDP post and send it with one keystroke. The other two wait for you.

**How it works.** Paste a link or drop a file and it becomes a card: title, chart, the data files on the page and your note. Point DataDeck at your GitHub repos or folders and your own datasets join the same deck, marked as yours. Every card re-checks its source. When it can read the data, the card shows what moved: a new year, a new row, a new release. When it can't, it tells you the page changed. One search box finds anything; "mine" is one filter away. Each card is a plain Markdown file in a folder you own.

**Posting, on your terms.** The draft is a starting point: the chart, the change in plain words ("GDP 2026: +2.1%"), the link. You edit it and you send it, to X, Bluesky or DataHub. DataDeck never posts on its own. There's no DataDeck account; you connect your own social accounts.

**Quote (illustrative).** "I used to keep forty tabs of data I meant to come back to. Now it's one deck, and it tells me when something changes." — a climate newsletter writer in the preview

**Founder quote (illustrative).** "I missed a new year of figures I'd been waiting months for. I found out from someone else's post. That's why DataDeck exists." — Rufus Pollock

**Fast.** Thousands of cards filter as fast as you type, because DataDeck is a real native app with no browser inside. It's built on GPUI, the GPU framework behind the Zed editor, and runs on Mac, Windows and Linux.

**Availability.** Free, for Mac, Windows and Linux. Your cards are Markdown files and your own data stays in your own repos, so you can leave whenever you like.

## The reader

**Data curators** (our word, not page copy). People who collect and keep an eye on data they care about.

**Write the page for one person: someone who posts a chart a week.** A newsletter writer, a climate or economics writer, an open-data maintainer. They follow a set of series, they get caught out by stale figures, and they already post, so all three verbs (collect, see what moved, share) land.

**Inner ring: maintainers of public datasets on GitHub.** Part of their deck is their own work, so DataDeck is also mission control. This is Rufus's own case and the first users, not the whole audience.

**The competitor** is the scatter (bookmarks, tabs, notes, Are.na or Pinterest boards that don't know what data is) and, for sharing, not posting at all.

## Why it matters: data has always moved the world (added 2026-11-28)

Rufus's prompt, after reading the Datopian brand deck "Data driving the world forward": why does anyone curate data? Because data gives insight, and insight changes things. Florence Nightingale's mortality diagram (1858) changed army hospitals. Charles Booth's poverty map (1898) helped bring in old-age pensions and school meals. Minard drew Napoleon's march on one sheet. The Babylonian world map is a dataset in clay. Each of them was a person who collected data, saw what it said, and showed it to others.

DataDeck puts you in that line. What you curate isn't just files; it's **data insights and data stories**: the series, the chart and the sentence about what it shows. The page can carry this as a quiet second story beside the product: a running timeline of moments when data moved the world, ending with today, where the job is the same and the tool is a deck.

Not the Datopian language as-is. Candidate lines: "Data has been moving the world forward for centuries. Here's where you keep yours." / "Nightingale had a notebook. You have a deck."

## The big idea

**One live collection.** Pinterest and Cosmos showed that people love collecting. For data, a pin that never changes is half the story, because data updates. DataDeck is a collection that stays alive. Everything you pin and everything you make sits on one deck that shows what changed. Seeing what changed is what makes you want to share it, so every card can become a post.

Three things in one picture, in order: **collect** (pin anything, or point at your own), **see what moved** (each card re-checks its source), **share** (the post is already drafted).

The hero animation should show exactly that: a dense, calm deck of cards; a link is pasted and becomes a card; a few cards tick to show what changed (one of them yours); one opens into a drafted post.

## Positioning, in one line

For people who follow data and post about it, DataDeck is one fast deck for everything you track and make: it notices when the numbers change and drafts the post.

**Tagline: "Pinterest for data. The pins update."** Concrete, with a twist, and the second half carries the big idea. The risk is that Pinterest suggests weddings and recipes; the visuals pull it back. Section headline: "When your data changes, the post is already written."

## Feel

**"A collector's cabinet that updates itself."** The pleasure of a well-kept collection (drawers, labels, specimens, catalogue cards) with live data inside. It mirrors the tagline. Borrow from "wire service" its timestamps and terse change lines as a visual device, not the frame. Rufus leans "pretty monospace (maybe, try it)": to test on the mood board.

Character: confident, plain-spoken, nerdy and proud of it, fast, personal (your collection, not your team's), no corporate gloss.

**What we are not:**

- A BI dashboard or analytics tool: no charts of charts.
- A data catalogue for enterprises: no governance, lineage or seats.
- A host or publisher. Your repos and DataHub do that; DataDeck points at them.
- A notebook or spreadsheet. A viewer exists for a quick look, and it isn't the point.
- A team or cloud tool. No DataDeck account; local files.
- An engagement autoposter. It never posts without you.
- A generic SaaS page with a gradient hero, three feature cards and a logo strip.
- Twee or scrapbooky. A cabinet, not a craft box.
- Mac-only.

## What the page will need to answer

- What can you pin? Any URL, a CSV or other data file, a GitHub repo, the main data portals.
- What happens when DataDeck can't read a page's data? It shows "page changed" (recommended, so you can pin anything).
- Where does a card's chart come from? Drawn from the data where it can be read; a captured image otherwise, marked as such.
- Do checks run in the background or only while the app is open?
- Why is it free, and will it stay free?
- A real product screenshot and a download per OS.
