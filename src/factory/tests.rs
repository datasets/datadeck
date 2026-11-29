use super::*;
use std::collections::HashSet;

const TODAY: &str = "2026-11-28";

fn today() -> NaiveDate {
    day(TODAY)
}

fn day(text: &str) -> NaiveDate {
    NaiveDate::parse_from_str(text, "%Y-%m-%d").expect("test date")
}

fn fixture_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/factory")
}

fn fixture() -> Factory {
    load(&fixture_dir(), today())
}

fn item<'a>(factory: &'a Factory, kind: MineKind, slug: &str) -> &'a MineItem {
    factory
        .items
        .iter()
        .find(|i| i.kind == kind && i.slug == slug)
        .unwrap_or_else(|| panic!("no {kind:?} {slug}"))
}

fn story<'a>(factory: &'a Factory, slug: &str) -> &'a MineItem {
    item(factory, MineKind::Story, slug)
}

fn dataset<'a>(factory: &'a Factory, slug: &str) -> &'a MineItem {
    item(factory, MineKind::Dataset, slug)
}

const PROMO: &str = "---
title: Sea ice
url: https://datahub.io/blog/sea-ice
image: promo/chart.png
alt: A chart
utm_campaign: ice
---

# Copy

Intro text, not a channel.

## x

Ice is low. Data: {link}

<!-- a note
spanning lines -->

approve: abc123
posted: https://x.com/datahub/status/1

## reddit

subreddit: datasets
title: Sea ice data

<!-- First comment below. -->

I work on DataHub.

approve:
posted:

## hn

title: Sea ice

approve:
posted:

# Notes (not posted)

## Newsletter excerpt

Not a channel.

## mastodon

Not whitelisted.
";

#[test]
fn loads_fixture_warning_only_about_the_missing_svg() {
    let factory = fixture();
    assert!(!factory.missing);
    // The fixture copies the temperature PROMOTION.md but not its SVG.
    assert_eq!(factory.warnings.len(), 1, "{:?}", factory.warnings);
    assert!(factory.warnings[0].contains("2026-temperature-record-hurdle.svg"));
}

#[test]
fn emits_one_item_per_kind_and_slug() {
    let factory = fixture();
    let keys: HashSet<_> = factory
        .items
        .iter()
        .map(|i| (i.kind, i.slug.clone()))
        .collect();
    assert_eq!(keys.len(), factory.items.len());
    // oil-prices is both a story and a dataset; the dataset merges with its repo row.
    story(&factory, "oil-prices");
    let oil = dataset(&factory, "oil-prices");
    assert!(oil.repo);
    assert_eq!(oil.desc, "Brent crude and WTI oil prices from US EIA");
    // 10 story slugs; 3 published datasets plus 10 repo-only rows.
    let stories = factory
        .items
        .iter()
        .filter(|i| i.kind == MineKind::Story)
        .count();
    assert_eq!(stories, 10);
    assert_eq!(factory.items.len(), 10 + 3 + 10);
}

#[test]
fn ignores_post_and_index_rows() {
    let factory = fixture();
    for slug in ["story-review-index", "doge-savings-claim"] {
        assert!(factory.items.iter().all(|i| i.slug != slug), "{slug}");
    }
}

#[test]
fn stage_is_the_highest_status() {
    let factory = fixture();
    assert_eq!(story(&factory, "keeling-curve").stage, Some(Stage::Live));
    assert_eq!(
        story(&factory, "heat-quiet-killer").stage,
        Some(Stage::Review)
    );
    assert_eq!(story(&factory, "birth-rates").stage, Some(Stage::Live));
}

#[test]
fn title_comes_from_the_newest_row() {
    let factory = fixture();
    let birth = story(&factory, "birth-rates");
    assert_eq!(
        birth.title,
        "Birth rates are below replacement in most of the world, and still falling"
    );
    assert_eq!(birth.short, "Birth rates");
    assert_eq!(birth.updated, Some(day("2026-11-08")));
}

