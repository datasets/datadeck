# DataDeck brand

Version 3, 2026-12-02. Agreed with Rufus in the 30 Nov–1 Dec sessions. The reference build is the live site, https://datadeck.datahub.io (source `site/`). How it was reached, with every review page: [design index](design/README.md). Rufus's own words: [brief.md](design/brief.md). Narrative: [core-narrative.md](design/core-narrative.md); lines and options: [lines.md](design/lines.md).

## What it is, in a line

**Collect data, charts and insights, in one deck.** Hook: **Pinterest for data**, stored as files you own. Curate data and insights from anywhere as cards on one deck: a find on the web, a folder on your disk, a GitHub repo, a bucket. Share if you want.

"Deck" means a deck of cards: everything you keep is the same kind of card.

## Name and mark

- Written **DataDeck**; wordmark **DATADECK** in Iosevka Extended 800, tracked caps (0.14em).
- Mark: a fanned hand of three thin cards, the front one with an orange pip (`site/img/logo.svg`). In the nav and footer it fans open on load and flicks on hover (`site/js/logo.js`, `site/custom.css`); still under reduced motion.
- Favicon: the hand in white on a black rounded square, cards small enough to leave room (`site/img/favicon.svg`).
- The elephant is still being explored (bead datadeck-wtb); it is not the mark.

## Type

| Role | Font | Where |
| --- | --- | --- |
| Headings | Iosevka Etoile 800 | Home and download pages: hero, section headings |
| Reading text | Iosevka Aile 400 | Paragraphs, standfirsts |
| Details and code | Iosevka Extended 400–500 | Wordmark (800), nav, buttons, labels, small print, code snippets, the deck animation |
| Story page | Bodoni Moda headlines and years, Source Serif 4 text | `/story` only: its own look, on purpose |

Files are Latin subsets in `site/fonts/` (licences in `LICENCES.md`). The hero keeps "Collect data, charts" on one line on desktop and "in one deck." on its own line everywhere.

## Colour

| Role | Hex | Use |
| --- | --- | --- |
| Paper | `#ffffff` | Every surface |
| Ink | `#111111` | Text, buttons |
| Mute | `#6a6a6a` | Secondary text, small print |
| Rule | `#dcdcdc` | 1px dividers and card edges |
| Wash | `#f6f6f5` | Code snippets, the deck stage |
| Accent | `#c2410c` | The eyebrow line ("Pinterest for data, …"); readable orange on white |
| Pip | `#ea580c` | The pip on the mark |
| Live | `#aa4169` | Highlights inside the deck animation (search hits, the current card) |

## Principles

- No captions under pictures, and no per-image credit lines, unless the reader really needs one; sources go in a credits file (`site/feel/img/CREDITS.md`). General version: `designing-look-and-feel/principles.md` in `~/src/rufuspollock/skills`.
- Downloads: get-and-go first (one big button for the visitor's platform), instructions below. Apple silicon only on Mac.
- Plain sentences, real things ("a GitHub repo, a bucket"), no hype words. Write as if the app is built.
