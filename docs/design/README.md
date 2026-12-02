# DataDeck site design: index and history

Everything made for the DataDeck site and brand, in order, with where it lives and what Rufus said. Current brand: [docs/brand.md](../brand.md). Rufus's reactions in his words: [brief.md](brief.md).

Live site: https://datadeck.datahub.io (Flowershow, published from `site/` on every push to `main`). Rows 1–13 were the first round on the old `site` branch (28–29 Nov, all superseded); rows 14 on are the reboot (30 Nov–1 Dec), which is what shipped.

## Review pages (private Claude artifacts)

Owned by Rufus; share from each page's Share menu. A local copy of each sits in the folder named.

| Page | Link | Local copy | Outcome |
| --- | --- | --- | --- |
| Mood board, round 1–2 | https://claude.ai/artifact/9HuprLSRh8vvzr2QrRbVkq | `mood/` | Superseded (first round) |
| Direction specimens A/B/C | https://claude.ai/artifact/TjsCo6pBu2hAZdCH1dpEWF | `directions/` | Rejected (first round) |
| Reboot review: narrative, two landing pages | https://claude.ai/artifact/XA7LRSWZCcQg8x8iDKUptt | `core-narrative.md`, `lines.md` | Narrative and lines agreed |
| Type and mark, round 1 | https://claude.ai/artifact/XNJh6PcYyhcRAUJQ1Wy5ob | `type-mark/` | Led to round 2 |
| Marks, round 2 (13 marks, 8 wordmarks, animations) | https://claude.ai/artifact/2GX83W14vfbnjQeT4fx6G1 | `marks-2/` | Hand of cards + DATADECK chosen; Rufus liked the board's own look |
| Elephant, squarer and animated | https://claude.ai/artifact/87dYLzMFVC89897qmmegfu | `elephant/` | Open: bead datadeck-wtb |
| Iosevka type setups (Now, A–E) | https://claude.ai/artifact/VNct5wQtWchBQhZcN3Jmb7 | `iosevka/` | E shipped, then A's headings with E's nav and details |

## Timeline

