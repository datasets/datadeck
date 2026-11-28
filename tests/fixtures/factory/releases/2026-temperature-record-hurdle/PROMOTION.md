---
title: The final-quarter hurdle for a new temperature record
url: https://datahub.io/blog/2026-temperature-record-hurdle
image: public-v2/2026-temperature-record-hurdle.svg
alt: The final quarter of 2026 would need a temperature anomaly 0.17–0.18 degrees Celsius above the historical maximum final quarter to overtake 2024 in this calculation.
utm_campaign: temperature_hurdle_2026
---

# Temperature story: promotion copy

Per-channel copy in the format of `datopian/marketing` `tools/post/README.md`. Check and preview with `node ~/src/datopian/marketing/tools/post/post.mjs releases/2026-temperature-record-hurdle/PROMOTION.md`. **Nothing here is approved or posted until a channel has an `approve:` hash from Rufus and a `posted:` URL.** `{link}` expands to the story URL with per-channel UTM tags. Keep this file outside the upload directory.

Blog page live since 24 October 2026 (see [PUBLICATION.md](PUBLICATION.md)). Copy rule: this is a conditional calculation, not a forecast; the 0.17–0.18°C range reflects two averaging conventions, not physical uncertainty. Don't crop the baseline, source or sensitivity labels from any chart.

## bluesky

Could 2026 still beat 2024's global temperature record?

On ERA5 data through September, October–December would need an anomaly 0.17–0.18°C above the warmest previous final quarter. Repeating late 2023 gets close, but not quite.

A conditional calculation, not a forecast.

approve:
posted:

## x

Could 2026 still beat 2024's temperature record? On ERA5 data through September, Oct–Dec would need an anomaly 0.17–0.18°C above the warmest previous final quarter. Repeating late 2023 gets close, not quite.

Arithmetic, not a forecast: {link}

approve:
posted:

## discord

**New data story: the final-quarter hurdle for a new temperature record**

Could 2026 still beat 2024's global temperature record? Using ERA5 observations through September, we calculate that the final quarter would need an anomaly 0.17–0.18°C above the warmest previous October–December. Repeating late 2023 would leave the annual average close to 2024, but below it.

Two charts, the data and the code: {link}

approve:
posted:

## reddit

subreddit: datasets
title: To beat 2024's temperature record, Oct–Dec 2026 would need to be 0.17–0.18°C warmer than any previous final quarter (ERA5 monthly data)

<!-- First comment below. r/datasets only: add a topic sub (e.g. r/climate) only after reading its self-promotion rules; never the retro skip list. Someone answers comments in the first hours. -->

I work on DataHub. This is arithmetic on a fixed ERA5 snapshot (observations through September 2026), not a forecast: what anomaly would October–December need for the 2026 annual average to pass 2024?

The 0.17–0.18°C range comes from two averaging conventions (equal-month vs day-weighted), not physical uncertainty. Repeating late 2023's final quarter would leave 2026 close to 2024 but below it.

The page has the two charts, the frozen monthly data as CSV, and the calculation and chart scripts. Happy to answer questions about the method.

approve:
posted:

## hn

title: The final-quarter hurdle for a new temperature record

approve:
posted:

## linkedin

Could 2026 still beat 2024's global temperature record?

Using ERA5 observations through September, we calculate that the final quarter would need an anomaly 0.17–0.18°C above the warmest previous October–December. Repeating late 2023 would leave the annual average close to 2024, but below it.

Two charts show the hurdle and the accumulated gap. This is a conditional calculation, not a forecast; the range reflects two averaging conventions, not physical uncertainty.

Read the story: {link}

approve:
posted:

# Notes (not posted)

## Newsletter excerpt

No newsletter list, send authority or schedule exists yet. If an issue is scheduled, offer this:

**The final-quarter hurdle for a new temperature record**

What would the remaining months of 2026 have to do to overtake 2024? We compare the required final-quarter temperature anomaly with the ERA5 monthly history, and show why repeating late 2023 would bring the year close without quite matching the record. Observations stop in September; this is arithmetic on a fixed snapshot, not a forecast.

Link: https://datahub.io/blog/2026-temperature-record-hurdle?utm_source=datahub_newsletter&utm_medium=email&utm_campaign=temperature_hurdle_2026

## Observation record

- Blog live: https://datahub.io/blog/2026-temperature-record-hurdle, first verified 2026-10-24 21:11 UTC (PUBLICATION.md).
- Posted: per channel, on the `posted:` lines above (URL and timestamp, written by `post.mjs`).
- Platform outcome: name the native metric and observation window when reported; don't add counters from different platforms together.
- First-party page views: follow the [traffic recipe](../../docs/traffic-measurement.md), seven complete calendar days after each post, by `utm_source`.

UTM tags support attribution when the provider collects them; their presence is not proof of tracked clicks. A broken or 404 destination must never be promoted (`post.mjs` checks for HTTP 200).