#[test]
fn live_at_prefers_blog_then_datahub_then_site() {
    let factory = fixture();
    let keeling = story(&factory, "keeling-curve");
    assert_eq!(keeling.live_at.as_deref(), Some("site"));
    assert_eq!(
        keeling.url.as_deref(),
        Some("https://datapressr.datahub.io/stories/keeling-curve")
    );
    let birth = story(&factory, "birth-rates");
    assert_eq!(birth.live_at.as_deref(), Some("datahub-blog"));
    assert_eq!(
        birth.url.as_deref(),
        Some("https://datahub.io/blog/birth-rates")
    );
    let quiet = story(&factory, "heat-quiet-killer");
    assert_eq!(quiet.live_at, None);
    assert!(
        quiet
            .url
            .as_deref()
            .is_some_and(|u| u.contains("flowershow"))
    );

    let row = |venue: &str| PubRow {
        kind: "story".into(),
        slug: "s".into(),
        venue: venue.into(),
        url: format!("https://{venue}.test/s"),
        status: "live".into(),
        updated: "2026-11-01".into(),
        ..PubRow::default()
    };
    let rows = [row("site"), row("datahub"), row("artifact")];
    let items = roll_up(&rows, &[], HashMap::new(), today());
    assert_eq!(items[0].live_at.as_deref(), Some("datahub"));
}

#[test]
fn groups_copy_ready_live_stories_with_promotion() {
    let factory = fixture();
    for slug in ["arctic-sea-ice", "2026-temperature-record-hurdle"] {
        let s = story(&factory, slug);
        assert_eq!(s.group, MineGroup::CopyReadyUnposted, "{slug}");
        assert_eq!(s.reason, "Copy ready, 0/6 posted");
    }
    let arctic = story(&factory, "arctic-sea-ice");
    assert_eq!(
        arctic.chart,
        Some(fixture_dir().join("releases/arctic-sea-ice/promo/minimum.png"))
    );
    // The temperature story's image is an SVG that is not in the fixture: chartless.
    assert_eq!(
        story(&factory, "2026-temperature-record-hurdle").chart,
        None
    );
}

#[test]
fn groups_stuck_stories_with_reason() {
    let factory = fixture();
    let keeling = story(&factory, "keeling-curve");
    assert_eq!(keeling.group, MineGroup::Stuck);
    assert_eq!(keeling.reason, "Live on site, draft on DataHub");
    let quiet = story(&factory, "heat-quiet-killer");
    assert_eq!(quiet.group, MineGroup::Stuck);
    assert_eq!(quiet.reason, "In review for 7 weeks");
}

#[test]
fn groups_broken_datasets_and_fine() {
    let factory = fixture();
    let sp = dataset(&factory, "s-and-p-500-companies");
    assert_eq!(sp.group, MineGroup::Broken404);
    assert!(sp.broken);
    assert_eq!(sp.reason, "DataHub page returns 404");
    assert_eq!(
        dataset(&factory, "airport-codes").group,
        MineGroup::Datasets
    );
    assert_eq!(dataset(&factory, "airports").group, MineGroup::Datasets);
    // Tooling and docs repos are searchable but not listed as datasets.
    assert_eq!(dataset(&factory, "datapressr").group, MineGroup::Fine);
    assert_eq!(dataset(&factory, "collective").group, MineGroup::Fine);
    // Live without copy, young or venues agreeing: fine.
    assert_eq!(story(&factory, "heat-deaths").group, MineGroup::Fine);
    assert_eq!(story(&factory, "birth-rates").group, MineGroup::Fine);
}

#[test]
fn archived_repos_are_not_listed() {
    let repo = RepoRow {
        name: "old".into(),
        class: "core dataset".into(),
        archived: "true".into(),
        pushed_at: "2020-01-01".into(),
        datahub_status: "listed-in-sitemap".into(),
        ..RepoRow::default()
    };
    let items = roll_up(&[], &[repo], HashMap::new(), today());
    assert_eq!(items[0].group, MineGroup::Fine);
}

