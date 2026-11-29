# Site reboot (2026-11-29)

Rufus: "we need… to reboot… we've got in a dead end. before animations etc we need to get basics right. what is the core narrative we are telling. and separately we have to sort the actual design feel / moodboard." On the last build: "it looks terrible the new animation. you can't use this style unchanged with original design. go back to original and we have to work from there."

## What went wrong

Five full pages were built before two basics were settled: one agreed sentence for what DataDeck is, and one agreed feel. Each build then mixed sources that don't belong together (historic plates, the app's look, a new mono style, the original animation). No more page builds or animation until both tracks below are signed off.

## State

- Front page is the **original first build** again (`site/index.html`), unchanged. Work starts from here.
- Kept for reference, not for development: `site/hybrid/`, `site/v4/` (rotating historic images, headline top right), `site/deck/`, `site/plates/`. Git tag `site-preview-v3` marks the first published state.
- Reusable material: the mood board (`docs/design/mood/board.html`), Rufus's reactions in `docs/design/brief.md`, the mark options, the narrative drafts.

## Track 1: the core narrative

One page, no design. What DataDeck is in a sentence; who it is for; the three or four things the page must say, in order; what is left out. Open question to settle first: does "data moving the world forward" belong on the product page at all, or on its own page.

## Track 2: design feel

Rufus's two directions, in his words: "one follow heavily the datopian brand stuff but with some tweaks… and the other the original saas direction or modified in some way". Each gets a small mood board and then ONE static hero specimen. No animation at this stage. The descriptions below are Claude's reading of each, not Rufus's words.

Things he has said that bear on them: the rotating historic images (John Snow's map first, a few only, each with a discreet annotation, headline top right) were meant for the Datopian-style page, replacing the Golden Gate; the historic images "probably can't" be used with the animation page; the original demo "had this cool animation"; the app's look is to be borrowed as "some elements of the style", not copied, and not applied "unchanged with original design".

- **A. Datopian-led, with tweaks.** Black-and-white photographs and historic data graphics, big year numerals with a rule, a serif line, lots of white.
- **B. The original, refined.** The first build's calm white page and deck animation, with its "middle of the road" problem fixed by sharper type and one strong idea, not by adding a second style.

Rufus picks one (or says what to take from each) before anything is built.

## For a fresh session (start here)

This session ran long and its context is full of rejected builds, so the reboot should start in a new one. Branch `site`, worktree `~/.config/superpowers/worktrees/datadeck/site`, task `datadeck-m5o` in Beads.

Read, in this order, and nothing else at first:

1. This file.
2. `docs/design/brief.md`, only the sections that quote Rufus (his reactions are the most valuable thing here; the build descriptions between them can be skipped).
3. `~/Downloads/datopian-brand-ideas.pdf` (direction A's source) and the original build at `site/index.html` (direction B's source).
4. The real app: `docs/mockups/shots/app-1..6.png` and `DESIGN.md` on `main`.
5. The mood board `docs/design/mood/board.html` with his per-picture reactions in `brief.md`.

Rules for the new session: follow the designing-look-and-feel skill stage by stage with Rufus's gate at each one; one small thing at a time, shown to him before the next; no page builds and no animation until the narrative and one feel direction are signed off; study the real app before drawing anything that claims to be it; critique with a subagent before showing.

Draft 1 of the core narrative is in [core-narrative.md](core-narrative.md) (2026-11-29), awaiting Rufus.

First deliverable: the core narrative on one page (a sentence, the reader, three or four things the page says in order, what is left out), with the open question answered or put to Rufus: does "data moving the world forward" belong on the product page, or on its own page.
