//! Read-only model of the Factory directory (`~/src/datasets/factory`): stories and
//! datasets rolled up from `publications.csv`, `inventory/datasets-repos.csv` and
//! `releases/<slug>/PROMOTION.md`. No gpui here: everything is plain data and pure
//! functions, apart from [`load`] and [`factory_dir`], which do the IO.

mod promotion;
mod rollup;
#[cfg(test)]
mod tests;

pub use promotion::{bluesky_intent_url, link_ranges, parse_promotion, x_intent_url, x_length};
pub use rollup::{age_label, roll_up, tally};

use chrono::NaiveDate;
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

const ENV_DIR: &str = "DATADECK_FACTORY_DIR";
const PREFERENCE_DIR: &str = "factory-dir";
const PUBLICATIONS: &str = "publications.csv";
const REPOS: &str = "inventory/datasets-repos.csv";
const RELEASES: &str = "releases";
const PROMOTION: &str = "PROMOTION.md";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MineKind {
    Story,
    Dataset,
}

impl MineKind {
    pub fn parse(kind: &str) -> Option<Self> {
        match kind {
            "story" => Some(Self::Story),
            "dataset" => Some(Self::Dataset),
            _ => None,
        }
    }
}

/// Publication status, ordered so that the highest status wins.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Stage {
    Draft,
    Review,
    Live,
}

impl Stage {
    pub fn parse(status: &str) -> Option<Self> {
        match status.trim() {
            "draft" => Some(Self::Draft),
            "review" => Some(Self::Review),
            "live" => Some(Self::Live),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Review => "review",
            Self::Live => "live",
        }
    }
}

/// List sections, in display order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MineGroup {
    CopyReadyUnposted,
    Stuck,
    Broken404,
    Datasets,
    Fine,
}

