//! The owner's governed post tool for Factory stories (`datopian/marketing`
//! `tools/post/post.mjs`). The Deck runs its dry run (`--json`) to show whether a
//! channel's copy passes the checks and the posting rule, and, when every gate
//! clears and the user confirms, runs it with `--post` under `dotenvx` so the tool
//! itself posts and writes `posted:` back. DataDeck never writes `PROMOTION.md`.
//!
//! Command lines are built by pure functions; the report parser is tested on dry-run
//! output captured from the real tool.

use crate::factory::Channel;
use serde::Deserialize;
use std::ffi::OsString;
use std::io::Read;
#[cfg(unix)]
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub const TOOL_PREFERENCE: &str = "post-tool";
pub const ENV_PREFERENCE: &str = "post-tool-env";
pub const DEFAULT_TOOL: &str = "~/src/datopian/marketing/tools/post/post.mjs";
pub const DEFAULT_ENV: &str = "~/src/rufuspollock/secrets/.env";
/// Output shown in the panel is cut to this many characters.
pub const OUTPUT_CAP: usize = 4000;
pub const CHECK_TIMEOUT: Duration = Duration::from_secs(60);
pub const POST_TIMEOUT: Duration = Duration::from_secs(180);
/// Where GUI apps look for `node` and `dotenvx` when `PATH` is short.
const EXTRA_PATHS: [&str; 3] = ["/opt/homebrew/bin", "/usr/local/bin", "~/.local/bin"];

/// Everything needed to run the tool.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolConfig {
    pub tool: PathBuf,
    pub env_file: PathBuf,
    pub node: PathBuf,
    /// Needed only to post.
    pub dotenvx: Option<PathBuf>,
    /// Channels the tool posts itself (`POSTERS` in `post.mjs`).
    pub posters: Vec<Channel>,
}

impl ToolConfig {
    /// The tool's kill switch: while `STOP` exists beside it, nothing is posted.
    pub fn kill_switch(&self) -> PathBuf {
        self.tool.with_file_name("STOP")
    }

    pub fn posts(&self, channel: Channel) -> bool {
        self.posters.contains(&channel)
    }
}

fn expand(path: &str, home: Option<&Path>) -> PathBuf {
    match (path.trim().strip_prefix("~/"), home) {
        (Some(rest), Some(home)) => home.join(rest),
        _ => PathBuf::from(path.trim()),
    }
}

/// The preferences `post-tool` and `post-tool-env`, with their defaults.
pub fn paths(
    tool: Option<String>,
    env_file: Option<String>,
    home: Option<&Path>,
) -> (PathBuf, PathBuf) {
    let pick = |value: Option<String>, default: &str| {
        let value = value.filter(|v| !v.trim().is_empty());
        expand(value.as_deref().unwrap_or(default), home)
    };
    (pick(tool, DEFAULT_TOOL), pick(env_file, DEFAULT_ENV))
}

/// Finds a program on `PATH`, then in the usual Homebrew and user directories.
pub fn find_program(name: &str, path: Option<OsString>, home: Option<&Path>) -> Option<PathBuf> {
    let mut dirs: Vec<PathBuf> = path
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default();
    dirs.extend(EXTRA_PATHS.iter().map(|d| expand(d, home)));
    dirs.into_iter()
        .map(|d| d.join(name))
        .find(|candidate| candidate.is_file())
}

/// The channels in `export const POSTERS = { bluesky: postBluesky, … }`.
pub fn poster_channels(source: &str) -> Vec<Channel> {
    let Some(start) = source.find("const POSTERS") else {
        return Vec::new();
    };
    let rest = &source[start..];
    let (Some(open), Some(close)) = (rest.find('{'), rest.find('}')) else {
        return Vec::new();
    };
    if close < open {
        return Vec::new();
    }
    rest[open + 1..close]
        .split(',')
        .filter_map(|entry| Channel::from_id(entry.split(':').next()?.trim()))
        .collect()
}

