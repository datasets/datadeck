//! Rolls venue rows and repo rows up into one [`MineItem`] per (kind, slug).

use super::{MineGroup, MineItem, MineKind, Promotion, PubRow, RepoRow, Stage, Tally};
use chrono::NaiveDate;
use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

/// A story not live after this many days is stuck.
const STALE_DAYS: i64 = 28;
/// Ages up to this many days are shown in days, then in weeks.
const DAY_LABEL_LIMIT: i64 = 21;
/// Where an item counts as live, best first.
const LIVE_VENUES: [&str; 3] = ["datahub-blog", "datahub", "site"];
/// DataHub statuses meaning the repo's page is up.
const UP_STATUSES: [&str; 2] = ["live", "listed-in-sitemap"];
const NOT_DATASET_CLASSES: [&str; 2] = ["tooling", "docs/meta"];
/// Slug words written a set way in short titles (matched lower-case). Words not
/// listed stay as they are, so "vs" stays lower.
const WORDS: [(&str, &str); 31] = [
    ("ai", "AI"),
    ("atp", "ATP"),
    ("china", "China"),
    ("co2", "CO2"),
    ("covid", "COVID"),
    ("cpi", "CPI"),
    ("eu", "EU"),
    ("ev", "EV"),
    ("fips", "FIPS"),
    ("france", "France"),
    ("gb", "GB"),
    ("gdp", "GDP"),
    ("icc", "ICC"),
    ("imdg", "IMDG"),
    ("imf", "IMF"),
    ("imo", "IMO"),
    ("iso", "ISO"),
    ("london", "London"),
    ("nasdaq", "Nasdaq"),
    ("nyse", "NYSE"),
    ("owid", "OWID"),
    ("ppm", "PPM"),
    ("ppp", "PPP"),
    ("tesla", "Tesla"),
    ("uk", "UK"),
    ("un", "UN"),
    ("unece", "UNECE"),
    ("us", "US"),
    ("usa", "USA"),
    ("usd", "USD"),
    ("wti", "WTI"),
];

pub fn roll_up(
    pubs: &[PubRow],
    repos: &[RepoRow],
    mut promos: HashMap<String, Promotion>,
    today: NaiveDate,
) -> Vec<MineItem> {
    let mut venues: BTreeMap<(MineKind, &str), Vec<&PubRow>> = BTreeMap::new();
    for row in pubs {
        if let Some(kind) = MineKind::parse(row.kind.trim()) {
            venues.entry((kind, row.slug.trim())).or_default().push(row);
        }
    }
    let repos: HashMap<&str, &RepoRow> = repos.iter().map(|r| (r.name.trim(), r)).collect();

    let mut items: Vec<MineItem> = venues
        .iter()
        .map(|(&(kind, slug), rows)| {
            let promo = (kind == MineKind::Story)
                .then(|| promos.remove(slug))
                .flatten();
            let repo = (kind == MineKind::Dataset)
                .then(|| repos.get(slug).copied())
                .flatten();
            published_item(kind, slug, rows, repo, promo, today)
        })
        .collect();
    let mut repo_only: Vec<MineItem> = repos
        .iter()
        .filter(|(name, _)| !venues.contains_key(&(MineKind::Dataset, **name)))
        .map(|(_, repo)| repo_item(repo))
        .collect();
    items.append(&mut repo_only);
    items.sort_by(|a, b| display_key(a).cmp(&display_key(b)));
    items
}

fn display_key(item: &MineItem) -> (MineGroup, Reverse<Option<NaiveDate>>, MineKind, &str) {
    (item.group, Reverse(item.updated), item.kind, &item.slug)
}

