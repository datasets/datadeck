//! `datadeck account bluesky …` and `datadeck post bluesky …`. The password is read
//! from a named environment variable, so it never appears in argv or in any output.
//! `post bluesky` is a dry run unless `--send` is given.

use super::{PostDraft, account, record};
use serde_json::json;
use std::path::PathBuf;

pub const USAGE: &str = "Usage:
  datadeck account bluesky set --handle HANDLE --password-env VAR
  datadeck account bluesky status
  datadeck account bluesky remove
  datadeck post bluesky --text TEXT [--image PATH --alt ALT] [--send]";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    Set {
        handle: String,
        password_env: String,
    },
    Status,
    Remove,
    Post {
        text: String,
        image: Option<PathBuf>,
        alt: String,
        send: bool,
    },
}

/// Parses the arguments after `datadeck` (starting with `account` or `post`).
pub fn parse(args: &[String]) -> Result<Command, String> {
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["account", "bluesky", "set", rest @ ..] => {
            let mut flags = Flags::parse(rest, &["--handle", "--password-env"], &[])?;
            let handle = flags.take("--handle").ok_or("set needs --handle HANDLE")?;
            let password_env = flags.take("--password-env").ok_or(
                "set needs --password-env VAR (the name of a variable holding the app password)",
            )?;
            Ok(Command::Set {
                handle,
                password_env,
            })
        }
        ["account", "bluesky", "status"] => Ok(Command::Status),
        ["account", "bluesky", "remove"] => Ok(Command::Remove),
        ["post", "bluesky", rest @ ..] => {
            let mut flags = Flags::parse(rest, &["--text", "--image", "--alt"], &["--send"])?;
            let text = flags.take("--text").ok_or("post needs --text TEXT")?;
            let image = flags.take("--image").map(PathBuf::from);
            let alt = flags.take("--alt").unwrap_or_default();
            if image.is_some() && alt.trim().is_empty() {
                return Err("An image needs --alt ALT (alt text).".into());
            }
            if image.is_none() && !alt.is_empty() {
                return Err("--alt goes with --image.".into());
            }
            Ok(Command::Post {
                text,
                image,
                alt,
                send: flags.switches.contains(&"--send"),
            })
        }
        _ => Err(format!("Unknown command.\n{USAGE}")),
    }
}

struct Flags<'a> {
    values: Vec<(&'a str, String)>,
    switches: Vec<&'a str>,
}