#[test]
fn draft_story_younger_than_28_days_is_fine() {
    let rows = [PubRow {
        kind: "story".into(),
        slug: "new".into(),
        venue: "flowershow-drafts".into(),
        status: "draft".into(),
        updated: "2026-11-01".into(),
        ..PubRow::default()
    }];
    let items = roll_up(&rows, &[], HashMap::new(), today());
    assert_eq!(items[0].group, MineGroup::Fine);
    let items = roll_up(&rows, &[], HashMap::new(), day("2026-12-01"));
    assert_eq!(items[0].group, MineGroup::Stuck);
    assert_eq!(items[0].reason, "In draft for 4 weeks");
}

#[test]
fn items_are_in_display_order() {
    let factory = fixture();
    let groups: Vec<_> = factory.items.iter().map(|i| i.group).collect();
    assert!(groups.is_sorted());
    let ready: Vec<_> = factory
        .items
        .iter()
        .filter(|i| i.group == MineGroup::CopyReadyUnposted)
        .map(|i| i.slug.as_str())
        .collect();
    assert_eq!(ready, ["arctic-sea-ice", "2026-temperature-record-hurdle"]);
    let datasets: Vec<_> = factory
        .items
        .iter()
        .filter(|i| i.group == MineGroup::Datasets)
        .filter_map(|i| i.updated)
        .collect();
    assert!(datasets.is_sorted_by(|a, b| a >= b));
}

#[test]
fn tallies_the_fixture() {
    let factory = fixture();
    assert_eq!(
        tally(&factory.items, 6),
        Tally {
            stories: 10,
            live: 9,
            copy_ready: 2,
            posted: 0,
            review: 1,
            repos: 12,
            broken: 3,
            found: 6,
        }
    );
}

#[test]
fn tally_counts_fully_posted_stories() {
    let mut factory = fixture();
    let arctic = factory
        .items
        .iter_mut()
        .find(|i| i.slug == "arctic-sea-ice")
        .expect("arctic");
    if let Some(promo) = &mut arctic.promotion {
        for channel in &mut promo.channels {
            channel.posted = Some("https://example.test".into());
        }
    }
    arctic.group = MineGroup::Fine;
    let t = tally(&factory.items, 0);
    assert_eq!((t.copy_ready, t.posted), (1, 1));
}

#[test]
fn missing_directory_is_flagged_not_an_error() {
    let factory = load(Path::new("/nonexistent/factory"), today());
    assert!(factory.missing);
    assert!(factory.items.is_empty());
}

#[test]
fn malformed_rows_become_warnings() {
    let dir = tempfile::tempdir().expect("temp dir");
    let csv = "kind,slug,title,source_path,venue,url,status,updated\n\
        story,good,\"A, title\",p,site,https://a.test,live,2026-11-01\n\
        story,short-row\n\
        story,\"unterminated,x\n";
    fs::write(dir.path().join(PUBLICATIONS), csv).expect("write csv");
    let factory = load(dir.path(), today());
    assert!(!factory.missing);
    assert_eq!(factory.items.len(), 1);
    assert_eq!(factory.items[0].title, "A, title");
    // One for the short row, one for the missing repos file.
    assert!(
        factory
            .warnings
            .iter()
            .any(|w| w.contains("publications.csv"))
    );
    assert!(
        factory
            .warnings
            .iter()
            .any(|w| w.contains("datasets-repos.csv"))
    );
}

#[test]
fn bad_promotion_becomes_a_warning() {
    let dir = tempfile::tempdir().expect("temp dir");
    let release = dir.path().join("releases/broken");
    fs::create_dir_all(&release).expect("mkdir");
    fs::write(release.join(PROMOTION), "no frontmatter here").expect("write");
    let factory = load(dir.path(), today());
    assert!(factory.warnings.iter().any(|w| w.contains("PROMOTION.md")));
}

