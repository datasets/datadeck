//! `posts.jsonl` in the app's config directory: one JSON object per post made from
//! DataDeck (item id, channel, post URL, time, handle), appended and never rewritten.

use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

pub const FILE: &str = "posts.jsonl";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PostRecord {
    /// `found:<id>`, `story:<slug>`, `dataset:<slug>` or `cli`.
    pub item: String,
    pub channel: String,
    pub url: String,
    /// RFC 3339.
    pub time: String,
    pub handle: String,
}

/// `~/Library/Application Support/DataDeck/posts.jsonl` on macOS.
pub fn path() -> Option<PathBuf> {
    crate::config_dir().map(|dir| dir.join(FILE))
}

pub fn append(path: &Path, record: &PostRecord) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let mut line = serde_json::to_string(record).map_err(|e| e.to_string())?;
    line.push('\n');
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .and_then(|mut file| file.write_all(line.as_bytes()))
        .map_err(|e| format!("Could not record the post in {}: {e}", path.display()))
}

/// Every readable record, oldest first. A missing file is an empty log; unreadable
/// lines are skipped.
pub fn read(path: &Path) -> Vec<PostRecord> {
    fs::read_to_string(path)
        .map(|text| {
            text.lines()
                .filter_map(|line| serde_json::from_str(line).ok())
                .collect()
        })
        .unwrap_or_default()
}

/// The records for one item, newest last.
pub fn for_item<'a>(records: &'a [PostRecord], item: &str) -> Vec<&'a PostRecord> {
    records.iter().filter(|r| r.item == item).collect()
}
