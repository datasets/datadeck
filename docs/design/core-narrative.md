# DataDeck: the core narrative (draft 5)

Track 1 of the [reboot](reboot.md). Draft 5 builds on draft 1, which Rufus called "kind of perfect" on 2026-11-29, with the reader from draft 3. Critiqued by a subagent against the app as built; overclaims fixed. Version history and every build so far: the review page linked from Beads task datadeck-m5o.

## In one line

**Headline:** Everything you own and everything you find, on one deck. (Rufus, 2026-11-29, rereading the original build: "the more i look at it the better i think it is actually. 'everything your own or found in one deck'". The original said "for the data you own and the data you find".)

**Description (who it's for):** The deck for people who keep data and share what they find.

**Hook, used in the copy:** Pinterest for data.

The original build (`site/index.html`) is the starting point for the app page.

## The pitch

You find good data all the time: a chart that explains something, a dataset you'll want again, a story with the numbers behind it. You have data of your own too: downloads in a folder, repos on GitHub, files in a bucket. Most of it gets lost in bookmarks, open tabs, screenshots, notes apps and folders you never open. When you want it back, you can't find it. When you want to share it, you're hunting for the chart, taking a screenshot and writing the caption from scratch.

DataDeck is Pinterest for data: every find on one wall. Paste or drop a link, or paste an image, and it becomes a card: the title, a preview picture, any data files on the page, and a note you type or dictate. Point it at a folder, a GitHub repo or a bucket and every dataset there becomes a card too, beside what you found online. Open the data behind any card and look at it straight away. One search box finds any card as fast as you type, and every card is a plain Markdown file in a folder you own.

When something is worth sharing, any card becomes a post: the picture, a caption and the link. Post it to Bluesky from the app, or open it in X with the caption filled in. You check it and you send it; DataDeck never posts on its own. Most of what you keep stays yours.

If you publish data yourself, the deck also shows where each of your datasets and stories stands: live, in progress, ready to post.

A native desktop app with no browser inside, so a big deck scrolls and filters instantly. Mac first; Windows and Linux to follow.

## Who it's for

**Data curators.** People who collect and keep an eye on data they care about, the way others collect on Pinterest or Cosmos. For example:

- a climate newsletter writer keeping the charts and series she comes back to;
- an economist following GDP, inflation and rates across a dozen sources;
- a student or researcher collecting the evidence for a project;
- a data journalist saving sources and good examples of charts.

**Inner ring: people who wrangle data in public.** Open-data maintainers and people with a publishing pipeline, for whom the deck is also where their own work lives.

## What it does, in short

| | |
|---|---|
| Save | Paste or drop a link, or paste an image; it becomes a card with title, preview, data files and your note. Open the data behind it. |
| Keep | Data from anywhere on one deck: web finds, folders on your disk, GitHub repos, buckets. One search box, all your cards on a wall. Plain files you own; no DataDeck account. Folder, repo and bucket indexing is not built yet (datadeck-gnw). |
| Share, if you want | Any card becomes a post with picture, caption and link. Bluesky from the app; X with the caption filled in. You send it. |
| Status of your own work | For people who publish: where each dataset and story stands (live, in review, ready to post). Reads one publishing pipeline today. |
| Fast | Native, no browser inside. Mac first; Windows and Linux to follow. |

## Core, secondary, tertiary

Rufus, 2026-11-29, pointing at Eagle (https://en.eagle.cool/): "I've got all this media or datasets on my hard disc or on GitHub or whatever, and I just want to have an index of them. This sits alongside me capturing stuff I find online."

- **Core: keep data from anywhere, share if you want.** Web finds and data you already have (folders, repos, buckets) are the same kind of card, as in Eagle, where saved images and local files share one library. "People who keep data" already covers both.
- **Secondary: status of your own work (mission control).** Publish state, ready to post, open tasks. Mostly Rufus's own need; one line on the site at most.
- **Tertiary: the pins update.** A card noticing its data changed.
- **Off the pitch:** the table viewer and cleaning tools.
- **Guard rail:** the index stays index, preview, note and search. No sync, editing, versions or permissions; that way lies a file manager or a data catalogue.

## The site: two pages, both built as landing pages

1. **The feel page:** why people have always kept data insights and shared what they found (John Snow, Nightingale, Booth, Minard, Du Bois), arriving at today and your own deck. The page people would send to a friend. Likely the front page.
2. **The app page:** what DataDeck does, from this pitch: save, keep, share, your own data, fast, download.

Each links to the other. Neither mixes in the other's style.