/// An item with rows in `publications.csv`, merged with its repo row if it has one.
fn published_item(
    kind: MineKind,
    slug: &str,
    rows: &[&PubRow],
    repo: Option<&RepoRow>,
    promotion: Option<Promotion>,
    today: NaiveDate,
) -> MineItem {
    let stage = rows.iter().filter_map(|r| Stage::parse(&r.status)).max();
    let newest = rows.iter().copied().max_by_key(|r| date(&r.updated));
    let live = best_live_row(rows);
    let updated = rows
        .iter()
        .map(|r| date(&r.updated))
        .chain(repo.map(|r| date(&r.pushed_at)))
        .max()
        .flatten();
    let chart = promotion
        .as_ref()
        .and_then(|p| p.image.clone())
        .filter(|p| is_raster(p));
    let mut item = MineItem {
        kind,
        slug: slug.to_owned(),
        title: newest
            .map(|r| r.title.trim().to_owned())
            .unwrap_or_default(),
        short: humanise(slug),
        desc: repo
            .map(|r| r.description.trim().to_owned())
            .unwrap_or_default(),
        stage,
        group: MineGroup::Fine,
        reason: String::new(),
        live_at: live.map(|r| r.venue.trim().to_owned()),
        url: live.or(newest).map(|r| r.url.trim().to_owned()),
        updated,
        promotion,
        promotion_file: false,
        chart,
        broken: repo.is_some_and(is_broken),
        repo: repo.is_some(),
    };
    let (group, reason) = match kind {
        MineKind::Story => story_group(&item, rows, today),
        MineKind::Dataset => dataset_group(&item, rows, repo, today),
    };
    item.group = group;
    item.reason = reason;
    item
}

/// A dataset known only from `inventory/datasets-repos.csv`.
fn repo_item(repo: &RepoRow) -> MineItem {
    let name = repo.name.trim();
    let up = UP_STATUSES.contains(&repo.datahub_status.trim());
    let url = Some(repo.datahub_url.trim()).filter(|u| !u.is_empty());
    let mut item = MineItem {
        kind: MineKind::Dataset,
        slug: name.to_owned(),
        title: humanise(name),
        short: humanise(name),
        desc: repo.description.trim().to_owned(),
        stage: up.then_some(Stage::Live),
        group: MineGroup::Fine,
        reason: String::new(),
        live_at: up.then(|| "datahub".to_owned()),
        url: url.map(str::to_owned),
        updated: date(&repo.pushed_at),
        promotion: None,
        promotion_file: false,
        chart: None,
        broken: is_broken(repo),
        repo: true,
    };
    let (group, reason) = repo_group(repo);
    item.group = group;
    item.reason = reason;
    item
}

fn story_group(item: &MineItem, rows: &[&PubRow], today: NaiveDate) -> (MineGroup, String) {
    if item.stage == Some(Stage::Live)
        && let Some(promo) = &item.promotion
        && promo.posted_count() < promo.channels.len()
    {
        let reason = format!(
            "Copy ready, {}/{} posted",
            promo.posted_count(),
            promo.channels.len()
        );
        return (MineGroup::CopyReadyUnposted, reason);
    }
    match stuck_reason(item, rows, today) {
        Some(reason) => (MineGroup::Stuck, reason),
        None => (MineGroup::Fine, String::new()),
    }
}

fn dataset_group(
    item: &MineItem,
    rows: &[&PubRow],
    repo: Option<&RepoRow>,
    today: NaiveDate,
) -> (MineGroup, String) {
    if let Some(repo) = repo
        && (is_broken(repo) || !is_listed(repo))
    {
        return repo_group(repo);
    }
    match stuck_reason(item, rows, today) {
        Some(reason) => (MineGroup::Stuck, reason),
        None => (MineGroup::Datasets, String::new()),
    }
}

fn repo_group(repo: &RepoRow) -> (MineGroup, String) {
    if is_broken(repo) {
        (MineGroup::Broken404, "DataHub page returns 404".into())
    } else if is_listed(repo) {
        (MineGroup::Datasets, String::new())
    } else {
        (MineGroup::Fine, String::new())
    }
}

/// Venues disagree (live on one, draft on another), or not live after 28 days.
fn stuck_reason(item: &MineItem, rows: &[&PubRow], today: NaiveDate) -> Option<String> {
    let draft = rows
        .iter()
        .find(|r| Stage::parse(&r.status) == Some(Stage::Draft));
    if let (Some(live), Some(draft)) = (&item.live_at, draft) {
        return Some(format!(
            "Live on {}, draft on {}",
            venue_label(live),
            venue_label(draft.venue.trim())
        ));
    }
    if item.stage == Some(Stage::Live) {
        return None;
    }
    let days = (today - item.updated?).num_days();
    let weeks = rounded_weeks(days);
    (days > STALE_DAYS).then(|| match item.stage {
        Some(stage) => format!("In {} for {weeks} weeks", stage.label()),
        None => format!("Not live for {weeks} weeks"),
    })
}