#[test]
fn any_promotion_file_is_flagged_readable_or_not() {
    let dir = tempfile::tempdir().expect("temp dir");
    let write = |slug: &str, text: &str| {
        let release = dir.path().join("releases").join(slug);
        fs::create_dir_all(&release).expect("mkdir");
        fs::write(release.join(PROMOTION), text).expect("write");
    };
    write("broken", "## bluesky\n\n```\nunclosed fence\n");
    write(
        "empty",
        "---\ntitle: Empty\nurl: https://datahub.io/blog/empty\n---\n\nNotes only.\n",
    );
    write(
        "ready",
        "---\ntitle: Ready\nurl: https://datahub.io/blog/ready\n---\n\n## bluesky\n\nCopy {link}\n\napprove:\nposted:\n",
    );
    fs::create_dir_all(dir.path().join("releases/plain")).expect("mkdir");
    fs::write(
        dir.path().join(PUBLICATIONS),
        "kind,slug,title,source_path,venue,url,status,updated\n\
         story,broken,Broken,,datahub-blog,https://datahub.io/blog/broken,live,2026-11-20\n\
         story,empty,Empty,,datahub-blog,https://datahub.io/blog/empty,live,2026-11-20\n\
         story,ready,Ready,,datahub-blog,https://datahub.io/blog/ready,live,2026-11-20\n\
         story,plain,Plain,,datahub-blog,https://datahub.io/blog/plain,live,2026-11-20\n\
         dataset,broken,Broken data,,datahub,https://datahub.io/core/broken,live,2026-11-20\n",
    )
    .expect("write");
    let factory = load(dir.path(), today());
    let broken = story(&factory, "broken");
    assert!(broken.promotion.is_none());
    assert!(broken.promotion_file);
    let empty = story(&factory, "empty");
    assert!(
        empty
            .promotion
            .as_ref()
            .is_some_and(|p| p.channels.is_empty())
    );
    assert!(empty.promotion_file);
    assert!(story(&factory, "ready").promotion_file);
    assert!(!story(&factory, "plain").promotion_file);
    // A dataset sharing the slug of a release with PROMOTION.md counts too.
    assert!(dataset(&factory, "broken").promotion_file);
    assert!(promotion_file_exists(dir.path(), "broken"));
    assert!(!promotion_file_exists(dir.path(), "plain"));
    assert!(!promotion_file_exists(dir.path(), "missing"));
}

#[test]
fn parses_only_whitelisted_channels() {
    let promo = parse_promotion(PROMO, Path::new("/r/sea-ice")).expect("parse");
    let ids: Vec<_> = promo.channels.iter().map(|c| c.id).collect();
    assert_eq!(ids, [Channel::X, Channel::Reddit, Channel::Hn]);
    assert_eq!(promo.title, "Sea ice");
    assert_eq!(promo.alt, "A chart");
    assert_eq!(promo.path, Path::new("/r/sea-ice/PROMOTION.md"));
    assert_eq!(
        promo.image,
        Some(PathBuf::from("/r/sea-ice/promo/chart.png"))
    );
}

#[test]
fn channel_bodies_are_cleaned_and_expanded() {
    let promo = parse_promotion(PROMO, Path::new("/r")).expect("parse");
    let x = promo.channel(Channel::X).expect("x");
    // `{link}` carries the channel's UTM tags, as the post tool expands it.
    assert_eq!(
        x.body,
        "Ice is low. Data: https://datahub.io/blog/sea-ice?utm_source=x&utm_medium=social&utm_campaign=ice"
    );
    let reddit = promo.channel(Channel::Reddit).expect("reddit");
    assert_eq!(reddit.body, "I work on DataHub.");
    // Hacker News posts a title and a link, so its caption is the title.
    assert_eq!(promo.channel(Channel::Hn).expect("hn").body, "Sea ice");
}

#[test]
fn approve_and_posted_are_none_when_empty() {
    let promo = parse_promotion(PROMO, Path::new("/r")).expect("parse");
    let x = promo.channel(Channel::X).expect("x");
    assert_eq!(x.approve.as_deref(), Some("abc123"));
    assert_eq!(x.posted.as_deref(), Some("https://x.com/datahub/status/1"));
    let reddit = promo.channel(Channel::Reddit).expect("reddit");
    assert_eq!(
        (reddit.approve.as_deref(), reddit.posted.as_deref()),
        (None, None)
    );
    assert_eq!(promo.posted_count(), 1);
}

