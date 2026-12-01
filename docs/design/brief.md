# DataDeck site: design brief

Stage 1 of the design track (designing-look-and-feel skill). Source of truth for what the page says: [narrative.md](narrative.md). This brief covers how it should look and feel. Decisions get written here as Rufus makes them.

## Goal

A launch page for DataDeck that makes one idea land in a few seconds: **one live collection of all the data you care about, yours and tracked, that shows what changed and turns anything into a post**. It sets the DataDeck brand (wordmark, type, colour, signature component) and feels premium and characterful, not run-of-the-mill SaaS.

## Who it's for

Data curators: people who collect and keep an eye on data they care about (economists, climate writers, newsletter authors, data nerds). Inner ring: people who wrangle data in public. They are visually literate, have seen every SaaS template, and respond to craft, density and nerdy precision.

## What the page has to do

| Part | What it needs |
|---|---|
| Hero | The idea in one line plus an animation that shows the product doing its job: collect → see what moved → share. Not an abstract flourish. |
| Collect | Paste a link, it becomes a card; your own data joins the same deck, marked as yours. |
| See what moved | The deck stays current; changes are visible at a glance. |
| Share | Any card becomes a drafted post; you send it. |
| Fast and native | GPUI story: no browser inside, Mac, Windows and Linux. |
| Get it | Download for three platforms. |

Used at 1440 (desktop, main) and 390 (phone, must work, animation simplified is fine).

## Fixed

- Plain HTML/CSS/JS in `site/`, no build step, self-hosted fonts.
- Name: DataDeck.
- Content follows narrative.md (aspirational launch-day copy, no "works today" caveats).
- No publishing without Rufus's yes.

## Decided by Rufus (2026-11-28, after mood board 1)

- **Mono is in the mix, not everywhere.** Rufus first said "I definitely think we want mono", then clarified: "I wasn't saying you had to use monospace… the Datopian brand ideas didn't use monospace. You don't need to use that all everywhere. That might be too much." So: mono for labels, numbers and small parts; reading and display type is open (the Datopian deck used a serif line and Didone year numerals).
- **Images, and this is the direction.** On board 1: "the examples you had were really beautiful and spot on… this is the direction we want to go in". Per picture, in his words:
  - Beetle drawer: "so beautiful".
  - Herbarium specimens: "I like".
  - Split-flap board: liked "mainly because of the yellow. It's just really beautiful."
  - Departure Mono: "sort of cool screenshot", but "I'm not saying to follow it".
  - Barograph: "not so attractive" (though he liked "the instrument pictures" as a kind).
  - Making Software: "a bit cold".
- **The Datopian deck "is maybe more coherent or mixes in here".** Treat it as a strong reference to blend with the object pictures.
- **Match the app.** The deck's chosen design (`DESIGN.md` "The Deck" and `docs/mockups/chosen.html` on main) is the visual base: white, near-black ink, 1px grey rules, IBM Plex Mono for brand, counts, hosts, dates and keys, IBM Plex Sans for titles and prose, square corners, one accent in DataHub orange (`#fb923c` fill, `#ea580c` text). The site may push further (bigger type, images) but must look like the same product.
- **The history of data as imagery and a second story.** From the Datopian deck "Data driving the world forward": Nightingale, Booth, Minard, the Babylonian map, Copernicus, a dated timeline. Resonant for why people curate data insights. Not to be adopted wholesale.
- Mood board 1 was "fine": objects and labelled collections stay in the mix.

## Hypotheses to test on the board (not decisions)

- **Monospace-led type.** Rufus: "I would definitely be going something pretty monospace. I'm not saying for sure, maybe try it."
- **Feel:** "a collector's cabinet that updates itself", with timestamps and terse change lines borrowed from "wire service". Tagline: "Pinterest for data. The pins update."
- **Signature idea:** an item that visibly updates in place, like a split-flap board or a card in a catalogue drawer getting a new stamp.

## Before

The first build (commit `bbaad89`, screenshots in `docs/images/site/`). Rufus: "middle of the road… run-of-the-mill SaaS… no character". The animation was "pretty cool but doesn't really get me to what the product is really doing".

## Done-check for the design track

Feel agreed → mood board reacted to → 2–3 directions as specimens, one picked → wordmark picked → full page built in that direction at 1440 and 390, critiqued, with screenshots and a recording; `docs/brand.md` rewritten to match.