/// The live row at the preferred venue; any live row if none is at a known venue.
fn best_live_row<'a>(rows: &[&'a PubRow]) -> Option<&'a PubRow> {
    let live = || {
        rows.iter()
            .copied()
            .filter(|r| Stage::parse(&r.status) == Some(Stage::Live))
    };
    LIVE_VENUES
        .iter()
        .find_map(|venue| live().find(|r| r.venue.trim() == *venue))
        .or_else(|| live().next())
}

fn venue_label(venue: &str) -> String {
    match venue {
        "datahub" => "DataHub".into(),
        "datahub-blog" => "the DataHub blog".into(),
        "flowershow-drafts" => "Flowershow drafts".into(),
        other => other.into(),
    }
}

fn is_broken(repo: &RepoRow) -> bool {
    repo.datahub_status.trim() == "http-404"
}

/// A dataset repo worth listing: not archived and not tooling or docs.
fn is_listed(repo: &RepoRow) -> bool {
    repo.archived.trim() != "true" && !NOT_DATASET_CLASSES.contains(&repo.class.trim())
}

fn is_raster(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
        matches!(
            e.to_ascii_lowercase().as_str(),
            "png" | "jpg" | "jpeg" | "webp"
        )
    })
}

fn date(text: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(text.trim(), "%Y-%m-%d").ok()
}

/// `arctic-sea-ice` → `Arctic sea ice`: words from [`WORDS`] written their set way
/// (`us-measles-2026` → `US measles 2026`), `s-and-p` as `S&P`, and the first letter
/// in capitals.
pub(super) fn humanise(slug: &str) -> String {
    let parts: Vec<&str> = slug.split(['-', '_']).filter(|w| !w.is_empty()).collect();
    let mut words: Vec<String> = Vec::with_capacity(parts.len());
    let mut i = 0;
    while i < parts.len() {
        let lower = |n: usize| parts.get(i + n).map(|w| w.to_ascii_lowercase());
        if (lower(0), lower(1), lower(2))
            == (Some("s".into()), Some("and".into()), Some("p".into()))
        {
            words.push("S&P".into());
            i += 3;
            continue;
        }
        let word = parts[i];
        let lower = word.to_ascii_lowercase();
        words.push(
            WORDS
                .iter()
                .find(|(key, _)| *key == lower)
                .map_or_else(|| word.to_owned(), |(_, set)| (*set).to_owned()),
        );
        i += 1;
    }
    let mut text = words.join(" ");
    if let Some(first) = text.get(..1) {
        let upper = first.to_ascii_uppercase();
        text.replace_range(..1, &upper);
    }
    text
}

fn rounded_weeks(days: i64) -> i64 {
    (days + 3) / 7
}

/// Age for list rows: days up to 21 (`0d`, `13d`, `21d`), then weeks rounded to the
/// nearest (`22d` is `3w`, `49d` is `7w`, `53d` is `8w`), then whole years from 365 days
/// (`1y`). Future dates count as `0d`.
pub fn age_label(from: NaiveDate, today: NaiveDate) -> String {
    let days = (today - from).num_days().max(0);
    if days <= DAY_LABEL_LIMIT {
        format!("{days}d")
    } else if days < 365 {
        format!("{}w", rounded_weeks(days))
    } else {
        format!("{}y", days / 365)
    }
}

/// Header numbers. `posted` counts live stories whose every channel is posted;
/// `copy_ready` counts those still waiting (the `CopyReadyUnposted` group).
pub fn tally(items: &[MineItem], found: usize) -> Tally {
    let stories = || items.iter().filter(|i| i.kind == MineKind::Story);
    let count = |pred: &dyn Fn(&MineItem) -> bool| items.iter().filter(|i| pred(i)).count();
    Tally {
        stories: stories().count(),
        live: stories().filter(|i| i.stage == Some(Stage::Live)).count(),
        copy_ready: count(&|i| i.group == MineGroup::CopyReadyUnposted),
        posted: stories()
            .filter(|i| i.stage == Some(Stage::Live))
            .filter_map(|i| i.promotion.as_ref())
            .filter(|p| !p.channels.is_empty() && p.posted_count() == p.channels.len())
            .count(),
        review: stories().filter(|i| i.stage == Some(Stage::Review)).count(),
        repos: count(&|i| i.repo),
        broken: count(&|i| i.broken),
        found,
    }
}