/// The tool as configured on this Mac, or `None` when the tool file or `node` is
/// missing (the feature is then not shown).
pub fn config() -> Option<ToolConfig> {
    let home = dirs::home_dir();
    let (tool, env_file) = paths(
        crate::read_preference(TOOL_PREFERENCE),
        crate::read_preference(ENV_PREFERENCE),
        home.as_deref(),
    );
    if !tool.is_file() {
        return None;
    }
    let path = std::env::var_os("PATH");
    let node = find_program("node", path.clone(), home.as_deref())?;
    let dotenvx = find_program("dotenvx", path, home.as_deref());
    let posters = std::fs::read_to_string(&tool)
        .map(|s| poster_channels(&s))
        .unwrap_or_default();
    Some(ToolConfig {
        tool,
        env_file,
        node,
        dotenvx,
        posters,
    })
}

/// `node <tool> <PROMOTION.md> --channel <id> --json`: the dry run. Its only network
/// call is a GET of the story link.
pub fn check_argv(config: &ToolConfig, promotion: &Path, channel: Channel) -> Vec<OsString> {
    vec![
        config.node.clone().into(),
        config.tool.clone().into(),
        promotion.into(),
        "--channel".into(),
        channel.id().into(),
        "--json".into(),
    ]
}

/// `dotenvx run --quiet --strict -f <env> -- node <tool> <PROMOTION.md> --channel <id>
/// --post`, or `None` without `dotenvx`.
pub fn post_argv(config: &ToolConfig, promotion: &Path, channel: Channel) -> Option<Vec<OsString>> {
    let dotenvx = config.dotenvx.clone()?;
    Some(vec![
        dotenvx.into(),
        "run".into(),
        "--quiet".into(),
        "--strict".into(),
        "-f".into(),
        config.env_file.clone().into(),
        "--".into(),
        config.node.clone().into(),
        config.tool.clone().into(),
        promotion.into(),
        "--channel".into(),
        channel.id().into(),
        "--post".into(),
    ])
}

/// One channel's dry-run report, as `post.mjs --json` prints it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Report {
    pub channel: String,
    pub mode: String,
    pub hash: String,
    pub approval: String,
    pub factcheck: String,
    pub factcheck_hash: String,
    pub posted: Option<String>,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    pub length: Option<u64>,
    pub limit: Option<u64>,
    /// Exactly what the tool would post (its approval hash covers this).
    pub payload: serde_json::Value,
}

/// The payload as label and value lines for the confirm step: the text, then the
/// link card or embed (link, title, image and alt text), in the tool's words.
pub fn payload_lines(payload: &serde_json::Value) -> Vec<(&'static str, String)> {
    let text = |v: &serde_json::Value| v.as_str().map(str::to_owned);
    let mut lines = Vec::new();
    for key in ["text", "content", "title", "first_comment"] {
        if let Some(value) = text(&payload[key]) {
            lines.push((
                match key {
                    "title" => "Title",
                    "first_comment" => "First comment",
                    _ => "Text",
                },
                value,
            ));
        }
    }
    if let Some(url) = text(&payload["url"]) {
        lines.push(("Link", url));
    }
    for card in [&payload["card"], &payload["embed"]] {
        if let Some(uri) = text(&card["uri"]).or_else(|| text(&card["url"])) {
            lines.push(("Link card", uri));
        }
        if let Some(title) = text(&card["title"]).filter(|t| !t.is_empty()) {
            lines.push(("Card title", title));
        }
        if card["image"].is_object() {
            let image = &card["image"];
            lines.push(("Image", text(&image["path"]).unwrap_or_default()));
            let alt = text(&image["alt"]).unwrap_or_default();
            lines.push((
                "Alt text",
                if alt.trim().is_empty() {
                    "none".into()
                } else {
                    alt
                },
            ));
        }
    }
    if payload["image"].is_object() {
        lines.push(("Image", text(&payload["image"]["path"]).unwrap_or_default()));
    }
    lines
}

/// The payload's text (`text` or `content`), to compare with the caption the Deck shows.
pub fn payload_text(payload: &serde_json::Value) -> Option<&str> {
    payload["text"]
        .as_str()
        .or_else(|| payload["content"].as_str())
}

