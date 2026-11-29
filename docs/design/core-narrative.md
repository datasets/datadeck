# DataDeck: the core narrative (draft 6)

Track 1 of the [reboot](reboot.md). Draft 6 (2026-11-29): draft 1's line, the reader from draft 3, the headline from the original build, and the Eagle-style index in the core. Version history and every build so far: the review page linked from Beads task datadeck-m5o.

## Summary

- **Headline:** "Collect data, charts and insights, in one deck." (2026-11-30; before that "Data, charts and insights you care about, in one deck.") (was "Everything you own and find, in one deck."; "own" was too strong and "everything" too vague. Options in [lines.md](lines.md).)
- **Hero description:** "Curate data and insights from anywhere as cards on one deck: a find on the web, a folder on your disk, a GitHub repo, a bucket. Share if you want."
- **Positioning line, not in the hero:** "The deck for people who keep data and share what they find." (draft 1; Rufus dislikes "for people" in the hero, which pigeonholes)
- **Hook:** "Pinterest for data", used in the body copy, not the headline.
- **Core:** keep data from anywhere (a web find, a folder on your disk, a GitHub repo, a bucket) as the same kind of card, Eagle-style. Share if you want.
- **Secondary:** the status of your own work (mission control).
- **Tertiary:** the pins update.
- **Limit:** the index stays index, preview, note and search, so it never turns into a file manager.
- **Site:** two landing pages. The original build is the starting point for the app page; only the feel page is a new build.

## The pitch

**The problem.** You find good data all the time: a chart that explains something, a dataset you'll want again, a story with the numbers behind it. You have data of your own too: downloads in a folder, repos on GitHub, files in a bucket. Most of it gets lost in tabs, bookmarks, screenshots and folders you never open.

**What DataDeck does:**

- **Save what you find.** Paste or drop a link, or paste an image, and it becomes a card: title, preview, the data files on the page, and a note you type or dictate.
- **Index what you have.** Point it at a folder, a GitHub repo or a bucket, and every dataset there becomes a card too. Not built yet (datadeck-gnw).
- **One deck.** Your own data and your finds side by side on one wall, like Pinterest for data. One search box finds anything as you type.
- **Look inside.** Open the data behind any card straight away.
- **Share if you want.** Any card becomes a post: picture, caption, link. Bluesky from the app; X with the caption filled in. You send it; DataDeck never posts on its own.
- **See where your work stands.** If you publish data, each dataset and story shows its state: live, in progress, ready to post.
- **Yours.** Every card is a plain Markdown file in a folder you own. No DataDeck account.
- **Fast.** A native desktop app with no browser inside, so a big deck scrolls and filters instantly. Mac first; Windows and Linux to follow.

## Who it's for

**Data curators**: people who collect and keep an eye on data they care about, the way others collect on Pinterest or Eagle.

- A climate newsletter writer keeping the charts and series she comes back to.
- An economist following GDP, inflation and rates across a dozen sources.
- A student or researcher collecting evidence for a project.
- A data journalist saving sources and good charts.

**Inner ring: people who wrangle data.** Open-data maintainers, analysts, anyone with datasets of their own or a publishing pipeline, for whom the deck is also where their own work lives.

## Core, secondary, tertiary

Rufus, 2026-11-29, pointing at Eagle (https://en.eagle.cool/): "I've got all this media or datasets on my hard disc or on GitHub or whatever, and I just want to have an index of them. This sits alongside me capturing stuff I find online."

- **Core: keep data from anywhere, share if you want.** Web finds and data you already have are the same kind of card, as in Eagle, where saved images and local files share one library.
- **Secondary: status of your own work (mission control).** Publish state, ready to post, open tasks. One line on the site at most.
- **Tertiary: the pins update.** A card noticing its data changed.
- **Off the pitch:** the table viewer and cleaning tools.
- **Guard rail:** no sync, editing, versions or permissions.

## The site: two landing pages

1. **App page:** the original build (`site/index.html`), with these words. Rufus on rereading it: "pretty brilliant actually as a first pass… super clean the animation". It is the bar any new look has to beat.
2. **Feel page:** why people have always kept data and shared what they found (John Snow, Nightingale, Booth, Minard, Du Bois), arriving at today and your own deck. Its own look, linked to and from the app page.

## What "deck" means

Rufus (2026-11-29): "the story of the deck doesn't really come across. What do we mean by a data deck? Do we mean a deck of cards?"

Three readings are available:

- **A deck of cards (recommended).** Every saved thing (a web find, a dataset folder, a repo, a chart) is a card. Your collection is your deck. You shuffle it with search, lay it out on the wall, and deal a card out when you share it. It fits curating and collecting, and it is what the app already shows: cards on a wall.
- **A ship's or command deck.** Where you see everything and steer. It fits mission control, which is secondary now.
- **A slide deck.** Presenting. It fits sharing, but suggests slides, which DataDeck doesn't make.

How it should come across: the mark (a deck of thin cards), the hero animation (cards, not rows), and a few card words in the copy ("every find becomes a card", "deal it out to share"), used lightly.
