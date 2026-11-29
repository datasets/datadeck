# DataDeck: the core narrative

Track 1 of the [reboot](reboot.md). One page, no design. Sources: [narrative.md](narrative.md) (draft 3), `PRODUCT.md` and `README.md` on `main` (the app as built), Rufus's quotes in [brief.md](brief.md). Critiqued by a subagent before review; its points are applied.

## The gap this page has to close

Draft 3's line was "Pinterest for data. The pins update." The app on `main` does something else: **Found** (paste a link, get a card with preview, data files and note), **Post** (caption and image ready; Bluesky from the app with a confirm step, X by copy and open) and **Mine** (status of the stories and datasets in a Factory directory). Nothing in the app or in `PRODUCT.md` checks a pinned source for changes. So the site has been selling a feature that isn't planned, which is one reason every build felt vague: the picture had to show something the product doesn't do.

Two more gaps of the same kind: Mine reads only a Factory directory today (GitHub repos and local folders are in `PRODUCT.md` as plans), and the app is macOS 15+ with no signed release yet, while draft 3 said Mac, Windows and Linux.

The narrative below follows the app. Each gap becomes a decision for Rufus, not an assumption.

## The sentence

**Recommended headline: "Pinterest for data, with the post already written."** It keeps the hook Rufus warmed to ("it's not Pinterest quite for data… well, but it is, maybe"), and swaps the unbuilt twist for one the app does today.

**Subhead: "Keep the data you find, track the data you publish, post about both."** One verb per job.

Alternatives considered: "Everything you make and find with data, on one deck, ready to post" (awkward, overclaims, no hook); "Mission control for your data, with the post already written" (closest to `PRODUCT.md`, but colder, and invites the dashboard look Rufus called ugly); "Pinterest for data. The pins update." (see decision 1).

This is the meaning; final copy is written at build time.

## The reader

**Someone who posts a chart a week**: a data newsletter writer, a climate or economics writer, an open-data person. Their finds live in tabs and bookmarks, and posting means hunting for the chart and writing a caption from scratch.

**Inner ring: people who publish datasets and stories in a pipeline.** For them DataDeck is also mission control. Rufus is the first (a Factory with 129 publications).

## What the page says, in order

1. **What it is.** The sentence, and one picture: the **Wall**, every item as a card with its chart or preview, your finds and your own work side by side. It is the real deck and the closest thing to Pinterest.
2. **Keep what you find.** Paste or drop a link and it becomes a card: title, preview, the data files on the page, your note (typed or dictated). Plain Markdown in a folder you own.
3. **Post it.** Any card becomes a post: image, caption, link. You check it and send it; DataDeck never posts on its own. The moment to show: **Triage**, one story at a time, Enter to post.
4. **See where your own data stands.** For people who publish: every story and dataset grouped by what needs you (ready to post, stuck, broken link, last push), one search box. Wording depends on decision 2.

Then a short proof strip, not a section each: **fast and native** (GPUI, the framework behind Zed; no browser inside) and **yours** (Markdown files; no DataDeck account, you add your own Bluesky app password). Then get it: wording depends on decision 4.

## Left out

- **"Data moving the world forward"** and the historic timeline (decision 3).
- The table viewer and cleaning recipes: real, but not the headline (`PRODUCT.md`).
- Factory, `publications.csv` and other internals.
- Change detection on pinned sources, unless decision 1 says otherwise.
- Teams, enterprise, catalogues, BI.

## Decisions for Rufus

1. **"The pins update": in or out?** You liked it ("The pins update. I like that idea"), but it isn't in the product plan. Recommend **out of the page for now, kept as a feature idea**: put it in Beads with a rough cost (re-check each card's source, show what changed when the data can be read, "page changed" otherwise). If it gets built, the headline can grow back into it.
2. **Mine: describe it as it is, or make "any repo or folder" a product decision first?** Today it reads one Factory directory, which few readers have. Recommend **describe it generically ("your publishing pipeline") and put Mine-for-any-GitHub-repo into Beads as the next product step**; until then the page keeps Mine as section 4, short.
3. **Does "data moving the world forward" belong on the product page?** Recommend **its own page**, "Data through the ages", linked once from the close. Every build that put history in the hero mixed two styles and blurred what the app does; on its own it can be as beautiful as it likes. The product page keeps at most one line of it.
4. **Platforms and download.** The app is macOS 15+ only and the first signed release is still to do (datadeck-89q). Recommend the page says **"For Mac. Windows and Linux later."** and the button reads "Join the waitlist" or "Get the preview" until the signed build exists.
5. **The sentence.** Recommend the headline and subhead above.
