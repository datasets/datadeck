# DataDeck narrative (draft 2)

Stage 1 of the site work: what we are trying to say, before content or design. Written as the press release for launch day, describing the product as it will be, not as it is today. Quotes are illustrative. Rough on purpose: react to it, don't polish it. Draft 1 was critiqued by a subagent; its main points are applied here (one story instead of a feature list, a narrower reader, and a sharper big idea taken from the vision notes).

## Press release from the future

**DataDeck: when your data changes, the post is already written**

*A native Mac app for people who maintain lots of data in public. It watches your repos and your finds, shows what moved, and drafts the post.*

**Launch day, 2027.** You maintain forty datasets on GitHub, a publishing pipeline and a folder of things you mean to write about. Something changes every week. A new year of figures lands, a story goes live, you find a better source. Almost none of it gets posted, because posting means hunting for the chart, taking a screenshot, writing a caption and opening four tabs. Today we're releasing DataDeck, which fixes that.

**One morning with DataDeck.** You open the deck. Overnight, `co2-ppm` picked up a new month and `un-population` went live as 2.1.0. Yesterday you pasted a link to a new ECB rates file, and it's now a card with its chart and a note. Each of these items has a post already drafted: chart, one-line caption, link. You edit one word on the population post and press ⌘↩. It goes to X and to DataHub. The other two wait for you.

**How it works.** DataDeck reads the state your work already keeps: commits, release tags, your pipeline's publication list and your folders. You don't maintain a new database. Anything you find on the web goes on the same deck as a card, stored as a plain Markdown file. Every item shows when it last changed and whether it's draft, in review or live. One search box finds anything. Every item can become a post. DataDeck drafts the post; you choose what to send. It never posts on its own.

**Quote (illustrative).** "I'd open my laptop to post one chart and lose an hour finding it. Now I open the deck, see what moved this week, and the post is half-written before I've decided to send it." — an open-data maintainer in the preview

**Founder quote (illustrative).** "I post more about my data when I can see it. So DataDeck shows me, and writes the first draft." — Rufus Pollock

**Fast because it's native.** DataDeck is a real Mac app built on GPUI, the GPU framework behind the Zed editor. There's no browser inside, so a deck of a thousand items filters as fast as you type.

**Availability.** Free for Mac. Your finds are Markdown files and your status comes from your own repos, so you can leave whenever you like.

## The reader

One person who maintains 20 to 100 public datasets or data stories (GitHub repos, a publishing pipeline, folders) and already posts charts on X or Bluesky now and then. Today they check GitHub tabs and a `publications.csv`, screenshot a chart, and write the caption in X. Mostly they don't post at all. Not posting is the real competitor.

Second ring, later: data journalists, researchers and newsletter writers who collect sources more than they maintain them.

## The big idea (needs a decision)

What *is* DataDeck, in one picture? This choice drives the hero, the animation and the look.

- **A. Mission control.** A wall of status for everything you own. Picture: a big board. Risk: a monitoring tool, with Post bolted on.
- **B. The loop: found → kept → posted.** Picture: inputs on one side, a feed of posts on the other. Risk: reads as three features, not one thing.
- **C. Lightroom for data.** Import everything, flag the keepers, share them. Picture: a contact sheet of datasets. Risk: a borrowed frame; datasets aren't developed like photos.
- **D. Strava for your data.** The work happens anyway (commits, releases, finds). DataDeck turns that activity into something worth showing. Picture: a terse, timestamped feed of what changed. One line ticks to `live` and its post card slides out beside it, ready to send. *Every time your data changes, DataDeck has the post ready.*

**Recommendation: D.** It comes from your own note that "looking at his own datasets often prompts a post about them". It also explains why mission control and a social manager belong in one app: status is the prompt to post. The cost is that Found becomes a second source in the feed rather than a co-headline, even though capture is the most finished part today. Draft 1 recommended B told through C, which the critique rightly called the safe middle.

## Positioning, in one line

For people who maintain lots of data in public, DataDeck turns what changed into posts, drafted and waiting, instead of screenshots and good intentions.

Candidate taglines:

1. When your data changes, the post is already written.
2. Know what you've got. Post what's good.
3. Your data's wire service.

## Feel (first pass)

Candidate feel phrases:

1. **"Your data's wire service."** Terse, timestamped; every item is a dispatch. It suits monospace type and builds the urge to post into the look.
2. **"A field notebook with a flight deck inside."** Personal and plain on the outside, precise and fast underneath.
3. **"The quiet control room."** Everything visible, calm, instant. Pleasant, but the blandest of the three.

Character: confident, plain-spoken, a bit nerdy and proud of it, fast, personal (your data, not your team's), no corporate gloss.

**What we are not:**

- A BI dashboard or analytics tool: no charts of charts.
- A data catalogue for enterprises: no governance, lineage or seats.
- A host or publisher. Your repos and DataHub do that; DataDeck points at them.
- A notebook or spreadsheet. A viewer exists for a quick look, and it isn't the point.
- A team or cloud tool. There are no accounts; it's local files.
- An engagement autoposter. It never posts without you, and the tone isn't AI-written.
- A generic SaaS page with a gradient hero, three feature cards and a logo strip.
- Twee or scrapbooky.

## Decisions for Rufus

1. **Big idea:** A, B, C or D? Recommended: D, Strava for your data.
2. **Is posting the product?** Recommended: yes. Mine and Found feed posts. This commits us to building posting before launch.
3. **Own data first, finds second?** Recommended: yes. Finds join the feed as a second source.
4. **Drafts only, no auto-posting at launch?** Recommended: yes. It drafts everything and you send with one key.
5. **Feel phrase:** Recommended: "Your data's wire service", with "field notebook / flight deck" as backup.
