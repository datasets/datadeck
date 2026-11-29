//! `PROMOTION.md`: frontmatter plus one `## <channel>` section per channel, read as
//! the owner's post tool reads it.

use super::{Channel, ChannelCopy, PROMOTION, Promotion};
use regex::Regex;
use std::collections::HashMap;
use std::path::Path;
use std::sync::LazyLock;

/// X counts every link as this many characters, whatever its length.
const X_URL_LENGTH: usize = 23;
const X_INTENT: &str = "https://x.com/intent/post?text=";
const BLUESKY_INTENT: &str = "https://bsky.app/intent/compose?text=";

static COMMENT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<!--(?s:.*?)-->").expect("valid comment pattern"));
static URL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"https?://\S+").expect("valid URL pattern"));
static BLANK_RUN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\n{3,}").expect("valid blank-run pattern"));
static FRONT_KEY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([A-Za-z_][\w-]*):\s*(.*)$").expect("valid key pattern"));
static FENCE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^ {0,3}(`{3,}|~{3,})(.*)$").expect("valid fence pattern"));
static HEADING: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(#{1,2})\s+(.+?)\s*$").expect("valid heading pattern"));
static STATUS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(approve|posted):\s*(.*?)\s*$").expect("valid status pattern"));
static PLAIN_FIELD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([a-z]+):\s*(.+?)\s*$").expect("valid field pattern"));
static INLINE_FIELD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([A-Za-z]+):\s*(\S.*?)\s*$").expect("valid field pattern"));
static LINE_BREAK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\s*\n\s*").expect("valid line-break pattern"));
static LABEL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*\**([^:*]+?)\**:\**\s*$").expect("valid label pattern"));

/// Labels that mark a fence as the channel's copy (so does a fence with no label).
const BODY_LABELS: [&str; 7] = [
    "body",
    "copy",
    "text",
    "post",
    "message",
    "comment",
    "first comment",
];

/// Parses a `PROMOTION.md` found in release directory `dir`. Only the six channel
/// sections are kept; image paths resolve against `dir` (existence is not checked).
///
/// The parsing follows the owner's post tool (`datopian/marketing` `tools/post/lib.mjs`)
/// line for line, so each caption is exactly the text the tool would post: in a
/// section with ``` fences only the copy fence counts; in an older unfenced section
/// everything but `approve:`/`posted:` lines, leading `title:`/`subreddit:` fields
/// and HTML comments is copy. `{link}` becomes the story link with the channel's
/// `utm_*` tags. Hacker News has no text, so its caption is its title.
pub fn parse_promotion(text: &str, dir: &Path) -> Result<Promotion, String> {
    let (front, body) = split_frontmatter(text)?;
    let meta = frontmatter(front);
    let get = |key: &str| meta.get(key).cloned().unwrap_or_default();
    let (url, campaign) = (get("url"), get("utm_campaign"));
    let mut channels = Vec::new();
    for (id, section) in sections(body)? {
        let link = channel_link(&url, id.id(), &campaign);
        let caption = match id {
            Channel::Hn => section.fields.get("title").cloned().unwrap_or_default(),
            _ => section.body.replace("{link}", &link),
        };
        channels.push(ChannelCopy {
            id,
            body: caption,
            approve: Some(section.approve).filter(|v| !v.is_empty()),
            posted: Some(section.posted).filter(|v| !v.is_empty()),
        });
    }
    Ok(Promotion {
        path: dir.join(PROMOTION),
        image: meta
            .get("image")
            .map(|i| i.trim())
            .filter(|i| !i.is_empty())
            .map(|i| dir.join(i)),
        title: get("title"),
        url,
        alt: get("alt"),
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

/// `key: value` lines, with one pair of surrounding quotes removed, as the post tool
/// reads them (not full YAML: a colon inside a value is fine).
fn frontmatter(front: &str) -> HashMap<String, String> {
    let mut meta = HashMap::new();
    for line in front.lines() {
        let line = line.trim_end_matches('\r');
        let Some(kv) = FRONT_KEY.captures(line) else {
            continue;
        };
        let mut value = kv[2].trim();
        if value.len() >= 2
            && ((value.starts_with('"') && value.ends_with('"'))
                || (value.starts_with('\'') && value.ends_with('\'')))
        {
            value = &value[1..value.len() - 1];
        }
        meta.insert(kv[1].to_owned(), value.to_owned());
    }
    meta
}

/// One line of a channel section, as the post tool classifies it.
enum Raw<'a> {
    Open,
    In(&'a str),
    Close,
    Out(&'a str),
}

#[derive(Default)]
struct Section {
    body: String,
    fields: HashMap<String, String>,
    approve: String,
    posted: String,
}

/// The channel sections in file order. A `#` or `##` heading outside a fence ends a
/// section; only `## <channel>` starts one.
fn sections(body: &str) -> Result<Vec<(Channel, Section)>, String> {
    let mut done: Vec<(Channel, Vec<Raw>)> = Vec::new();
    let mut current: Option<(Channel, Vec<Raw>)> = None;
    let mut fence: Option<(char, usize)> = None;
    for line in body.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        let marker = FENCE.captures(line);
        if let Some((ch, len)) = fence {
            let closes = marker.as_ref().is_some_and(|f| {
                f[1].starts_with(ch) && f[1].len() >= len && f[2].trim().is_empty()
            });
            let item = if closes {
                fence = None;
                Raw::Close
            } else {
                Raw::In(line)
            };
            if let Some((_, raw)) = current.as_mut() {
                raw.push(item);
            }
            continue;
        }
        if let Some(f) = marker {
            let run = f.get(1).map_or("", |m| m.as_str());
            fence = run.chars().next().map(|ch| (ch, run.len()));
            if let Some((_, raw)) = current.as_mut() {
                raw.push(Raw::Open);
            }
            continue;
        }
        if let Some(h) = HEADING.captures(line) {
            done.extend(current.take());
            if &h[1] == "##"
                && let Some(id) = Channel::from_id(&h[2].to_lowercase())
            {
                if done.iter().any(|(c, _)| *c == id) {
                    return Err(format!("duplicate section: ## {}", id.id()));
                }
                current = Some((id, Vec::new()));
            }
            continue;
        }
        if let Some((_, raw)) = current.as_mut() {
            raw.push(Raw::Out(line));
        }
    }
    done.extend(current.take());
    done.into_iter()
        .map(|(id, raw)| {
            let section = if raw.iter().any(|r| matches!(r, Raw::Open)) {
                fenced(id, &raw)?
            } else {
                plain(id, &raw)
            };
            Ok((id, section))
        })
        .collect()
}

fn field_names(id: Channel) -> &'static [&'static str] {
    match id {
        Channel::Reddit => &["title", "subreddit"],
        Channel::Hn => &["title"],
        _ => &[],
    }
}

/// Unfenced (older) format: leading field lines, then everything else is the copy.
fn plain(id: Channel, raw: &[Raw]) -> Section {
    let mut section = Section::default();
    let mut rest: Vec<&str> = Vec::new();
    for line in raw.iter().filter_map(|r| match r {
        Raw::Out(l) | Raw::In(l) => Some(*l),
        _ => None,
    }) {
        if let Some(m) = STATUS.captures(line) {
            set_status(&mut section, &m[1], &m[2]);
            continue;
        }
        rest.push(line);
    }
    let mut i = rest.iter().take_while(|l| l.trim().is_empty()).count();
    while i < rest.len() {
        match PLAIN_FIELD.captures(rest[i]) {
            Some(m) if field_names(id).contains(&&m[1]) => {
                section.fields.insert(m[1].to_owned(), m[2].to_owned());
                i += 1;
            }
            _ => break,
        }
    }
    let body = rest[i..].join("\n");
    let body = COMMENT.replace_all(&body, "");
    section.body = BLANK_RUN.replace_all(&body, "\n\n").trim().to_owned();
    section
}

/// Fenced format (paste sheet): the copy is inside the fences; the line above a
/// fence labels it (`Title:`, `Subreddit:`, `URL:`, a body label or none). A fence
/// under any other label is for pasting by hand and is not read.
fn fenced(id: Channel, raw: &[Raw]) -> Result<Section, String> {
    let name = id.id();
    let mut section = Section::default();
    let mut body: Option<String> = None;
    let mut label: Option<String> = None;
    let mut block: Option<Vec<&str>> = None;
    let allowed = |l: &str| field_names(id).contains(&l) || l == "url";
    for r in raw {
        match r {
            Raw::Open => block = Some(Vec::new()),
            Raw::In(line) => {
                if let Some(b) = block.as_mut() {
                    b.push(line);
                }
            }
            Raw::Close => {
                let text = block
                    .take()
                    .unwrap_or_default()
                    .join("\n")
                    .trim()
                    .to_owned();
                match label.take() {
                    Some(l) if allowed(&l) => {
                        if section.fields.contains_key(&l) {
                            return Err(format!("## {name}: two values for {l}"));
                        }
                        let value = LINE_BREAK.replace_all(&text, " ").into_owned();
                        section.fields.insert(l, value);
                    }
                    l if l.as_deref().is_none_or(|l| BODY_LABELS.contains(&l)) => {
                        if body.is_some() {
                            return Err(format!("## {name}: more than one copy fence"));
                        }
                        body = Some(text);
                    }
                    _ => {}
                }
            }
            Raw::Out(line) => {
                if let Some(m) = STATUS.captures(line) {
                    set_status(&mut section, &m[1], &m[2]);
                    label = None;
                    continue;
                }
                if line.trim().is_empty() {
                    continue;
                }
                if let Some(m) = INLINE_FIELD.captures(line) {
                    let key = m[1].to_lowercase();
                    if field_names(id).contains(&key.as_str()) {
                        section.fields.insert(key, m[2].to_owned());
                        label = None;
                        continue;
                    }
                }
                // An empty label counts as none (copy), as in the tool.
                label = LABEL
                    .captures(line)
                    .map(|l| l[1].trim().to_lowercase())
                    .filter(|l| !l.is_empty());
            }
        }
    }
    if block.is_some() {
        return Err(format!("## {name}: unclosed fence"));
    }
    section.body = body.unwrap_or_default();
    Ok(section)
}

fn set_status(section: &mut Section, key: &str, value: &str) {
    if key == "approve" {
        section.approve = value.to_owned();
    } else {
        section.posted = value.to_owned();
    }
}

/// The story link as the post tool tags it for `channel`: `utm_source=<channel>`,
/// `utm_medium=social` and, when set, `utm_campaign`, replacing any already there
/// and serialised as a browser's `URL` would. An unparsable link is left as is.
pub fn channel_link(url: &str, channel: &str, campaign: &str) -> String {
    let Ok(mut parsed) = url::Url::parse(url) else {
        return url.to_owned();
    };
    let mut pairs: Vec<(String, String)> = parsed
        .query_pairs()
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();
    let mut set = |key: &str, value: &str| match pairs.iter().position(|(k, _)| k == key) {
        Some(at) => {
            pairs[at].1 = value.to_owned();
            let mut seen = false;
            pairs.retain(|(k, _)| {
                if k != key {
                    return true;
                }
                let keep = !seen;
                seen = true;
                keep
            });
        }
        None => pairs.push((key.to_owned(), value.to_owned())),
    };
    set("utm_source", channel);
    set("utm_medium", "social");
    if !campaign.is_empty() {
        set("utm_campaign", campaign);
    }
    parsed.query_pairs_mut().clear().extend_pairs(pairs);
    parsed.into()
}

/// Byte ranges of the links in `text`, without trailing sentence punctuation. A
/// closing parenthesis is dropped only when the link has no opening one, as
/// `@atproto/api`'s `RichText` does, so `…/Bridge_(game)` keeps its `)`.
pub fn link_ranges(text: &str) -> Vec<std::ops::Range<usize>> {
    URL.find_iter(text)
        .map(|link| {
            let mut url = link.as_str();
            loop {
                let trimmed = url.trim_end_matches(['.', ',', ';', ':', '!', '?', '"', '\'']);
                let trimmed = match trimmed.strip_suffix(')') {
                    Some(rest) if !trimmed.contains('(') => rest,
                    _ => trimmed,
                };
                if trimmed.len() == url.len() {
                    break;
                }
                url = trimmed;
            }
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