#[test]
fn posted_without_approve_does_not_leak_into_the_caption() {
    let text = "---\ntitle: T\nurl: https://a.test/t\n---\n\n## x\n\nShort copy. {link}\n\nposted: https://x.com/datahub/status/9\n\n## bluesky\n\nOther copy.\nposted:\napprove: abc\n";
    let promo = parse_promotion(text, Path::new("/r")).expect("parse");
    let x = promo.channel(Channel::X).expect("x");
    assert_eq!(
        x.body,
        "Short copy. https://a.test/t?utm_source=x&utm_medium=social"
    );
    assert_eq!(x.posted.as_deref(), Some("https://x.com/datahub/status/9"));
    assert_eq!(x.approve, None);
    let bluesky = promo.channel(Channel::Bluesky).expect("bluesky");
    assert_eq!(bluesky.body, "Other copy.");
    assert_eq!(bluesky.approve.as_deref(), Some("abc"));
}

#[test]
fn missing_csv_columns_become_warnings() {
    let dir = tempfile::tempdir().expect("temp dir");
    // `status` renamed to `state`: every row fails to read.
    let csv = "kind,slug,title,source_path,venue,url,state,updated\n\
        story,a,A,p,site,https://a.test,live,2026-11-01\n\
        story,b,B,p,site,https://b.test,live,2026-11-01\n";
    fs::write(dir.path().join(PUBLICATIONS), csv).expect("write csv");
    let factory = load(dir.path(), today());
    assert!(factory.items.is_empty());
    let pubs: Vec<_> = factory
        .warnings
        .iter()
        .filter(|w| w.contains("publications.csv"))
        .collect();
    assert_eq!(pubs.len(), 2, "{pubs:?}");
    assert!(pubs[0].contains("status"), "{}", pubs[0]);
}

#[test]
fn parses_real_promotion_files() {
    let factory = fixture();
    let temp = story(&factory, "2026-temperature-record-hurdle");
    let promo = temp.promotion.as_ref().expect("promotion");
    assert_eq!(promo.channels.len(), 6);
    assert!(promo.channels.iter().all(|c| !c.body.contains("<!--")));
    assert!(promo.channels.iter().all(|c| !c.body.contains("{link}")));
    let reddit = promo.channel(Channel::Reddit).expect("reddit");
    assert!(reddit.body.starts_with("I work on DataHub."));
    assert!(!reddit.body.contains("Newsletter"));
    let linkedin = promo.channel(Channel::Linkedin).expect("linkedin");
    assert!(
        linkedin
            .body
            .ends_with("Read the story: https://datahub.io/blog/2026-temperature-record-hurdle?utm_source=linkedin&utm_medium=social&utm_campaign=temperature_hurdle_2026")
    );
    assert!(!linkedin.body.contains("Notes (not posted)"));
}

fn promotion_fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/promotion")
        .join(name)
}

/// The text the post tool's dry run (`--json`) says it would post for each channel:
/// `text`, Discord's `content`, Reddit's `first_comment` and HN's `title`.
fn tool_texts(report: &str) -> Vec<(String, String)> {
    let text = fs::read_to_string(promotion_fixture(report)).expect("report fixture");
    let reports: Vec<serde_json::Value> = serde_json::from_str(&text).expect("report JSON");
    reports
        .iter()
        .map(|r| {
            let payload = &r["payload"];
            let text = ["text", "content", "first_comment", "title"]
                .iter()
                .find_map(|k| payload[*k].as_str())
                .expect("payload text");
            (r["channel"].as_str().unwrap().to_owned(), text.to_owned())
        })
        .collect()
}

fn assert_matches_tool(promo: &Promotion, report: &str) {
    let expected = tool_texts(report);
    assert_eq!(promo.channels.len(), expected.len(), "{report}");
    for (channel, text) in expected {
        let id = Channel::from_id(&channel).expect("channel id");
        let copy = promo.channel(id).expect("channel in promotion");
        assert_eq!(copy.body, text, "{report}: {channel}");
    }
}

#[test]
fn unfenced_captions_equal_what_the_post_tool_would_post() {
    // temperature-report.json: `post.mjs PROMOTION.md --json --offline` on a copy of
    // the real file (tests/fixtures/factory/releases/2026-temperature-record-hurdle).
    let dir = fixture_dir().join("releases/2026-temperature-record-hurdle");
    let text = fs::read_to_string(dir.join(PROMOTION)).expect("fixture");
    let promo = parse_promotion(&text, &dir).expect("parse");
    assert_matches_tool(&promo, "temperature-report.json");
}

