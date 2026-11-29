# Deck mockups

Three directions for the new DataDeck shell (Mine, Found, Post), plus one Post-first option that came out of critique. Brief: [app design brief](../plans/2026-11-28-app-design.md). Bead: `datadeck-a7j`.

Open [index.html](index.html) for the side-by-side page: feel, before, information architecture, references, the directions, GPUI checks, critique and recommendation.

## Decision (2026-11-28)

Rufus chose **A's design with three switchable views**: List (A's ledger, the first-run home), Wall (C's charts-only layout redrawn in A's style) and Triage (D's one-at-a-time deck in A's style). Light only, no dark mode. Not C's look: no warm background, no rounded corners, and A's balance of Plex Sans and Plex Mono (not more mono than A). After the pick the accent changed from raspberry to DataHub's orange (`#fb923c` fills with ink text, `#ea580c` for accent text), matching the hero buttons on datahub.io. Live mockup: [chosen.html](chosen.html). Written up in [DESIGN.md](../../DESIGN.md), section "The Deck".

| List | Wall | Triage |
| --- | --- | --- |
| ![List](shots/chosen-1.png) | ![Wall](shots/chosen-2.png) | ![Triage](shots/chosen-3.png) |

Search and Post stay as drawn in A, redrawn with the orange accent: [search](shots/chosen-4.png), [post](shots/chosen-5.png). Mockups A to D keep the colours they were reviewed in.

Keep this folder. [index.html](index.html) is the reference for how the direction was reached: feel, references, the four options, critique and the decision.

## Built (2026-11-29)

The Deck is built. Screenshots of the real app at 1280×800, taken with `scripts/shoot-app.sh` (Factory from `~/src/datasets/factory`, captures from `tests/fixtures/config`), sit beside the mockups in [index.html](index.html), section "Built", with the known differences.

| List | Wall | Triage |
| --- | --- | --- |
| ![List](shots/app-1.png) | ![Wall](shots/app-2.png) | ![Triage](shots/app-3.png) |

Also: [search “co2”](shots/app-4.png), [Post](shots/app-5.png), [capture panel](shots/app-6.png).

## Recommendation (before the decision)

Build a blend on B's structure in a light palette. Mine is B's status board (Review, Live and Posted columns, groups by what needs you, inspector on the right) with A's chart thumbnails in the rows. Found is a uniform grid of C's chart-first cards. Search is B's ⌘K palette, which also captures a pasted link. Post lives in the inspector, and D's triage deck is the home screen whenever something is waiting to be posted, under C's status sentence. Light paper with one accent rather than dark: the charts are drawn on white and sit naturally on paper, it continues the viewer's look, and it avoids the dark dev-tool look both reviewers called generic. Everything in the blend is a fixed-height list, a uniform grid or a side panel, so it is straightforward in GPUI. Colours and type stay provisional until `docs/brand.md` lands on branch `site`.

## Directions

| | Home | Search "co2" | Post |
| --- | --- | --- | --- |
| [A · Ledger](a-ledger.html) | ![A home](shots/a-ledger-1.png) | ![A search](shots/a-ledger-2.png) | ![A post](shots/a-ledger-3.png) |
| [B · Console](b-console.html) | ![B home](shots/b-console-1.png) | ![B search](shots/b-console-2.png) | ![B post](shots/b-console-3.png) |
| [C · Wall](c-wall.html) | ![C home](shots/c-wall-1.png) | ![C search](shots/c-wall-2.png) | ![C post](shots/c-wall-3.png) |
| [D · Triage deck](d-triage.html) | ![D home](shots/d-triage-1.png) | | |

- **A · Ledger.** One sheet: Mine as a dense ledger, Found beside it, Post in the right column. Plex Sans and Plex Mono, white, one raspberry accent. Closest to today's viewer. Useful but plain.
- **B · Console.** Mission control: status board with Review, Live and Posted columns, inspector, ⌘K palette. Geist, graphite, amber. Most scalable; closest to Linear and Raycast.
- **C · Wall.** Pinboard: Mine and Found as chart-first cards under a status sentence; post sheet edited in the preview. Newsreader, warm paper, vermilion. Most attractive; least dense; masonry is hard in GPUI.
- **D · Triage deck.** Post is the home: one card at a time, Post, Queue or Skip. One screen, added after critique.

## Data