## Direction chosen (2026-11-29, by Claude while Rufus was offline; his to overturn)

Rufus: "just roll forward… record the choices you made". Three specimens were built (`docs/design/directions/`: A The Cabinet, B Departures, C Plates) and reviewed by an independent critic. Choice: **C "Plates" as the base, with B's split-flap device and "Moved overnight" board, and A's specimen labels and vacant cell.**

- Type: Bodoni Moda for the headline and years, Source Serif 4 for reading text, IBM Plex Mono for labels, dates and numbers only, IBM Plex Sans inside the deck (as in the app).
- Colour: white, near-black ink, plate cream inside hard frames, grey rules. **Split-flap yellow `#ffe600` is the fill for anything that changed** (ink text on it; never a yellow page). DataHub orange stays as the small "yours" mark so the site and app still share a colour. Buttons are ink.
- To check with Rufus: yellow for "changed" departs from the app's orange. Alternatives kept: A.html and B.html, and orange-as-changed is a one-variable swap in the site CSS (`--moved`).
- Pixel elephant: tried as the mark (see `docs/design/marks.html`).

## Rufus on the three specimens (2026-11-29): not convinced; build two alternatives to compare

His words: "I'm not so convinced by our direction so far." "The direction is not bad, but… we don't seem to have a lot of monospace anymore. It's totally seemingly disappeared." "We've got a bit overwhelmed by telling the story of data." Specifics:

- Time should run **down the page with the scroll**, not across in a strip ("not nearly as powerful").
- The story of data could be "an illustrated thing on the right that was more of intriguing interest" than the main story, like code.storage's right-hand animation; or a dedicated page.
- Tell "the story of the product on the left in a more conventional way", looking more like the actual app.
- The Golden Gate Bridge photo "is somehow really striking… it could fit behind the 'Pinterest for data', even on the landing page".
- On the tagline: "it's not Pinterest quite for data… well, but it is, maybe… The pins update. I like that idea."
- The original build's animated illustration plus a data story on the right or on its own page felt "much more convincing than the design style we have at the moment".

Instruction: finish the current build, then compare three: (1) **Plates** (the current blend); (2) **Deck**: "more like our original kind of cool animation, but with the updated design energy… fonts, and making it a bit more unconventional"; (3) **Hybrid**: "the main app on the left" and "something scrollable on the right, the story on the right".

## Shipped as a preview (2026-11-29, Rufus offline: "just roll forward… ship things, including getting this site up somewhere")

Live at https://datadeck-rufuspollock.flowershow.me (Flowershow site `datadeck`; publish with `fl --name datadeck --yes site`). Directory URLs do not resolve there, so links use explicit `index.html`.

| Page | Path | What it is |
|---|---|---|
| Front page, **Hybrid** | `site/index.html` | Bridge photo behind the headline with a three-card deck looping collect, moved, share; the product on the left in the app's look; "data through the ages" running down the right with the scroll. Built to Rufus's description. |
| **Deck** | `site/deck/index.html` | The original tilted deck animation reborn; the page as the deck's overnight log; mono-led, app orange. |
| **Plates** | `site/plates/index.html` | The Datopian manner: Didone years, dated plates stepping down the page, the deck as plate 2027. |

All three were critiqued by an independent reviewer and fixed. Choices made without Rufus, all his to overturn:

1. Hybrid is the front page (closest to what he asked for; strongest app mocks).
2. On the front page "changed" is split-flap yellow `#ffe600`; orange marks "yours". Deck keeps the app's orange throughout, so both can be compared live.
3. The pixel elephant pushing a card is used small as the mark and favicon on all three.
4. The story is frozen to one date, 2 March 2027, and the figures in the mocks (CO₂ 426.9 ppm, GDP +2.1%, Bank Rate) are illustrative launch-day fiction.
5. Download buttons point at the GitHub releases page; there is no signed build yet.

Later, if wanted: a dedicated "Data through the ages" page; real photographs for the Babylonian map and Copernicus stops (currently drawn diagrams); a custom domain; bringing `PRODUCT.md` and the app's accent in line with whatever is chosen.

## Rufus on the live preview (2026-11-29): "this is ugly"