| # | What | Where | Rufus's verdict |
|---|---|---|---|
| 1 | **Original build** ("v1"): white page, words left, tilted 3D deck animation right; first brand guide; three direction cards | Now the front page again: `site/index.html`, `style.css`, `deck.js`. First made in commit `bbaad89` (its screenshots and videos are in that commit under `docs/images/site/` and `docs/videos/`). Direction cards: `docs/design/directions.html` | "middle of the road… run-of-the-mill SaaS… no character"; animation "pretty cool but doesn't really get me to what the product is really doing". Later: "go back to original and we have to work from there". |
| 2 | **Narrative**, drafts 1–3: future press release, reader, big idea, tagline | `narrative.md` (draft 3 plus the "data has always moved the world" section). Draft 2 ("Strava for your data") is commit `cb6614e` | Draft 2: reader too narrow, wanted the A+B pairing back. Draft 3 direction agreed: data curators, one deck, cross-platform. On the tagline: "it's not Pinterest quite for data… well, but it is, maybe… The pins update. I like that idea." |
| 3 | **Design brief** and running log of decisions | `brief.md` | The log itself. |
| 4 | **Mood board**, rounds 1 and 2 | `mood/board.html` with images beside it; every candidate with kept/held/dropped in `moodboard-candidates.md`. Also a private Claude artifact: https://claude.ai/artifact/9HuprLSRh8vvzr2QrRbVkq | "really beautiful and spot on". Beetle drawer "so beautiful"; herbarium liked; split-flap board for "the yellow"; Departure Mono "cool" but not to follow; barograph "not so attractive"; Making Software "a bit cold". Round 2 (historic data graphics): "I have no idea" which pull. |
| 5 | **Front-page story** options and outline | `page-story.md` | Not separately judged; the pages built on it were rejected. |
| 6 | **Three direction specimens**: A Cabinet, B Departures, C Plates | `directions/A.html`, `B.html`, `C.html`, comparison page `directions/index.html`, captures in `directions/shots/`. Private artifact: https://claude.ai/artifact/TjsCo6pBu2hAZdCH1dpEWF | "I'm not so convinced by our direction so far"; monospace "totally seemingly disappeared"; "overwhelmed by telling the story of data"; time should run down the page, not across. |
| 7 | **Mark options**: two pixel elephants, lockup, flap, drawer, wordmark | `marks.html`, `marks/*.svg`, capture `marks/marks-1440.jpg` | Not yet reviewed. The elephant was his idea. |
| 8 | **Plates** full page | `site/plates/` · capture `docs/images/site/plates-hero.jpg` · video `docs/videos/site-plates-desktop.mp4` | Part of the rejected set. |
| 9 | **Deck** full page: mono overnight log with the tilted deck rebuilt | `site/deck/` · `docs/images/site/deck-hero.jpg` · `docs/videos/site-deck-desktop.mp4` | "it looks terrible the new animation. you can't use this style unchanged with original design." |
| 10 | **Hybrid** full page: bridge hero with a three-card deck, product left, history timeline right | `site/hybrid/` · `docs/images/site/hybrid-*.jpg` · `docs/videos/site-hybrid-*.mp4` | "this is ugly… get rid of that ugly wide dashboard… there is no elegance"; not convinced by the bridge picture or the history scroll on the right. |
| 11 | **Brand guide v2** (written for the Hybrid) | git history of `docs/brand.md` | Superseded by brand v3 (2026-12-02). |
| 12 | **v4**: a few rotating historic images (John Snow first) with captions, headline top right, plain product rows | `site/v4/` · `docs/images/site/v4-hero.jpg` | Not reviewed; finished as the reboot was called. |
| 13 | **Reboot plan** and fresh-session handoff | `reboot.md` | Agreed in outline: narrative first, then feel, two directions. |
| 14 | **Core narrative** and lines: "Collect data, charts and insights, in one deck"; Pinterest for data as the hook | `core-narrative.md`, `lines.md` | Agreed; "Share if you want." |
| 15 | **Two landing pages**: the original build refreshed as the home page, and the story page ("Data has always moved the world.", Uruk tablet onwards) | `site/index.md`, `site/story.md`; old builds in `archive/site-builds/` | Original "pretty brilliant… super clean"; story page kept its Bodoni |
| 16 | **Mark and wordmark**: hand of cards, DATADECK; favicon; fan animation in nav and footer | `marks-2/`, `site/img/`, `site/js/logo.js` | "The animation is now super cool" |
| 17 | **Flowershow site** with navbar, footer, changelog, social images, datadeck.datahub.io | `site/config.json`, `site/custom.css` | Live |
| 18 | **Headings**: Iosevka hero (too thin), Plex Mono (no), back to Plex Sans; then the Iosevka mockup; E shipped; then Etoile headings (A) with Extended for nav and code | `iosevka/`, `brief.md` | Current: Etoile + Aile + Extended |
| 19 | **No captions** on the story page; preference logged in the skills repo | `site/story.md`; `designing-look-and-feel/principles.md` | Done |
| 20 | **Download page**: one big button for your platform, three build cards, notes below; Intel Mac dropped | `site/download.md`, `site/css/download.css` | "perfect job. beautiful." |

Git tag `site-preview-v3` is the site as first published (Hybrid as front page). The original's own capture today: `docs/images/site/original-hero.jpg`.

## Reviews by subagents

Each stage was critiqued before Rufus saw it. The reviews were not saved as files; their main points, as applied or noted:

- **Narrative draft 1 → 2:** a feature list with a safe blended recommendation; told as one story instead. **Draft 3:** "the pins update" over-promises unless the page says what "update" means for each kind of card (repo, data file, web page); Mac-only shortcuts on a cross-platform app; "no accounts" beside posting to X.
- **Mood board 1:** nothing showed data looking beautiful or a grid of equal items; the frame sat too close to the rejected first build; too safe. Led to the beetle drawer and barograph being added.
- **Direction specimens:** A clear but safe; B most flair but borrowed from Departure Mono; C the only one joining history and product. Recommended C plus B's yellow and A's labels (Rufus then rejected the set).
- **Three full pages:** Hybrid's hero showed a photo, not the product; a floating button covered content; dates contradicted each other; Mac-only key hints. Deck's rows were unreadable texture and everything was mono. Plates ran time sideways and had lost its mono.

## Source material

- `~/Downloads/datopian-brand-ideas.pdf`: Rufus's Datopian deck, "Data driving the world forward" (not in the repo).
- The real app: `docs/mockups/shots/app-1..6.png`, `docs/images/deck-list.png` and `DESIGN.md` on `main`.
- Rufus's reference archive: `~/src/rufuspollock/ux-patterns`. His process: the `designing-look-and-feel` skill in `~/src/rufuspollock/skills`.