Mine uses real rows read on 2026-11-28 from `~/src/datasets/factory`: `publications.csv`, `inventory/datasets-repos.csv`, `releases/*/PROMOTION.md` and `releases/QUEUE.md`. The headline facts are real: 12 stories live, 10 with promotion copy written for six channels, none approved or posted, and 16 of 168 dataset repos returning 404 on DataHub. The X caption in the composer is the real copy from `releases/arctic-sea-ice/PROMOTION.md`. Task counts per story come from the read-after beads named in `QUEUE.md` and were not re-checked in Beads.

Found is illustrative: the capture inbox is empty, so the six cards reuse the sample links from the current screenshots. Hosts, file names and thumbnails are real pages captured on 2026-11-28. The Found caption in B's composer is invented.

## Critique notes

Two subagents reviewed the first round independently, without seeing a recommendation.

**Art director (looks).** Scores before fixes: A beauty 5, use 8; B 6 and 7; C 7.5 and 5.

- All three overused the alert colour. "Copy ready, not posted" in red on nine rows meant nothing was urgent.
- The charts were missing from Mine in A and B, and cropped and illegible in C.
- B: hero numbers were a dashboard cliché and clipped; four accent colours; white chart glaring on black; a wide sidebar for five items.
- C: a red pill on nearly every card; about 10 of 188 items visible; search left ragged holes; the composer showed the caption twice.
- A and B were one layout in two skins. Only C's home differed.
- Distinctive ideas worth keeping: B's status columns and palette, C's status sentence and X preview, A's grouping.
- Missing: empty, capturing, posted, outbox and failure states, and a daring option that makes Post the home.
- Would take forward: C's voice on A's skeleton, light, one accent, B's status dots and palette.

**Product designer and GPUI engineer (structure).**

- The stage line (draft, review, live, posted) is not linear on real data: live is per venue ("live on site, draft on DataHub") and posted is per channel. Datasets have no draft or review. Use two axes: Published and Posted (n of channels).
- Counts disagreed between directions (12 live in A and B, "ten" in C), and only one of 16 broken pages was listed.
- Rows showed the venue, not the live URL; "1 task" did not say which; the age column was unlabelled.
- Search: A's two columns are the most stable; B's palette is good for jumps but hides status; C's filtered wall loses rank. Capture on paste needs an explicit first row.
- Post belongs in a right-hand panel so the list stays visible while working through nine stories. Missing everywhere: per-channel text, approval (PROMOTION.md has an empty `approve:` field), outbox with failed and retry, alt text, account identity, and X counting a link as 23 characters.
- Found should be a uniform grid, not a list.
- GPUI: masonry has no primitive and cannot be virtualised; inset shadows are probably unsupported; fonts must be TTF or OTF; rounded image clipping is uncertain. Everything else is buildable.
- Would build: B's shell with A's rows, and drop C's wall.

**Applied.**

- Rows grouped by reason, stated once in the group heading. Red kept for broken pages.
- Chart thumbnails in A's rows. Charts shown whole on a mat in B's inspector and C's cards.
- Stage split into Review and Live marks plus a Posted count (0/6); a dash where a stage does not apply.
- Counts made consistent; the 404 pages are a group of 16 with "show all".
- B: compact readout, no sidebar glyphs, two accents, full URL and task name in the inspector, web search action removed.
- C: no default badge, post sheet edited in the preview with image, alt text and write-back shown.
- Character counts use 23 for the link.
- D added as the Post-first option.

**Not applied, and why.**

- Dropping C: the two reviewers disagree, so it stays for Rufus to judge.
- One search treatment: kept different in each direction for comparison. Recommendation is the palette.
- Missing states (first run, capture in progress, posted, outbox, failures, narrow window) and per-channel editing: to be mocked for the chosen direction only.
- The explicit "Capture https://…" row on paste is described in the IA but not drawn.

## Buildable in GPUI

The mockups use flex layout, solid fills, 1px borders, small radii, images, bundled fonts and plain shadows. No blur, blend modes, gradients or CSS grid. Known gaps are listed in index.html section 6; the only structural one is C's masonry.

## Files

- `data.js`: shared real data. `notes.js`: text for index.html.
- `shoot.sh a-ledger b-console c-wall`: re-render screenshots (1280×800 at 2x) with headless Chrome. Each mockup takes `?s=1|2|3` to show one screen. `SCREENS=5 ./shoot.sh chosen` for the chosen mockup.
- `references/`: eight reference captures. `img/mine/`: Factory promo charts. `img/found/`: captured page thumbnails. `fonts/`: Geist and Newsreader (OFL), used by B, C and D only.