#[test]
fn fenced_captions_equal_what_the_post_tool_would_post() {
    let dir = promotion_fixture("fenced");
    let text = fs::read_to_string(dir.join(PROMOTION)).expect("fixture");
    let promo = parse_promotion(&text, &dir).expect("parse");
    assert_matches_tool(&promo, "fenced-report.json");
    // Notes outside the fences, the hand-pasted r/opendata title and the `# Notes`
    // fence are never copy; quotes around a frontmatter value are dropped.
    assert!(
        promo
            .channels
            .iter()
            .all(|c| !c.body.contains("never posted"))
    );
    assert!(
        !promo
            .channels
            .iter()
            .any(|c| c.body.contains("pasted by hand"))
    );
    assert_eq!(
        promo.title,
        "The 20 lowest Arctic sea ice minimums all came after 2006"
    );
    let bluesky = promo.channel(Channel::Bluesky).expect("bluesky");
    assert_eq!(bluesky.approve.as_deref(), Some("0123456789ab"));
    let x = promo.channel(Channel::X).expect("x");
    assert_eq!(
        x.posted.as_deref(),
        Some("https://x.com/datahubio/status/1 2026-11-20T10:00:00.000Z")
    );
}

#[test]
fn fence_errors_match_the_post_tool() {
    let head = "---\ntitle: T\nurl: https://a.test/t\n---\n\n";
    let two = format!("{head}## x\n\n```\none\n```\n\n```\ntwo\n```\n");
    assert!(parse_promotion(&two, Path::new("/r")).is_err());
    let open = format!("{head}## x\n\n```\nnever closed\n");
    assert!(parse_promotion(&open, Path::new("/r")).is_err());
    let twice = format!("{head}## x\n\none\n\n## x\n\ntwo\n");
    assert!(parse_promotion(&twice, Path::new("/r")).is_err());
}

#[test]
fn an_empty_label_marks_copy_as_in_the_tool() {
    let text =
        "---\ntitle: T\nurl: https://a.test/t\n---\n\n## bluesky\n\n  :\n\n```\nCopy.\n```\n";
    let promo = parse_promotion(text, Path::new("/r")).expect("parse");
    assert_eq!(promo.channel(Channel::Bluesky).unwrap().body, "Copy.");
}

#[test]
fn channel_links_replace_existing_utm_tags() {
    assert_eq!(
        promotion::channel_link("https://a.test/p?utm_source=old&q=1", "bluesky", "c 1"),
        "https://a.test/p?utm_source=bluesky&q=1&utm_medium=social&utm_campaign=c+1"
    );
    assert_eq!(promotion::channel_link("not a url", "x", ""), "not a url");
}

#[test]
fn rejects_promotion_without_frontmatter() {
    assert!(parse_promotion("## x\nhello", Path::new("/r")).is_err());
    assert!(parse_promotion("---\ntitle: x\n## x\n", Path::new("/r")).is_err());
}

#[test]
fn x_length_counts_each_url_as_23() {
    assert_eq!(x_length("hello"), 5);
    assert_eq!(
        x_length("Data: https://datahub.io/blog/arctic-sea-ice"),
        6 + 23
    );
    assert_eq!(
        x_length("a http://x.co b https://example.com/long/path."),
        4 + 23 + 23 + 1 + 1
    );
    assert_eq!(x_length("km² £"), 5);
}

#[test]
fn x_length_weighs_emoji_and_cjk_and_counts_bare_links() {
    assert_eq!(x_length("Ice 🧊"), 4 + 2);
    assert_eq!(x_length("👨‍👩‍👧"), 2);
    assert_eq!(x_length("❄️"), 2);
    assert_eq!(x_length("日本"), 4);
    // Curly quotes and dashes weigh 1; the ellipsis (U+2026) is outside X's ranges.
    assert_eq!(x_length("“quoted” — ok…"), 15);
    assert_eq!(x_length("See datahub.io/core/co2-ppm."), 4 + 23 + 1);
    assert_eq!(x_length("Mail me@example.com"), 19);
    assert_eq!(x_length("survey.csv"), 10);
}

