//! `PROMOTION.md`: YAML frontmatter plus one `## <channel>` section per channel.

use super::{Channel, ChannelCopy, PROMOTION, Promotion};
use regex::Regex;
use serde::Deserialize;
use std::path::Path;
use std::sync::LazyLock;

/// X counts every link as this many characters, whatever its length.
const X_URL_LENGTH: usize = 23;
const X_INTENT: &str = "https://x.com/intent/post?text=";
const BLUESKY_INTENT: &str = "https://bsky.app/intent/compose?text=";

static COMMENT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)<!--.*?-->").expect("valid comment pattern"));
static URL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"https?://\S+").expect("valid URL pattern"));

#[derive(Default, Deserialize)]
#[serde(default)]
struct Front {
    title: String,
    url: String,
    image: Option<String>,
    alt: String,
}

/// Parses a `PROMOTION.md` found in release directory `dir`. Only the six channel
/// sections are kept; image paths resolve against `dir` (existence is not checked).
pub fn parse_promotion(text: &str, dir: &Path) -> Result<Promotion, String> {
    let (front, body) = split_frontmatter(text)?;
    let front: Front = serde_yaml_ng::from_str(front).map_err(|e| e.to_string())?;
    let body = COMMENT.replace_all(body, "");
    let channels = sections(&body)
        .into_iter()
        .filter_map(|(heading, lines)| {
            let id = Channel::from_id(&heading)?;
            Some(channel_copy(id, &lines, &front.url))
        })
        .fold(Vec::<ChannelCopy>::new(), |mut acc, copy| {
            if !acc.iter().any(|c| c.id == copy.id) {
                acc.push(copy);
            }
            acc
        });
    Ok(Promotion {
        path: dir.join(PROMOTION),
        image: front
            .image
            .as_deref()
            .map(str::trim)
            .filter(|i| !i.is_empty())
            .map(|i| dir.join(i)),
        title: front.title,
        url: front.url,
        alt: front.alt,
        channels,
    })
}

fn split_frontmatter(text: &str) -> Result<(&str, &str), String> {
    let text = text.trim_start_matches('\u{feff}');
    let rest = text
        .strip_prefix("---")
        .and_then(|r| r.strip_prefix('\n').or_else(|| r.strip_prefix("\r\n")))
        .ok_or("no frontmatter")?;
    let mut offset = 0;
    for line in rest.split_inclusive('\n') {
        if line.trim_end() == "---" {
            return Ok((&rest[..offset], &rest[offset + line.len()..]));
        }
        offset += line.len();
    }
    Err("frontmatter is not closed".into())
}

/// `## heading` sections as (lowercased heading, lines). A `# ` heading ends a section.
fn sections(body: &str) -> Vec<(String, Vec<&str>)> {
    let mut out: Vec<(String, Vec<&str>)> = Vec::new();
    let mut open = false;
    for line in body.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
            out.push((heading.trim().to_lowercase(), Vec::new()));
            open = true;
        } else if line.starts_with("# ") {
            open = false;
        } else if open && let Some((_, lines)) = out.last_mut() {
            lines.push(line);
        }
    }
    out
}

fn channel_copy(id: Channel, lines: &[&str], url: &str) -> ChannelCopy {
    let field = |name: &str| {
        lines
            .iter()
            .find_map(|l| l.trim().strip_prefix(name))
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .map(str::to_owned)
    };
    // The caption ends at the first status line, whichever comes first.
    let end = lines
        .iter()
        .position(|l| {
            let l = l.trim_start();
            l.starts_with("approve:") || l.starts_with("posted:")
        })
        .unwrap_or(lines.len());
    let kept = lines[..end]
        .iter()
        .copied()
        .filter(|l| !(id == Channel::Reddit && is_reddit_meta(l)));
    ChannelCopy {
        id,
        body: tidy(kept).replace("{link}", url),
        approve: field("approve:"),
        posted: field("posted:"),
    }
}

fn is_reddit_meta(line: &str) -> bool {
    let line = line.trim_start();
    line.starts_with("subreddit:") || line.starts_with("title:")
}

/// Joins lines, trims the ends and collapses runs of blank lines into one.
fn tidy<'a>(lines: impl Iterator<Item = &'a str>) -> String {
    let mut out: Vec<&str> = Vec::new();
    for line in lines {
        let line = line.trim_end();
        if line.is_empty() && out.last().is_none_or(|l| l.is_empty()) {
            continue;
        }
        out.push(line);
    }
    while out.last().is_some_and(|l| l.is_empty()) {
        out.pop();
    }
    out.join("\n")
}

/// Byte ranges of the links in `text`, without trailing sentence punctuation.
pub fn link_ranges(text: &str) -> Vec<std::ops::Range<usize>> {
    URL.find_iter(text)
        .map(|link| {
            let url = link
                .as_str()
                .trim_end_matches(['.', ',', ';', ':', '!', '?', ')', '"', '\'']);
            link.start()..link.start() + url.len()
        })
        .collect()
}

/// Length of a post as X counts it: each link, with or without a scheme, counts as
/// 23; Latin and common punctuation count 1 per character; anything else (CJK,
/// emoji) counts 2, with an emoji sequence (ZWJ, flags, variation selectors) counted
/// once.
pub fn x_length(text: &str) -> usize {
    let mut length = 0;
    let mut at = 0;
    for range in x_link_ranges(text) {
        length += weighted(&text[at..range.start]) + X_URL_LENGTH;
        at = range.end;
    }
    length + weighted(&text[at..])
}

/// Links as X finds them: `https://…`, or a bare domain on a common top-level domain
/// (`datahub.io/core/x`), without trailing sentence punctuation.
fn x_link_ranges(text: &str) -> Vec<std::ops::Range<usize>> {
    X_URL
        .find_iter(text)
        .filter(|link| !text[..link.start()].ends_with('@'))
        .map(|link| {
            let url = link
                .as_str()
                .trim_end_matches(['.', ',', ';', ':', '!', '?', ')', '"', '\'']);
            link.start()..link.start() + url.len()
        })
        .collect()
}

static X_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?ix)
        https?://\S+
        | \b(?:[a-z0-9](?:[a-z0-9-]*[a-z0-9])?\.)+
          (?:com|org|net|edu|gov|io|ai|co|uk|de|fr|dev|app|info|eu|me|ly|us|ca|au|blog|news|xyz)
          \b(?:/\S*)?",
    )
    .expect("valid X link pattern")
});

fn weighted(text: &str) -> usize {
    use unicode_segmentation::UnicodeSegmentation;
    text.graphemes(true)
        .map(|g| {
            if g.chars().all(light) {
                g.chars().count()
            } else {
                2
            }
        })
        .sum()
}

/// The code points X counts as one.
fn light(c: char) -> bool {
    matches!(u32::from(c), 0..=4351 | 8192..=8205 | 8208..=8223 | 8242..=8247)
}

/// An X compose link with `text` prefilled, percent-encoded (spaces as `%20`).
pub fn x_intent_url(text: &str) -> String {
    format!("{X_INTENT}{}", percent_encode(text))
}

/// A Bluesky compose link with `text` prefilled.
pub fn bluesky_intent_url(text: &str) -> String {
    format!("{BLUESKY_INTENT}{}", percent_encode(text))
}

fn percent_encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}
