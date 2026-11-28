# Deck app design brief

Bead: datadeck-a7j. Session: `datadeck-design`, branch `deck-design`.

## Goal

Design the new DataDeck shell: a search-first deck with **Mine** (status of owned datasets and stories), **Found** (captured links) and a **Post** composer. The viewer stays reachable but secondary. It should look stunning, not like the current plain list.

## Inputs

- [PRODUCT.md](../../PRODUCT.md), [vision notes](../vision-notes.md), current [DESIGN.md](../../DESIGN.md) and screenshots in `docs/images/`.
- Real data for Mine: `~/src/datasets/factory/publications.csv`, `factory/inventory/*.csv`, `factory/SCORECARD.md`, repos under `~/src/datasets/`. Use real items in mockups, not lorem.
- Visual identity: the `datadeck-site` session writes `docs/brand.md` on branch `site`. Check it (`git fetch && git show origin/site:docs/brand.md`); until it lands, propose directions and note brand assumptions.
- Platform: GPUI (Rust). Mockups must be buildable in GPUI: no web-only effects.

## Scope

1. Information architecture: what a Mine row/card shows, what a Found card shows, how search spans both, where Post lives.
2. 2–3 visual directions as HTML mockups (`docs/mockups/`), with real data. Follow the `designing-look-and-feel` skill.
3. Subagent critique, apply with judgment.
4. After Rufus picks: update DESIGN.md. No Rust changes in this session.

## Done-check

Mockups in `docs/mockups/` with screenshots, critique notes, a one-paragraph recommendation. Committed and pushed on branch `deck-design`, bead updated. Ping Rufus to choose.