His words: "this is ugly… you need to get rid of that ugly wide dashboard. it looks terrible. there is no elegance. i don't think we show that at all and just have pinterest for data and move to top right." "not convinced this picture works [the bridge]. it makes sense for data driving the world forward. i would have rotating images from our list e.g. john snow map, then others. you have discrete annotations of what it is. this would get rid of scroll on right of history which i'm not sure works." He asked what could come back from (a) "the actual app we have built" and (b) "the original saas-y mockup", to see the other options, and "have you studied actual deck feel".

Honest answer recorded: the three builds drew their own imitations of the app from one mockup screenshot and DESIGN.md. The real app has since been built on main (`docs/mockups/shots/app-1..6.png`, `docs/images/deck-list.png`) and is more elegant than any of the invented dashboards. Version 4 uses the real screenshots.

**Version 4 plan:** hero = rotating historic data images (John Snow's cholera map first, then Nightingale, Minard, Du Bois, Playfair, Booth), each with a discreet annotation; "Pinterest for data. The pins update." in a compact block top right; no dashboard in the hero; no bridge; no right-hand history column. Below: the first build's calm two-column layout (words left, picture right, sticky) with the real app's screens as the pictures. Type and accent follow the real app: Plex Mono and Plex Sans, orange.

Follow-up from Rufus (2026-11-29): "the original demo had this cool animation… you also don't have to use actual app screenshots. do something cooler if that is better. more it was about using some elements of the style." And: "make sure you keep a backup of current version for comparison." So version 4's product pictures are the original tilted-deck animation, made more elegant in the app's style, not static screenshots. Backup: git tag `site-preview-v3` marks the site as first published; when version 4 becomes the front page the Hybrid moves to `site/hybrid/` and stays live beside Deck and Plates.

## Rufus rereads the original build (2026-11-29, after the reboot)

His words: "the more i look at it the better i think it is actually. 'everything your own or found in one deck'… it's pretty brilliant actually as a first pass… also in the design. super clean the animation… i'm not saying go with it but i'm saying it is actually very good." So the original build is the bar: any new direction is shown side by side with it and has to beat it. Its headline idea ("the data you own and the data you find") is now the narrative's headline ([core-narrative.md](core-narrative.md)).

## Mark and wordmark chosen (2026-11-29)

Rufus on marks round 2 (`marks-2/`): "I love this work… Totally agree with the results… go with your recommendations. They're perfect." Chosen: **the hand** (a fanned hand of thin cards) as the mark, **the solid hand** as the 16 px favicon, and **DATADECK in tracked Iosevka caps** as the wordmark. The fanned-open animation goes with the mark.

He also liked the board page's own look as inspiration for the app and the site: "the writing… the way it's displayed, looks really beautiful… the weighting, the colouring… the black-and-white background for cards… even though the lettering is very small, it's extremely readable… it feels quite data-y." Not to change the main page now; a reference for later.

## Headings (2026-11-30)

Home page headings stay in Plex Sans semibold. Tried Iosevka 600 on the hero (too thin and tall, clashed with Plex Sans) and Plex Mono 600 (Rufus: go back to Plex Sans). The heavy mono he liked on tryinbox.app is a system fallback, not Iosevka. A full Iosevka setup (Aile, Etoile, weights) is being explored as a separate mockup. Story page: no picture captions or per-image credits (all public domain/CC0; sources in `site/feel/img/CREDITS.md`).

## Type: setup E shipped (2026-12-01)

Rufus picked setup E from the Iosevka mockup (`docs/design/iosevka/`), with the hero brought down to about A's size. Home page and site chrome: Iosevka Extended 800 for headings and the DATADECK wordmark, Iosevka Aile 400 for reading text, Iosevka Extended 400–500 for details (nav, buttons, labels, the card snippet). The hero eyebrow is "Think Pinterest for data, stored as files you own." in orange (#c2410c). "in one deck." always starts its own line. The story page keeps Bodoni and Source Serif.

Later the same day Rufus switched to setup A for the headings: Iosevka Etoile 800 for headings, Iosevka Aile 400 for reading text, Iosevka Extended for the nav, wordmark, details and code. The eyebrow now reads "Pinterest for data, stored as files you own." (not "Think Pinterest…"). On desktop "Collect data, charts" sits on one line.