/// The reports in the tool's `--json` output. On anything unexpected the error is
/// the output's first lines, to show as they are.
pub fn parse_report(output: &str) -> Result<Vec<Report>, String> {
    let first_lines = || {
        let lines: Vec<String> = output
            .lines()
            .take(8)
            .map(|line| cap_line(line, LINE_CAP))
            .collect();
        if lines.is_empty() {
            "The post tool printed nothing.".to_owned()
        } else {
            lines.join("\n")
        }
    };
    let start = output.find('[').ok_or_else(first_lines)?;
    let reports: Vec<Report> =
        serde_json::from_str(output[start..].trim()).map_err(|_| first_lines())?;
    if reports.is_empty() || reports.iter().any(|r| r.channel.is_empty()) {
        return Err(first_lines());
    }
    Ok(reports)
}

/// Whether the tool would post: every gate `post.mjs --post` applies, in its order,
/// as far as a dry run shows them. Credentials are checked by the tool itself when
/// it runs under `dotenvx`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gates {
    pub reasons: Vec<String>,
}

impl Gates {
    pub fn clear(&self) -> bool {
        self.reasons.is_empty()
    }
}

pub fn gates(report: &Report, config: &ToolConfig, kill_switch_on: bool) -> Gates {
    let mut reasons = Vec::new();
    let channel = Channel::from_id(&report.channel);
    if kill_switch_on {
        reasons.push(format!(
            "Kill switch is on: {} exists, so all posting is stopped.",
            config.kill_switch().display()
        ));
    }
    if report.mode == "human" {
        reasons.push("A human posts this channel: open it, post, then record it.".into());
    }
    if !report.errors.is_empty() {
        reasons.push(format!("Checks failed: {}", report.errors.join("; ")));
    }
    if let Some(posted) = report.posted.as_deref().filter(|p| !p.is_empty()) {
        reasons.push(format!("Already posted: {posted}"));
    }
    if report.approval != "approved" && report.factcheck != "pass" {
        reasons.push(format!(
            "Not cleared to post: approval is {} and the fact check is {}. Rufus adds approve: {}, or a second agent fact-checks the pack ({}).",
            or_none(&report.approval),
            or_none(&report.factcheck),
            report.hash,
            report.factcheck_hash
        ));
    }
    if !channel.is_some_and(|c| config.posts(c)) {
        reasons.push(format!(
            "The post tool has no {} poster yet.",
            report.channel
        ));
    }
    if config.dotenvx.is_none() {
        reasons.push("dotenvx is not installed, so the tool cannot read its credentials.".into());
    }
    if !config.env_file.is_file() {
        reasons.push(format!(
            "No secrets file at {} (preference post-tool-env).",
            config.env_file.display()
        ));
    }
    Gates { reasons }
}

fn or_none(value: &str) -> &str {
    if value.is_empty() { "none" } else { value }
}

/// What a finished run printed. `code` is `None` when a signal ended it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Output {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

impl Output {
    #[cfg(test)]
    pub fn success(&self) -> bool {
        self.code == Some(0)
    }

    /// Standard output then standard error, scrubbed and cut to [`OUTPUT_CAP`]
    /// characters, for the panel.
    pub fn shown(&self) -> String {
        let text = [self.stdout.trim(), self.stderr.trim()]
            .into_iter()
            .filter(|t| !t.is_empty())
            .collect::<Vec<_>>()
            .join("\n");
        cap(&scrub(&text), OUTPUT_CAP)
    }
}

/// Each line of tool output shown is at most this many characters.
pub const LINE_CAP: usize = 240;

fn cap_line(line: &str, limit: usize) -> String {
    match line.char_indices().nth(limit) {
        Some((at, _)) => format!("{}…", &line[..at]),
        None => line.to_owned(),
    }
}

/// Tool output as the panel shows it: lines that name a password, token, secret or
/// bearer are hidden (the app never reads the secrets, so it cannot redact their
/// values), and every line is capped.
pub fn scrub(text: &str) -> String {
    const WORDS: [&str; 4] = ["password", "token", "secret", "bearer"];
    text.lines()
        .map(|line| {
            let lower = line.to_lowercase();
            if WORDS.iter().any(|w| lower.contains(w)) {
                "[line hidden: it may name a credential]".to_owned()
            } else {
                cap_line(line, LINE_CAP)
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn cap(text: &str, limit: usize) -> String {
    match text.char_indices().nth(limit) {
        Some((at, _)) => format!("{}\n… (output cut)", &text[..at]),
        None => text.to_owned(),
    }
}

/// Why a run gave no output.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunError {
    /// The program did not start: nothing ran.
    NotStarted(String),
    /// Over the time limit: the whole process group was killed.
    TimedOut(Duration),
}

impl std::fmt::Display for RunError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotStarted(why) => write!(f, "{why}"),
            Self::TimedOut(limit) => write!(
                f,
                "The post tool did not finish within {} seconds and was stopped.",
                limit.as_secs()
            ),
        }
    }
}

