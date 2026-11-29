# DataDeck brand

Version 2, 2026-11-29. Short on purpose. The front page in `site/` is the reference build. How it was reached: [narrative](design/narrative.md), [design brief and decisions](design/brief.md), [mood board](design/mood/board.html), [directions](design/directions/index.html), [mark options](design/marks.html). Two alternative builds are kept for comparison: `site/deck/` and `site/plates/`.

Status: chosen by Claude while Rufus was offline, following his steer; his to confirm or overturn. Open points are at the end.

## What it is, in a line

**Pinterest for data. The pins update.** A fast desktop app (Mac, Windows, Linux) for the data you follow and the data you make. Paste a link and DataDeck tells you when the numbers change, with the post already drafted.

## Feel

**A collector's cabinet that updates itself.** A well-kept collection of labelled things, where one of them has just changed. Behind it, the long story: people have been collecting data and showing it to others for centuries, and the bridge is still being built.

Character: confident, plain-spoken, nerdy and proud of it, fast, personal. Not: a SaaS template, a BI dashboard, a neon terminal, a sepia museum, a scrapbook.

## Name and mark

Written **DataDeck**: one word, two capitals. In the app-like parts it is set in IBM Plex Mono 600. The mark is a small pixel elephant (16 × 12 pixels, elephants remember) pushing one yellow card. Keep it small, never taller than about 1.3 × the cap height, whole pixels only. Without the elephant, the wordmark stands alone. Files: `docs/design/marks/`.

## Colour

| Role | Hex | Use |
| --- | --- | --- |
| Paper | `#ffffff` | Every surface |
| Ink | `#111111` | Text, rules that matter, buttons |
| Grey | `#6b6b6b` | Secondary text, sources, dates |
| Rule | `#d4d4d4` | 1px dividers and card edges |
| Plate ground | `#f5f4f0` | Behind historic plates and the timeline column |
| Moved | `#ffe600` | **Only** as a fill behind ink for something that changed: a flipped value, a "moved 06:14" tag. Never yellow text, never a yellow page |
| Yours | `#ea580c` | The small mark on data you make yourself |

Photographs are black and white with hard edges. Historic plates keep their own colours inside a hard frame.

## Type

- **IBM Plex Mono**: the brand voice. Headline, nav, labels, counts, sources, dates, keys, logs.
- **IBM Plex Sans**: reading text and titles inside the app's own interface.
- **Bodoni Moda**: year numerals in the timeline, followed by a thin rule ("1858 ———"), and nowhere else.

Mono is for the brand and for facts; it is not used for long paragraphs.

## Signature pieces

- **The flap.** A value shown as split-flap cells; when it changes, the changed cells turn yellow.
- **The card.** Chart, title, source host, age, and a line saying what moved. Square corners, 1px rule, no shadow.
- **The dated plate.** Big year, rule, one plain sentence, one hard-edged image. Time runs down the page.
- **The bridge.** The Golden Gate under construction, 1934: still being built.

## Motion

Short and mechanical: a flip, a card dropping into its cell, a slip sliding out. Transform and opacity only. Everything pauses offscreen and has a still for reduced motion.

## Voice

Plain sentences, active verbs, real numbers ("426.5 → 426.9 ppm"). Say what happened and when. No exclamation marks, no "supercharge", no "AI-powered". Cross-platform: say "one keystroke", not ⌘.

## Open points for Rufus

1. **Yellow for "moved"** departs from the app's DataHub orange (`#fb923c`), which you called "fine". If the app should match the site, the app's accent changes; if the site should match the app, set `--moved` to orange in `site/style.css`.
2. **The elephant as the mark**: your idea, tried here small. The fallback is the wordmark alone, with the elephant kept for empty states.
3. **Which page is the front page**: the Hybrid is, because it follows your description most closely. Deck and Plates are one link away.
4. **`PRODUCT.md` and the app design** still speak of Mine and Found as two shelves; the narrative now says one deck with "yours" as a mark and a filter.
