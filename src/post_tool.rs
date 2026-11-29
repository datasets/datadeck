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
}

/// The reports in the tool's `--json` output. On anything unexpected the error is
/// the output's first lines, to show as they are.
pub fn parse_report(output: &str) -> Result<Vec<Report>, String> {
    let first_lines = || {
        let lines: Vec<&str> = output.lines().take(8).collect();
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

/// What a finished run printed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Output {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
}

impl Output {
    /// Standard output then standard error, cut to [`OUTPUT_CAP`] characters.
    pub fn shown(&self) -> String {
        let text = [self.stdout.trim(), self.stderr.trim()]
            .into_iter()
            .filter(|t| !t.is_empty())
            .collect::<Vec<_>>()
            .join("\n");
        cap(&text, OUTPUT_CAP)
    }
}

pub fn cap(text: &str, limit: usize) -> String {
    match text.char_indices().nth(limit) {
        Some((at, _)) => format!("{}\n… (output cut)", &text[..at]),
        None => text.to_owned(),
    }
}

/// Runs `argv` (blocking; call it on the background executor) with the program
/// directories on `PATH`, no input, and a time limit.
pub fn run(argv: &[OsString], timeout: Duration) -> Result<Output, String> {
    let (program, args) = argv.split_first().ok_or("Nothing to run.")?;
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
    let mut child = Command::new(program)
        .args(args)
        .env(
            "PATH",
            std::env::join_paths(path).map_err(|e| e.to_string())?,
        )
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Could not start {}: {e}", Path::new(program).display()))?;
    let mut stdout = child.stdout.take().ok_or("no output pipe")?;
    let mut stderr = child.stderr.take().ok_or("no error pipe")?;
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
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            break status;
        }
        if started.elapsed() > timeout {
            child.kill().ok();
            child.wait().ok();
            return Err(format!(
                "The post tool did not finish within {} seconds and was stopped.",
                timeout.as_secs()
            ));
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    Ok(Output {
        success: status.success(),
        stdout: out_reader.join().unwrap_or_default(),
        stderr: err_reader.join().unwrap_or_default(),
    })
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
    fn output_is_capped() {
        let output = Output {
            success: false,
            stdout: "a".repeat(OUTPUT_CAP + 10),
            stderr: "tail".into(),
        };
        let shown = output.shown();
        assert!(shown.ends_with("… (output cut)"));
        assert!(shown.chars().count() < OUTPUT_CAP + 20);
        assert_eq!(cap("short", 10), "short");
    }

    #[test]
    fn runs_a_program_and_stops_one_that_hangs() {
        let ok = run(
            &["/bin/echo".into(), "hello".into()],
            Duration::from_secs(5),
        )
        .unwrap();
        assert!(ok.success);
        assert_eq!(ok.stdout.trim(), "hello");
        let slow = run(
            &["/bin/sleep".into(), "5".into()],
            Duration::from_millis(200),
        );
        assert!(slow.unwrap_err().contains("did not finish"));
        assert!(run(&["/nonexistent/program".into()], Duration::from_secs(1)).is_err());
    }
}