/// Runs `argv` (blocking; call it on the background executor) with the program
/// directories on `PATH`, no input, and a time limit. The program runs in its own
/// process group, and on timeout the whole group is killed: `dotenvx run` starts
/// `node` as a child (execa), so killing `dotenvx` alone would leave `node` running.
pub fn run(argv: &[OsString], timeout: Duration) -> Result<Output, RunError> {
    let (program, args) = argv
        .split_first()
        .ok_or_else(|| RunError::NotStarted("Nothing to run.".into()))?;
    let mut path: Vec<PathBuf> = argv[..1]
        .iter()
        .chain(
            argv.iter()
                .filter(|a| Path::new(a).file_name() == Some("node".as_ref())),
        )
        .filter_map(|p| Path::new(p).parent().map(Path::to_path_buf))
        .collect();
    if let Some(existing) = std::env::var_os("PATH") {
        path.extend(std::env::split_paths(&existing));
    }
    let path = std::env::join_paths(path).map_err(|e| RunError::NotStarted(e.to_string()))?;
    let mut command = Command::new(program);
    command
        .args(args)
        .env("PATH", path)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(unix)]
    command.process_group(0);
    let mut child = command
        .spawn()
        .map_err(|e| {
            RunError::NotStarted(format!(
                "Could not start {}: {e}",
                Path::new(program).display()
            ))
        })?;
    #[cfg(unix)]
    let kill_group = {
        let group = child.id() as libc::pid_t;
        move |_: &mut std::process::Child| {
            // SAFETY: kill(2) with a negative pid signals that process group; the group
            // is the child's own (process_group(0) above), never this app's.
            unsafe {
                libc::kill(-group, libc::SIGKILL);
            }
        }
    };
    // Windows has no process groups here: end the child itself.
    #[cfg(not(unix))]
    let kill_group = |child: &mut std::process::Child| {
        child.kill().ok();
    };
    let (Some(mut stdout), Some(mut stderr)) = (child.stdout.take(), child.stderr.take()) else {
        kill_group(&mut child);
        child.wait().ok();
        return Err(RunError::NotStarted("no output pipes".into()));
    };
    let out_reader = std::thread::spawn(move || {
        let mut text = String::new();
        stdout.read_to_string(&mut text).ok();
        text
    });
    let err_reader = std::thread::spawn(move || {
        let mut text = String::new();
        stderr.read_to_string(&mut text).ok();
        text
    });
    let started = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {}
            Err(_) => {
                kill_group(&mut child);
                child.wait().ok();
                return Err(RunError::TimedOut(timeout));
            }
        }
        if started.elapsed() > timeout {
            kill_group(&mut child);
            child.wait().ok();
            return Err(RunError::TimedOut(timeout));
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    // Anything the program left behind in its group goes too.
    kill_group(&mut child);
    Ok(Output {
        code: status.code(),
        stdout: out_reader.join().unwrap_or_default(),
        stderr: err_reader.join().unwrap_or_default(),
    })
}

/// What a `--post` run did, read from its exit code and output by the contract of
/// `post.mjs` (`doPost`, `gatePost`): exit 0 with `posted <channel>: <url>` and
/// `recorded in` is a recorded post; exit 3, or a `posted` line without a recorded
/// one, is a post the tool could not write into `PROMOTION.md`; exit 2 (`refused:`),
/// 64 (usage) and the parse errors of exit 1 come before anything is sent. Anything
/// else (a poster failure, a crash, a signal, a timeout, output it does not
/// recognise) may have posted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ToolOutcome {
    Posted { url: String },
    PostedUnrecorded { url: Option<String>, detail: String },
    MayHavePosted { detail: String },
    NotPosted { reason: String },
}

