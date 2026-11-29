//! Desktop launch arguments: an optional path plus the Deck and screenshot flags.

use crate::deck_view::state::ViewMode;
use crate::factory::Channel;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Launch {
    /// A file, folder, data package or URL to open in the viewer.
    pub path: Option<String>,
    /// Open the bookmark library instead of the Deck.
    pub library: bool,
    pub view: Option<ViewMode>,
    pub query: Option<String>,
    /// A Mine slug, or `found:ID` for a capture.
    pub select: Option<String>,
    pub post: bool,
    /// The Post panel's channel tab.
    pub channel: Option<Channel>,
    /// Open the Bluesky confirm step for the selected item (nothing is sent).
    pub confirm_post: bool,
    /// Open the accounts sheet.
    pub accounts: bool,
    /// Run the post tool's dry run for the selected story's channel.
    pub check_tool: bool,
    /// Open the selected item as Enter would: a capture's panel.
    pub open: bool,
    pub window_size: Option<(f32, f32)>,
    pub print_window_id: bool,
}

impl Launch {
    /// Scripted launches (screenshots) leave the user's preferences alone.
    pub fn is_scripted(&self) -> bool {
        self.view.is_some()
            || self.query.is_some()
            || self.select.is_some()
            || self.post
            || self.channel.is_some()
            || self.confirm_post
            || self.accounts
            || self.check_tool
            || self.open
            || self.window_size.is_some()
            || self.print_window_id
    }
}

pub fn parse(args: &[String]) -> Result<Launch, String> {
    let mut launch = Launch::default();
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let mut value = |flag: &str| {
            args.next()
                .cloned()
                .ok_or_else(|| format!("{flag} needs a value"))
        };
        match arg.as_str() {
            "--library" => launch.library = true,
            "--view" => {
                let mode = value("--view")?;
                launch.view =
                    Some(ViewMode::parse(&mode).ok_or_else(|| {
                        format!("--view must be list, wall or triage, not {mode}")
                    })?);
            }
            "--query" => launch.query = Some(value("--query")?),
            "--select" => launch.select = Some(value("--select")?),
            "--post" => launch.post = true,
            "--channel" => {
                let id = value("--channel")?;
                launch.channel = Some(Channel::from_id(&id).ok_or_else(|| {
                    format!(
                        "--channel must be x, bluesky, discord, reddit, hn or linkedin, not {id}"
                    )
                })?);
            }
            "--confirm-post" => launch.confirm_post = true,
            "--accounts" => launch.accounts = true,
            "--check-tool" => launch.check_tool = true,
            "--open" => launch.open = true,
            "--window-size" => launch.window_size = Some(window_size(&value("--window-size")?)?),
            "--print-window-id" => launch.print_window_id = true,
            flag if flag.starts_with("--") => return Err(format!("Unknown option {flag}")),
            // As before the Deck: the first path opens, later ones are ignored.
            path if launch.path.is_none() => launch.path = Some(path.to_owned()),
            _ => {}
        }
    }
    Ok(launch)
}

fn window_size(text: &str) -> Result<(f32, f32), String> {
    let invalid = || format!("--window-size must look like 1280x800, not {text}");
    let (width, height) = text.split_once(['x', 'X']).ok_or_else(invalid)?;
    let parse = |n: &str| n.trim().parse::<u32>().ok().filter(|n| *n >= 100);
    match (parse(width), parse(height)) {
        (Some(w), Some(h)) => Ok((w as f32, h as f32)),
        _ => Err(invalid()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(text: &str) -> Vec<String> {
        text.split_whitespace().map(str::to_owned).collect()
    }

    #[test]
    fn no_arguments_open_the_deck_with_saved_preferences() {
        let launch = parse(&[]).unwrap();
        assert_eq!(launch, Launch::default());
        assert!(!launch.is_scripted());
    }

    #[test]
    fn paths_and_the_library_flag_keep_working() {
        let launch = parse(&args("examples/field-notes.csv")).unwrap();
        assert_eq!(launch.path.as_deref(), Some("examples/field-notes.csv"));
        assert!(parse(&args("--library")).unwrap().library);
        assert!(!parse(&args("--library")).unwrap().is_scripted());
    }

    #[test]
    fn screenshot_flags_parse_and_mark_the_launch_as_scripted() {
        let launch = parse(&args(
            "--view wall --query co2 --select arctic-sea-ice --post --open --window-size 1280x800 --print-window-id",
        ))
        .unwrap();
        assert_eq!(launch.view, Some(ViewMode::Wall));
        assert_eq!(launch.query.as_deref(), Some("co2"));
        assert_eq!(launch.select.as_deref(), Some("arctic-sea-ice"));
        assert!(launch.post && launch.open && launch.print_window_id);
        assert_eq!(launch.window_size, Some((1280., 800.)));
        assert!(launch.is_scripted());
    }

    #[test]
    fn posting_flags_parse_and_mark_the_launch_as_scripted() {
        let launch = parse(&args(
            "--select found:1 --channel bluesky --confirm-post --accounts --check-tool",
        ))
        .unwrap();
        assert_eq!(launch.channel, Some(Channel::Bluesky));
        assert!(launch.confirm_post && launch.accounts && launch.check_tool);
        assert!(launch.is_scripted());
        assert!(parse(&args("--accounts")).unwrap().is_scripted());
        assert!(parse(&args("--channel mastodon")).is_err());
    }

    #[test]
    fn bad_flags_are_reported() {
        assert!(parse(&args("--view grid")).is_err());
        assert!(parse(&args("--view")).is_err());
        assert!(parse(&args("--window-size 1280")).is_err());
        assert!(parse(&args("--window-size 10x10")).is_err());
        assert!(parse(&args("--frobnicate")).is_err());
    }

    #[test]
    fn several_paths_open_the_first_as_before() {
        let launch = parse(&args("a.csv b.csv")).unwrap();
        assert_eq!(launch.path.as_deref(), Some("a.csv"));
    }
}