#[test]
fn x_intent_url_percent_encodes() {
    assert_eq!(
        x_intent_url("Ice & snow: 4.60 km²\nhttps://a.b/c?d=1"),
        "https://x.com/intent/post?text=Ice%20%26%20snow%3A%204.60%20km%C2%B2%0Ahttps%3A%2F%2Fa.b%2Fc%3Fd%3D1"
    );
}

#[test]
fn age_label_uses_days_then_weeks_then_years() {
    let label = |from: &str| age_label(day(from), today());
    assert_eq!(label("2026-11-28"), "0d");
    assert_eq!(label("2026-11-30"), "0d");
    assert_eq!(label("2026-11-15"), "13d");
    assert_eq!(label("2026-11-08"), "20d");
    assert_eq!(label("2026-11-07"), "21d");
    assert_eq!(label("2026-11-06"), "3w");
    assert_eq!(label("2026-10-10"), "7w");
    assert_eq!(label("2026-10-06"), "8w");
    assert_eq!(label("2025-11-28"), "1y");
    assert_eq!(label("2016-01-23"), "10y");
}

#[test]
fn factory_dir_prefers_env_then_preference_then_home() {
    let home = Some(PathBuf::from("/home/me"));
    let env = Some(OsString::from("/env/factory"));
    let pref = Some("~/pref/factory\n".to_owned());
    assert_eq!(
        resolve_factory_dir(env, pref.clone(), home.clone()),
        Path::new("/env/factory")
    );
    assert_eq!(
        resolve_factory_dir(Some(OsString::new()), pref, home.clone()),
        Path::new("/home/me/pref/factory")
    );
    assert_eq!(
        resolve_factory_dir(None, Some(" ".into()), home),
        Path::new("/home/me/src/datasets/factory")
    );
}

#[test]
fn humanises_slugs() {
    let factory = fixture();
    assert_eq!(story(&factory, "arctic-sea-ice").short, "Arctic sea ice");
    assert_eq!(dataset(&factory, "co2-ppm").short, "CO2 PPM");
    assert_eq!(dataset(&factory, "ICC-Incoterms").short, "ICC Incoterms");
}

#[test]
fn humaniser_writes_acronyms_names_and_s_and_p() {
    use super::rollup::humanise;
    assert_eq!(humanise("ev-market-vs-tesla"), "EV market vs Tesla");
    assert_eq!(humanise("s-and-p-500-companies"), "S&P 500 companies");
    assert_eq!(humanise("IMO-IMDG-Codes"), "IMO IMDG Codes");
    assert_eq!(humanise("nyse-other-listings"), "NYSE other listings");
    assert_eq!(
        humanise("us-inflation-components"),
        "US inflation components"
    );
    assert_eq!(humanise("gdp_uk"), "GDP UK");
    assert_eq!(humanise("china-co2-peak"), "China CO2 peak");
    assert_eq!(humanise("the-10-million-cap"), "The 10 million cap");
    // "us" inside a word is not the acronym, and "and" alone stays.
    assert_eq!(humanise("bonus-and-fees"), "Bonus and fees");
    assert_eq!(humanise("vs-the-world"), "Vs the world");
    assert_eq!(humanise(""), "");
}

#[test]
#[ignore = "reads the real Factory directory"]
fn real_factory_summary() {
    let dir = dirs::home_dir().map(|h| h.join("src/datasets/factory"));
    let Some(dir) = dir.filter(|d| d.is_dir()) else {
        println!("no real Factory directory");
        return;
    };
    let factory = load(&dir, today());
    println!("warnings: {:#?}", factory.warnings);
    println!("{:#?}", tally(&factory.items, 0));
    for group in MineGroup::ALL {
        let items: Vec<_> = factory.items.iter().filter(|i| i.group == group).collect();
        println!("{group:?}: {}", items.len());
        for item in items.iter().take(12) {
            let age = item
                .updated
                .map(|d| age_label(d, today()))
                .unwrap_or_default();
            println!("  {:?} {} [{}] {}", item.kind, item.slug, age, item.reason);
        }
    }
}
