# DataDeck brand

First version, 2026-11-28. Short on purpose. The site in `site/` is the reference build; the app takes its visual identity from here. How it was chosen: [directions](design/directions.html).

## Feel

**Everything in view, nothing shouting.** A desk, not a dashboard: paper, ink and one small signal per item. Things snap into place the way a native app does. Type and rules carry the beauty; there is no decoration.

Not: a neon ops dashboard, a purple gradient, a cream-and-serif "tasteful" site, a scrapbook.

## Name

Written **DataDeck**: one word, two capitals. The wordmark is the name in IBM Plex Mono 600 beside the mark, three bars of unequal length (a deck seen edge-on, also a table's rows). The app icon keeps its dark case.

## Colour

| Role | Hex | Use |
| --- | --- | --- |
| Paper | `#ffffff` | Every surface |
| Wash | `#f6f6f5` | The ground behind a deck of strips; code blocks |
| Ink | `#111111` | Text, primary buttons, the focused strip's border |
| Mute | `#6a6a6a` | Metadata, captions |
| Rule | `#dcdcdc` | Hairlines, strip borders |
| Signal | `#aa4169` | The only colour. Marks the one thing that just changed or matched: a strip changing state, a search match, the active step, the line on a chart |

One colour, one job. Signal is never decoration and never a resting state: a deck at rest is black, white and grey. Do not add a second hue to the interface. Charts inside the viewer keep the Editorial palette from [DESIGN.md](../DESIGN.md); that is data, not brand.

## Type

- **IBM Plex Sans 600**, tracking −0.035em, for headlines. 400 for prose.
- **IBM Plex Mono** 400/500 for anything that is data: names, sources, dates, counts, states, labels, buttons.
- Sentence case everywhere. No all-caps, no letter-spaced labels.

## The strip

The signature. One dataset, story or found link is one strip: a ruled row, 2 px corners, with a state glyph, a name, a source and an age.

```
● co2-ppm                      github    2d
◐ world-population             factory   5d
○ gold-prices                  ~/data    3w
+ Trends in atmospheric CO₂    gml.noaa.gov  now
```

State is a glyph, not a hue: `●` live, `◐` review, `○` draft, `+` found, all in ink. Strips stack into a deck. A strip can open into a card or a post; it never rotates, tilts on its own or gains a drop shadow at rest.

## Motion

Items move in 120 ms or less with no bounce. The deck is seen from one fixed viewpoint; things happen to it, the view does not cut. Nothing fades in slowly, nothing loops for decoration.

## Voice

Plain and short, second person, present tense. Say what it does and what is true today. Use the product's own states to describe itself ("● works today", "○ next"). No superlatives, no "seamless", no claims without a number we measured.

- Line: **Know what you've got. Post what's good.**
- Three jobs: **Mine** (where everything stands), **Found** (paste a link, it becomes a card), **Post** (any card can become a post).
- Side story: built on GPUI, drawn by the graphics card.