impl ToolOutcome {
    /// The `posts.jsonl` status that blocks another post, if any.
    pub fn blocking_status(&self) -> Option<crate::bluesky::record::Status> {
        use crate::bluesky::record::Status;
        match self {
            Self::PostedUnrecorded { .. } => Some(Status::PostedUnrecorded),
            Self::MayHavePosted { .. } => Some(Status::MayHavePosted),
            Self::Posted { .. } | Self::NotPosted { .. } => None,
        }
    }
}

pub fn classify_post(channel: Channel, result: &Result<Output, RunError>) -> ToolOutcome {
    let output = match result {
        Err(RunError::NotStarted(why)) => {
            return ToolOutcome::NotPosted {
                reason: why.clone(),
            };
        }
        Err(timeout) => {
            return ToolOutcome::MayHavePosted {
                detail: format!("{timeout} It may have posted before it was stopped."),
            };
        }
        Ok(output) => output,
    };
    let detail = output.shown();
    let lines: Vec<&str> = output.stdout.lines().map(str::trim).collect();
    let posted_prefix = format!("posted {}: ", channel.id());
    let url = lines
        .iter()
        .find_map(|l| l.strip_prefix(posted_prefix.as_str()))
        .map(|u| u.trim().to_owned())
        .filter(|u| !u.is_empty());
    let recorded = lines.iter().any(|l| l.starts_with("recorded in "));
    match (url, output.code) {
        (Some(url), Some(0)) if recorded => ToolOutcome::Posted { url },
        (url @ Some(_), _) | (url @ None, Some(3)) => ToolOutcome::PostedUnrecorded { url, detail },
        (None, Some(2)) if lines.iter().any(|l| l.starts_with("refused:")) => {
            ToolOutcome::NotPosted { reason: detail }
        }
        (None, Some(64)) => ToolOutcome::NotPosted { reason: detail },
        (None, Some(1))
            if lines.first().is_some_and(|l| {
                l.starts_with("parse error:")
                    || l.starts_with("no ## ")
                    || l.starts_with("no channel sections")
            }) =>
        {
            ToolOutcome::NotPosted { reason: detail }
        }
        (None, _) => ToolOutcome::MayHavePosted { detail },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> String {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/promotion")
            .join(name);
        std::fs::read_to_string(path).expect("fixture")
    }

    fn config(dir: &Path) -> ToolConfig {
        let env_file = dir.join("secrets dir/.env");
        std::fs::create_dir_all(env_file.parent().unwrap()).unwrap();
        std::fs::write(&env_file, "").unwrap();
        ToolConfig {
            tool: PathBuf::from("/Users/me/src/my tools/post/post.mjs"),
            env_file,
            node: PathBuf::from("/opt/homebrew/bin/node"),
            dotenvx: Some(PathBuf::from("/Users/me/.local/bin/dotenvx")),
            posters: vec![Channel::Bluesky, Channel::Discord],
        }
    }

    #[test]
    fn builds_the_dry_run_and_post_command_lines() {
        let dir = tempfile::tempdir().unwrap();
        let config = config(dir.path());
        let promo = Path::new("/Users/me/Factory files/releases/arctic sea ice/PROMOTION.md");
        let words = |argv: Vec<OsString>| -> Vec<String> {
            argv.into_iter().map(|a| a.into_string().unwrap()).collect()
        };
        assert_eq!(
            words(check_argv(&config, promo, Channel::Bluesky)),
            [
                "/opt/homebrew/bin/node",
                "/Users/me/src/my tools/post/post.mjs",
                "/Users/me/Factory files/releases/arctic sea ice/PROMOTION.md",
                "--channel",
                "bluesky",
                "--json",
            ]
        );
        let env = config.env_file.display().to_string();
        assert_eq!(
            words(post_argv(&config, promo, Channel::Discord).unwrap()),
            [
                "/Users/me/.local/bin/dotenvx",
                "run",
                "--quiet",
                "--strict",
                "-f",
                env.as_str(),
                "--",
                "/opt/homebrew/bin/node",
                "/Users/me/src/my tools/post/post.mjs",
                "/Users/me/Factory files/releases/arctic sea ice/PROMOTION.md",
                "--channel",
                "discord",
                "--post",
            ]
        );
        let without = ToolConfig {
            dotenvx: None,
            ..config
        };
        assert_eq!(post_argv(&without, promo, Channel::Bluesky), None);
    }

    #[test]
    fn preferences_default_to_the_owner_paths() {
        let home = Path::new("/Users/me");
        assert_eq!(
            paths(None, Some("  ".into()), Some(home)),
            (
                PathBuf::from("/Users/me/src/datopian/marketing/tools/post/post.mjs"),
                PathBuf::from("/Users/me/src/rufuspollock/secrets/.env")
            )
        );
        assert_eq!(
            paths(
                Some("/opt/post.mjs\n".into()),
                Some("~/s/.env".into()),
                Some(home)
            ),
            (
                PathBuf::from("/opt/post.mjs"),
                PathBuf::from("/Users/me/s/.env")
            )
        );
    }

    #[test]
    fn reads_the_posters_from_the_tool_source() {
        let source = "import x from 'y';\n// channel -> poster\nexport const POSTERS = { bluesky: postBluesky, discord: postDiscord };\n";
        assert_eq!(
            poster_channels(source),
            [Channel::Bluesky, Channel::Discord]
        );
        assert!(poster_channels("const OTHER = {}").is_empty());
    }

    #[test]
    fn parses_real_dry_run_reports() {
        // `post.mjs <copy of arctic-sea-ice PROMOTION.md> --channel bluesky --json --offline`
        let reports = parse_report(&fixture("report-bluesky-clear-checks.json")).unwrap();
        assert_eq!(reports.len(), 1);
        let r = &reports[0];
        assert_eq!(
            (r.channel.as_str(), r.mode.as_str()),
            ("bluesky", "automated")
        );
        assert_eq!(r.hash, "06a2e204984e");
        assert_eq!(
            (r.approval.as_str(), r.factcheck.as_str()),
            ("none", "none")
        );
        assert_eq!(r.factcheck_hash, "1341c7fb38cd");
        assert_eq!(r.posted, None);
        assert!(r.errors.is_empty());
        assert_eq!((r.length, r.limit), (Some(206), Some(300)));
        // Every channel of the temperature story, one with errors.
        let all = parse_report(&fixture("temperature-report.json")).unwrap();
        assert_eq!(all.len(), 6);
        let discord = parse_report(&fixture("report-discord-errors.json")).unwrap();
        assert!(discord[0].errors[0].contains("image not found"));
    }

    #[test]
    fn unexpected_output_shows_its_first_lines() {
        let error = parse_report("parse error: ## x: unclosed fence\n").unwrap_err();
        assert_eq!(error, "parse error: ## x: unclosed fence");
        assert!(parse_report("").unwrap_err().contains("printed nothing"));
        assert!(parse_report("[1, 2]").is_err());
        assert!(parse_report("[]").is_err());
        // Leading noise before the JSON is skipped.
        let noisy = format!("warning: x\n{}", fixture("report-bluesky-approved.json"));
        assert_eq!(parse_report(&noisy).unwrap()[0].approval, "approved");
    }

    #[test]
    fn gates_follow_the_tool() {
        let dir = tempfile::tempdir().unwrap();
        let config = config(dir.path());
        let approved = parse_report(&fixture("report-bluesky-approved.json")).unwrap();
        assert!(gates(&approved[0], &config, false).clear());
        // The kill switch stops everything.
        let stopped = gates(&approved[0], &config, true);
        assert!(stopped.reasons[0].contains("Kill switch"));

        let unapproved = parse_report(&fixture("report-bluesky-clear-checks.json")).unwrap();
        let reasons = gates(&unapproved[0], &config, false).reasons;
        assert_eq!(reasons.len(), 1, "{reasons:?}");
        assert!(reasons[0].contains("approve: 06a2e204984e"));
        assert!(reasons[0].contains("1341c7fb38cd"));

        let broken = parse_report(&fixture("report-discord-errors.json")).unwrap();
        let reasons = gates(&broken[0], &config, false).reasons;
        assert!(
            reasons
                .iter()
                .any(|r| r.starts_with("Checks failed: image not found"))
        );

        let all = parse_report(&fixture("temperature-report.json")).unwrap();
        let hn = all.iter().find(|r| r.channel == "hn").unwrap();
        let reasons = gates(hn, &config, false).reasons;
        assert!(reasons.iter().any(|r| r.contains("A human posts")));
        assert!(reasons.iter().any(|r| r.contains("no hn poster")));

        let mut posted = approved[0].clone();
        posted.posted = Some("https://bsky.app/profile/x/post/1 2026-11-20T10:00:00Z".into());
        assert!(gates(&posted, &config, false).reasons[0].starts_with("Already posted"));

        let no_secrets = ToolConfig {
            env_file: dir.path().join("missing.env"),
            ..config
        };
        assert!(gates(&approved[0], &no_secrets, false).reasons[0].contains("No secrets file"));
    }

    #[test]
    fn output_is_capped_and_scrubbed() {
        let output = Output {
            code: Some(1),
            stdout: "abcdefghi\n".repeat(OUTPUT_CAP / 10 + 10),
            stderr: "tail".into(),
        };
        let shown = output.shown();
        assert!(shown.ends_with("… (output cut)"));
        assert!(shown.chars().count() < OUTPUT_CAP + 20);
        assert_eq!(cap("short", 10), "short");
        let leaky = Output {
            code: Some(2),
            stdout: "refused: missing credentials BLUESKY_DATAHUB_APP_PASSWORD\nAuthorization: Bearer xyz\nsome Token here\nkeep me".into(),
            stderr: String::new(),
        };
        let shown = leaky.shown();
        assert!(
            !shown.contains("xyz") && !shown.contains("APP_PASSWORD") && !shown.contains("Token"),
            "{shown}"
        );
        assert!(shown.ends_with("keep me"));
        // Unreadable dry-run output: each line is capped too.
        let long = format!("{}\n", "x".repeat(5000));
        let error = parse_report(&long).unwrap_err();
        assert!(error.chars().count() <= LINE_CAP + 1, "{}", error.len());
    }

    #[test]
    fn shows_the_payload_the_tool_would_post() {
        let report = &parse_report(&fixture("report-bluesky-approved.json")).unwrap()[0];
        let lines = payload_lines(&report.payload);
        let get = |label: &str| {
            lines
                .iter()
                .find(|(l, _)| *l == label)
                .map(|(_, v)| v.as_str())
        };
        assert!(
            get("Text")
                .unwrap()
                .starts_with("The Arctic's 2026 sea ice minimum")
        );
        assert!(get("Link card").unwrap().contains("utm_source=bluesky"));
        assert!(get("Card title").unwrap().starts_with("The 20 lowest"));
        assert_eq!(get("Image"), Some("promo/minimum.png"));
        assert!(get("Alt text").unwrap().starts_with("Dot chart"));
        assert_eq!(payload_text(&report.payload), get("Text"));
        let discord = serde_json::json!({"channel": "discord", "content": "Hi", "embed": {"url": "https://d", "title": "T", "image": null}});
        assert_eq!(payload_text(&discord), Some("Hi"));
        assert!(payload_lines(&discord).contains(&("Link card", "https://d".into())));
    }

    fn out(code: Option<i32>, stdout: &str) -> Result<Output, RunError> {
        Ok(Output {
            code,
            stdout: stdout.into(),
            stderr: String::new(),
        })
    }

    #[test]
    fn post_outcomes_follow_the_tool_contract() {
        let b = Channel::Bluesky;
        let url = "https://bsky.app/profile/datahubio.bsky.social/post/3abc";
        assert_eq!(
            classify_post(
                b,
                &out(
                    Some(0),
                    &format!("posted bluesky: {url}\nrecorded in /x/PROMOTION.md")
                )
            ),
            ToolOutcome::Posted { url: url.into() }
        );
        // Exit 3: posted, could not write posted: back.
        let unrecorded = classify_post(
            b,
            &out(
                Some(3),
                &format!(
                    "posted bluesky: {url}\nWARNING: posted but could not record it (EACCES). Run: --mark-posted {url}"
                ),
            ),
        );
        assert!(
            matches!(&unrecorded, ToolOutcome::PostedUnrecorded { url: Some(u), .. } if u == url)
        );
        assert!(unrecorded.blocking_status().is_some());
        // Exit 3 without the line, or the line with any other exit: still posted.
        assert!(matches!(
            classify_post(b, &out(Some(3), "")),
            ToolOutcome::PostedUnrecorded { url: None, .. }
        ));
        assert!(matches!(
            classify_post(b, &out(Some(1), &format!("posted bluesky: {url}"))),
            ToolOutcome::PostedUnrecorded { .. }
        ));
        assert!(matches!(
            classify_post(b, &out(None, &format!("posted bluesky: {url}"))),
            ToolOutcome::PostedUnrecorded { .. }
        ));
        // Refusals and errors before sending.
        for (code, text) in [
            (Some(2), "refused: kill switch is on (/x/STOP)"),
            (Some(64), "unknown channel: y"),
            (Some(1), "parse error: ## x: unclosed fence"),
            (Some(1), "no ## bluesky section in /x/PROMOTION.md"),
        ] {
            let outcome = classify_post(b, &out(code, text));
            assert!(
                matches!(outcome, ToolOutcome::NotPosted { .. }),
                "{text}: {outcome:?}"
            );
            assert_eq!(outcome.blocking_status(), None);
        }
        assert!(matches!(
            classify_post(b, &Err(RunError::NotStarted("no dotenvx".into()))),
            ToolOutcome::NotPosted { .. }
        ));
        // Anything ambiguous may have posted.
        for result in [
            out(
                Some(1),
                "bluesky post failed: fetch failed\nnothing recorded; fix and re-run",
            ),
            out(Some(1), ""),
            out(None, ""),
            out(Some(0), "something else"),
            out(Some(2), "no refusal line"),
            Err(RunError::TimedOut(Duration::from_secs(180))),
        ] {
            let outcome = classify_post(b, &result);
            assert!(
                matches!(outcome, ToolOutcome::MayHavePosted { .. }),
                "{result:?}: {outcome:?}"
            );
            assert!(outcome.blocking_status().is_some());
        }
        // A posted line for another channel does not count as this one.
        assert!(matches!(
            classify_post(
                b,
                &out(Some(0), "posted discord: https://d\nrecorded in /x")
            ),
            ToolOutcome::MayHavePosted { .. }
        ));
        let timeout = classify_post(b, &Err(RunError::TimedOut(Duration::from_secs(180))));
        assert!(
            matches!(&timeout, ToolOutcome::MayHavePosted { detail } if detail.contains("may have posted"))
        );
    }

    #[test]
    #[cfg_attr(windows, ignore = "runs Unix shell tools")]
    fn runs_a_program_and_stops_one_that_hangs() {
        let ok = run(
            &["/bin/echo".into(), "hello".into()],
            Duration::from_secs(5),
        )
        .unwrap();
        assert!(ok.success());
        assert_eq!(ok.stdout.trim(), "hello");
        let failing = run(
            &["/bin/sh".into(), "-c".into(), "exit 3".into()],
            Duration::from_secs(5),
        )
        .unwrap();
        assert_eq!(failing.code, Some(3));
        let slow = run(
            &["/bin/sleep".into(), "5".into()],
            Duration::from_millis(200),
        );
        assert_eq!(
            slow.unwrap_err(),
            RunError::TimedOut(Duration::from_millis(200))
        );
        assert!(matches!(
            run(&["/nonexistent/program".into()], Duration::from_secs(1)),
            Err(RunError::NotStarted(_))
        ));
    }

    #[test]
    #[cfg_attr(windows, ignore = "runs Unix shell tools")]
    fn a_timeout_kills_the_children_too() {
        // Like `dotenvx run -- node …`: the program starts a child that outlives it
        // unless its whole process group is killed.
        let dir = tempfile::tempdir().unwrap();
        let marker = dir.path().join("child-ran");
        let script = format!("(sleep 1; touch '{}') & wait", marker.display());
        let result = run(
            &["/bin/sh".into(), "-c".into(), script.into()],
            Duration::from_millis(200),
        );
        assert!(matches!(result, Err(RunError::TimedOut(_))));
        std::thread::sleep(Duration::from_millis(1500));
        assert!(!marker.exists(), "the child kept running after the timeout");
    }
}