impl MineGroup {
    pub const ALL: [Self; 5] = [
        Self::CopyReadyUnposted,
        Self::Stuck,
        Self::Broken404,
        Self::Datasets,
        Self::Fine,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::CopyReadyUnposted => "Live, copy ready, not posted",
            Self::Stuck => "Stuck or out of step",
            Self::Broken404 => "Page returns 404 on DataHub",
            Self::Datasets => "Datasets, last pushed",
            Self::Fine => "Everything else",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MineItem {
    pub kind: MineKind,
    pub slug: String,
    pub title: String,
    /// Humanised slug, for narrow rows and wall captions.
    pub short: String,
    /// Repo description; empty for stories.
    pub desc: String,
    pub stage: Option<Stage>,
    pub group: MineGroup,
    /// Why the item is in its group; empty for `Datasets` and `Fine`.
    pub reason: String,
    /// Venue id from `publications.csv` (`datahub-blog`, `datahub`, `site`, ...).
    pub live_at: Option<String>,
    pub url: Option<String>,
    pub updated: Option<NaiveDate>,
    pub promotion: Option<Promotion>,
    /// `releases/<slug>/PROMOTION.md` exists, whether or not it could be read and
    /// whatever sections it has. Such an item never uses the built-in poster.
    pub promotion_file: bool,
    /// Raster image from `PROMOTION.md` that exists on disk.
    pub chart: Option<PathBuf>,
    /// The DataHub page returns 404.
    pub broken: bool,
    /// Listed in `inventory/datasets-repos.csv`.
    pub repo: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Promotion {
    pub path: PathBuf,
    pub title: String,
    pub url: String,
    pub image: Option<PathBuf>,
    pub alt: String,
    pub channels: Vec<ChannelCopy>,
}

impl Promotion {
    pub fn posted_count(&self) -> usize {
        self.channels.iter().filter(|c| c.posted.is_some()).count()
    }

    #[cfg(test)]
    pub fn channel(&self, id: Channel) -> Option<&ChannelCopy> {
        self.channels.iter().find(|c| c.id == id)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelCopy {
    pub id: Channel,
    pub body: String,
    pub approve: Option<String>,
    pub posted: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Channel {
    X,
    Bluesky,
    Discord,
    Reddit,
    Hn,
    Linkedin,
}

impl Channel {
    pub const ALL: [Self; 6] = [
        Self::X,
        Self::Bluesky,
        Self::Discord,
        Self::Reddit,
        Self::Hn,
        Self::Linkedin,
    ];

    /// The section id used in `PROMOTION.md` (`## x`, `## bluesky`, ...).
    pub fn id(self) -> &'static str {
        match self {
            Self::X => "x",
            Self::Bluesky => "bluesky",
            Self::Discord => "discord",
            Self::Reddit => "reddit",
            Self::Hn => "hn",
            Self::Linkedin => "linkedin",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.id() == id)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::X => "X",
            Self::Bluesky => "Bluesky",
            Self::Discord => "Discord",
            Self::Reddit => "Reddit",
            Self::Hn => "Hacker News",
            Self::Linkedin => "LinkedIn",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Tally {
    pub stories: usize,
    pub live: usize,
    pub copy_ready: usize,
    pub posted: usize,
    pub review: usize,
    pub repos: usize,
    pub broken: usize,
    pub found: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Factory {
    pub items: Vec<MineItem>,
    pub warnings: Vec<String>,
    pub missing: bool,
}

/// One row of `publications.csv`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct PubRow {
    pub kind: String,
    pub slug: String,
    pub title: String,
    pub source_path: String,
    pub venue: String,
    pub url: String,
    pub status: String,
    pub updated: String,
}

/// One row of `inventory/datasets-repos.csv`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct RepoRow {
    pub name: String,
    pub class: String,
    pub description: String,
    pub pushed_at: String,
    pub archived: String,
    pub has_datapackage: String,
    pub datahub_url: String,
    pub datahub_status: String,
}

/// `DATADECK_FACTORY_DIR`, then the `factory-dir` preference, then `~/src/datasets/factory`.
pub fn factory_dir() -> PathBuf {
    resolve_factory_dir(
        std::env::var_os(ENV_DIR),
        crate::read_preference(PREFERENCE_DIR),
        dirs::home_dir(),
    )
}

fn resolve_factory_dir(
    env: Option<OsString>,
    preference: Option<String>,
    home: Option<PathBuf>,
) -> PathBuf {
    let expand = |path: &str| match (path.strip_prefix("~/"), &home) {
        (Some(rest), Some(home)) => home.join(rest),
        _ => PathBuf::from(path),
    };
    if let Some(env) = env.filter(|v| !v.is_empty()) {
        return expand(&env.to_string_lossy());
    }
    if let Some(pref) = preference
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
    {
        return expand(pref);
    }
    home.unwrap_or_default().join("src/datasets/factory")
}

/// Reads the Factory directory. Never fails: unreadable pieces become `warnings`, and a
/// missing directory gives `missing: true` with no items.
pub fn load(dir: &Path, today: NaiveDate) -> Factory {
    if !dir.is_dir() {
        return Factory {
            missing: true,
            ..Factory::default()
        };
    }
    let mut warnings = Vec::new();
    let pubs: Vec<PubRow> = read_csv(&dir.join(PUBLICATIONS), &mut warnings);
    let repos: Vec<RepoRow> = read_csv(&dir.join(REPOS), &mut warnings);
    let (promos, files) = read_promotions(&dir.join(RELEASES), &mut warnings);
    let mut items = roll_up(&pubs, &repos, promos, today);
    for item in &mut items {
        item.promotion_file = item.promotion.is_some() || files.contains(&item.slug);
    }
    Factory {
        items,
        warnings,
        missing: false,
    }
}

fn read_csv<T: serde::de::DeserializeOwned>(path: &Path, warnings: &mut Vec<String>) -> Vec<T> {
    let mut reader = match csv::ReaderBuilder::new().flexible(true).from_path(path) {
        Ok(reader) => reader,
        Err(error) => {
            warnings.push(format!("Could not read {}: {error}", path.display()));
            return Vec::new();
        }
    };
    let mut rows = Vec::new();
    for result in reader.deserialize() {
        match result {
            Ok(row) => rows.push(row),
            Err(error) => {
                let io = matches!(error.kind(), csv::ErrorKind::Io(_));
                warnings.push(format!("Skipped a row in {}: {error}", path.display()));
                if io {
                    break;
                }
            }
        }
    }
    rows
}

/// Whether anything named `PROMOTION.md` sits in `releases/<slug>/` (a file, a
/// broken link, anything: when in doubt it counts). Read again just before a post.
pub fn promotion_file_exists(factory_dir: &Path, slug: &str) -> bool {
    fs::symlink_metadata(factory_dir.join(RELEASES).join(slug).join(PROMOTION)).is_ok()
}

/// The readable promotions by slug, and every slug whose release directory has a
/// `PROMOTION.md`, readable or not.
fn read_promotions(
    releases: &Path,
    warnings: &mut Vec<String>,
) -> (HashMap<String, Promotion>, HashSet<String>) {
    let Ok(entries) = fs::read_dir(releases) else {
        return (HashMap::new(), HashSet::new());
    };
    let mut promos = HashMap::new();
    let mut files = HashSet::new();
    for entry in entries.flatten() {
        let dir = entry.path();
        let path = dir.join(PROMOTION);
        let Some(slug) = dir.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if fs::symlink_metadata(&path).is_err() {
            continue;
        }
        files.insert(slug.to_owned());
        match fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|text| parse_promotion(&text, &dir))
        {
            Ok(mut promo) => {
                drop_missing_image(&mut promo, warnings);
                promos.insert(slug.to_owned(), promo);
            }
            Err(error) => warnings.push(format!("Could not read {}: {error}", path.display())),
        }
    }
    (promos, files)
}

fn drop_missing_image(promo: &mut Promotion, warnings: &mut Vec<String>) {
    if let Some(image) = &promo.image
        && !image.is_file()
    {
        warnings.push(format!(
            "{} names an image that is missing: {}",
            promo.path.display(),
            image.display()
        ));
        promo.image = None;
    }
}