impl<'a> Flags<'a> {
    fn parse(args: &[&'a str], valued: &[&str], switches: &[&str]) -> Result<Self, String> {
        let mut out = Flags {
            values: Vec::new(),
            switches: Vec::new(),
        };
        let mut args = args.iter();
        while let Some(&arg) = args.next() {
            if valued.contains(&arg) {
                let value = args.next().ok_or_else(|| format!("{arg} needs a value"))?;
                if out.values.iter().any(|(k, _)| *k == arg) {
                    return Err(format!("{arg} is given twice"));
                }
                out.values.push((arg, (*value).to_owned()));
            } else if switches.contains(&arg) {
                out.switches.push(arg);
            } else if arg == "--password" {
                return Err(
                    "Pass the password through --password-env VAR, not on the command line.".into(),
                );
            } else {
                return Err(format!("Unknown option {arg}.\n{USAGE}"));
            }
        }
        Ok(out)
    }

    fn take(&mut self, key: &str) -> Option<String> {
        let at = self.values.iter().position(|(k, _)| *k == key)?;
        Some(self.values.remove(at).1)
    }
}

/// Runs a command, printing to stdout. Errors are for stderr.
pub fn run(command: Command) -> Result<(), String> {
    match command {
        Command::Set {
            handle,
            password_env,
        } => {
            let password = std::env::var(&password_env)
                .ok()
                .filter(|v| !v.trim().is_empty())
                .ok_or_else(|| format!("The environment variable {password_env} is not set."))?;
            let handle = account::save(&handle, &password)?;
            println!("Saved Bluesky account {handle}");
            Ok(())
        }
        Command::Status => {
            match account::status()? {
                None => println!(
                    "No Bluesky account is set up. Add one with: datadeck account bluesky set --handle HANDLE --password-env VAR"
                ),
                Some(a) => println!(
                    "Bluesky account: {}\nApp password: {}",
                    a.handle,
                    match (a.has_password, a.source) {
                        (true, source) => format!("stored ({})", source.label()),
                        (false, _) => "not stored".into(),
                    }
                ),
            }
            Ok(())
        }
        Command::Remove => {
            match account::remove()? {
                Some(handle) => println!("Removed Bluesky account {handle}"),
                None => println!("No Bluesky account was saved."),
            }
            Ok(())
        }
        Command::Post {
            text,
            image,
            alt,
            send,
        } => post(text, image, alt, send),
    }
}

fn post(text: String, image: Option<PathBuf>, alt: String, send: bool) -> Result<(), String> {
    let (prepared, original) = match &image {
        Some(path) => {
            let bytes = std::fs::read(path)
                .map_err(|e| format!("Could not read {}: {e}", path.display()))?;
            let prepared =
                super::prepare_image(&bytes).map_err(|e| format!("{}: {e}", path.display()))?;
            (Some(prepared), bytes.len())
        }
        None => (None, 0),
    };
    let draft = PostDraft {
        text,
        image: prepared,
        alt,
    };
    if !send {
        return dry_run(&draft, image.as_deref(), original);
    }
    let (creds, _) = account::credentials()?;
    let posted = match super::post(&creds, &draft) {
        Ok(posted) => posted,
        Err(error) => {
            if error.may_have_posted()
                && let Some(path) = record::path()
            {
                // Best effort: the error below already says to check first.
                record::append(
                    &path,
                    &record::PostRecord {
                        item: "cli".into(),
                        channel: "bluesky".into(),
                        url: String::new(),
                        time: super::now(),
                        handle: creds.handle.clone(),
                        status: record::Status::MayHavePosted,
                    },
                )
                .ok();
            }
            return Err(error.to_string());
        }
    };
    println!("Posted as @{}: {}", creds.handle, posted.url);
    // The post is out: a failure to record it is a warning, never a failing exit
    // that would invite a second post.
    let recorded = match record::path() {
        Some(path) => record::append(
            &path,
            &record::PostRecord {
                item: "cli".into(),
                channel: "bluesky".into(),
                url: posted.url.clone(),
                time: super::now(),
                handle: creds.handle,
                status: record::Status::Posted,
            },
        ),
        None => Err("no configuration directory for posts.jsonl".into()),
    };
    if let Err(error) = recorded {
        eprintln!(
            "warning: posted ({}), but not recorded: {error}. Do not post it again.",
            posted.url
        );
    }
    Ok(())
}

fn dry_run(
    draft: &PostDraft,
    path: Option<&std::path::Path>,
    original: usize,
) -> Result<(), String> {
    println!("DRY RUN: nothing is sent. Add --send to post.");
    match account::status()? {
        Some(a) => println!(
            "Would post as @{} (app password {})",
            a.handle,
            if a.has_password {
                a.source.label()
            } else {
                "not stored"
            }
        ),
        None => println!("No Bluesky account is set up; --send would fail."),
    }
    let meta = draft.image.as_ref().map(|image| {
        let note = if image.bytes.len() == original {
            String::new()
        } else {
            format!(", re-encoded from {original} bytes")
        };
        println!(
            "Image: {} · {} bytes, {}, {}×{}{note}",
            path.map(|p| p.display().to_string()).unwrap_or_default(),
            image.bytes.len(),
            image.mime,
            image.width,
            image.height,
        );
        super::ImageMeta {
            blob: json!({
                "$type": "blob",
                "ref": { "$link": "(set by uploadBlob on --send)" },
                "mimeType": image.mime,
                "size": image.bytes.len(),
            }),
            width: image.width,
            height: image.height,
        }
    });
    let record = super::build_post(&draft.text, None, meta.as_ref(), &draft.alt, &super::now())
        .map_err(|e| e.to_string())?;
    println!(
        "Text: {} / {} characters",
        super::grapheme_len(draft.text.trim()),
        super::MAX_GRAPHEMES
    );
    println!("Record (app.bsky.feed.post):");
    println!(
        "{}",
        serde_json::to_string_pretty(&record).map_err(|e| e.to_string())?
    );
    Ok(())
}
