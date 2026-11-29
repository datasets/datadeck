use super::account::{self, EnvAccount, Source, Store};
use super::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::thread;

const NOW: &str = "2026-11-29T10:00:00.000Z";

fn blob() -> ImageMeta {
    ImageMeta {
        blob: json!({"$type": "blob", "ref": {"$link": "bafk"}, "mimeType": "image/png", "size": 10}),
        width: 1200,
        height: 912,
    }
}

#[test]
fn builds_a_text_post_with_a_link_facet() {
    let record = build_post("Sea ice data", Some("https://datahub.io/x"), None, "", NOW).unwrap();
    assert_eq!(record["$type"], "app.bsky.feed.post");
    assert_eq!(record["text"], "Sea ice data\nhttps://datahub.io/x");
    assert_eq!(record["createdAt"], NOW);
    let facet = &record["facets"][0];
    assert_eq!(facet["index"]["byteStart"], 13);
    assert_eq!(facet["index"]["byteEnd"], 33);
    assert_eq!(
        facet["features"][0]["$type"],
        "app.bsky.richtext.facet#link"
    );
    assert_eq!(facet["features"][0]["uri"], "https://datahub.io/x");
    assert!(record.get("embed").is_none());
}

#[test]
fn facet_offsets_count_utf8_bytes_past_emoji_and_accents() {
    let text = "Données 🧊 ok: https://a.test/é. Et https://b.test/2";
    let record = build_post(text, None, None, "", NOW).unwrap();
    let facets = record["facets"].as_array().unwrap();
    assert_eq!(facets.len(), 2);
    for facet in facets {
        let start = facet["index"]["byteStart"].as_u64().unwrap() as usize;
        let end = facet["index"]["byteEnd"].as_u64().unwrap() as usize;
        // The byte slice is exactly the link (no trailing full stop).
        assert_eq!(
            &text.as_bytes()[start..end],
            facet["features"][0]["uri"].as_str().unwrap().as_bytes()
        );
    }
    // "Données " is 9 bytes, the ice cube 4 and " ok: " 5: 18 bytes, 14 characters.
    assert_eq!(facets[0]["index"]["byteStart"], 18);
    assert_eq!(facets[0]["features"][0]["uri"], "https://a.test/é");
}

#[test]
fn a_link_already_in_the_text_is_not_repeated() {
    assert_eq!(
        compose_text("See https://a.test", Some("https://a.test")),
        "See https://a.test"
    );
    assert_eq!(compose_text("  ", Some("https://a.test")), "https://a.test");
    assert_eq!(compose_text("Hi", None), "Hi");
}

#[test]
fn images_embed_with_alt_text_and_aspect_ratio() {
    let record = build_post("Chart", None, Some(&blob()), " A chart ", NOW).unwrap();
    let embed = &record["embed"];
    assert_eq!(embed["$type"], "app.bsky.embed.images");
    let image = &embed["images"][0];
    assert_eq!(image["alt"], "A chart");
    assert_eq!(image["image"]["ref"]["$link"], "bafk");
    assert_eq!(image["aspectRatio"], json!({"width": 1200, "height": 912}));
}

#[test]
fn counts_graphemes_and_refuses_over_300() {
    assert_eq!(grapheme_len("e\u{301}🇬🇧👩‍👩‍👧"), 3);
    let fits = "é".repeat(300);
    assert!(build_post(&fits, None, None, "", NOW).is_ok());
    let over = "a".repeat(301);
    assert_eq!(
        build_post(&over, None, None, "", NOW),
        Err(PostError::TooLong(301))
    );
    assert_eq!(build_post("  ", None, None, "", NOW), Err(PostError::Empty));
    assert!(PostError::TooLong(301).to_string().contains("allows 300"));
    // Within 300 characters but over 3000 bytes: the reason says bytes.
    let wide = "\u{1F469}\u{200D}\u{1F469}\u{200D}\u{1F467}\u{200D}\u{1F466}".repeat(150);
    assert_eq!(grapheme_len(&wide), 150);
    let error = validate_text(&wide).unwrap_err();
    assert!(matches!(error, PostError::TooManyBytes(_)), "{error:?}");
    assert!(error.to_string().contains("3000"));
}

#[test]
fn web_urls_come_from_the_record_uri() {
    assert_eq!(
        post_web_url(
            "@Rufus.bsky.social",
            "at://did:plc:abc/app.bsky.feed.post/3kx2"
        )
        .as_deref(),
        Some("https://bsky.app/profile/rufus.bsky.social/post/3kx2")
    );
    assert_eq!(
        post_web_url("a.b", "at://did:plc:abc/app.bsky.feed.like/3kx2"),
        None
    );
    assert_eq!(post_web_url("a.b", "https://x"), None);
}

fn png(width: u32, height: u32, noisy: bool) -> Vec<u8> {
    let mut seed = 7u32;
    let image = image::RgbaImage::from_fn(width, height, |x, y| {
        if noisy {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
            let [a, b, c, _] = seed.to_le_bytes();
            image::Rgba([a, b, c, 255])
        } else {
            image::Rgba([(x % 255) as u8, (y % 255) as u8, 90, 255])
        }
    });
    let mut out = Cursor::new(Vec::new());
    image.write_to(&mut out, image::ImageFormat::Png).unwrap();
    out.into_inner()
}

#[test]
fn small_images_are_kept_and_large_ones_reencoded_under_the_limit() {
    let small = png(320, 200, false);
    let kept = prepare_image(&small).unwrap();
    assert_eq!(
        (kept.mime, kept.width, kept.height),
        ("image/png", 320, 200)
    );
    assert_eq!(kept.bytes, small);

    let big = png(1600, 1200, true);
    assert!(big.len() > MAX_IMAGE_BYTES, "noise PNG should be large");
    let fitted = prepare_image(&big).unwrap();
    assert_eq!(fitted.mime, "image/jpeg");
    assert!(fitted.bytes.len() <= MAX_IMAGE_BYTES);
    // Aspect ratio survives the downscale.
    assert_eq!(fitted.width * 3, fitted.height * 4);
    assert!(prepare_image(b"not an image").is_err());
}

#[test]
fn tiny_previews_are_not_worth_attaching() {
    assert!(worth_attaching(192, 128));
    assert!(!worth_attaching(64, 64));
}

#[test]
fn credentials_debug_hides_the_password() {
    let creds = Credentials {
        handle: "a.test".into(),
        password: "abcd-efgh-ijkl-mnop".into(),
    };
    assert!(!format!("{creds:?}").contains("abcd"));
}

// ---------- the client against a local stub ----------

struct Seen {
    line: String,
    headers: HashMap<String, String>,
    body: Vec<u8>,
}

/// Answers one request per canned reply, in order, then stops. Status 0 reads the
/// request and closes the connection without a reply.
fn stub(replies: Vec<(u16, String)>) -> (String, thread::JoinHandle<Vec<Seen>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let handle = thread::spawn(move || {
        let mut seen = Vec::new();
        for (status, body) in replies {
            let (mut stream, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            let mut headers = HashMap::new();
            loop {
                let mut header = String::new();
                reader.read_line(&mut header).unwrap();
                let header = header.trim_end();
                if header.is_empty() {
                    break;
                }
                let (k, v) = header.split_once(':').unwrap();
                headers.insert(k.trim().to_lowercase(), v.trim().to_owned());
            }
            let length: usize = headers
                .get("content-length")
                .map_or(0, |v| v.parse().unwrap());
            let mut request_body = vec![0; length];
            reader.read_exact(&mut request_body).unwrap();
            seen.push(Seen {
                line: line.trim_end().to_owned(),
                headers,
                body: request_body,
            });
            if status == 0 {
                continue;
            }
            let reply = format!(
                "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(reply.as_bytes()).unwrap();
        }
        seen
    });
    (base, handle)
}

const PASSWORD: &str = "abcd-efgh-ijkl-mnop";
const TOKEN: &str = "access-token-123";

fn creds() -> Credentials {
    Credentials {
        handle: "datadeck-test.invalid".into(),
        password: PASSWORD.into(),
    }
}

fn session_reply() -> (u16, String) {
    (200, json!({"accessJwt": TOKEN, "refreshJwt": "refresh-456", "did": "did:plc:test", "handle": "datadeck-test.invalid"}).to_string())
}

#[test]
fn client_logs_in_uploads_the_image_and_creates_the_record() {
    let (base, server) = stub(vec![
        session_reply(),
        (200, json!({"blob": {"$type": "blob", "ref": {"$link": "bafkimg"}, "mimeType": "image/png", "size": 4}}).to_string()),
        (200, json!({"uri": "at://did:plc:test/app.bsky.feed.post/3abc", "cid": "bafyrec"}).to_string()),
    ]);
    let draft = PostDraft {
        text: "Penguins https://a.test/p".into(),
        image: Some(PreparedImage {
            bytes: b"\x89PNG".to_vec(),
            mime: "image/png",
            width: 192,
            height: 128,
        }),
        alt: "Palmer penguins".into(),
    };
    let posted = post_to(&base, &creds(), &draft, NOW).unwrap();
    assert_eq!(posted.uri, "at://did:plc:test/app.bsky.feed.post/3abc");
    assert_eq!(
        posted.url,
        "https://bsky.app/profile/datadeck-test.invalid/post/3abc"
    );

    let seen = server.join().unwrap();
    assert_eq!(seen.len(), 3);
    assert_eq!(
        seen[0].line,
        "POST /xrpc/com.atproto.server.createSession HTTP/1.1"
    );
    assert!(!seen[0].headers.contains_key("authorization"));
    let login: Value = serde_json::from_slice(&seen[0].body).unwrap();
    assert_eq!(
        login,
        json!({"identifier": "datadeck-test.invalid", "password": PASSWORD})
    );

    assert_eq!(
        seen[1].line,
        "POST /xrpc/com.atproto.repo.uploadBlob HTTP/1.1"
    );
    assert_eq!(seen[1].headers["content-type"], "image/png");
    assert_eq!(seen[1].headers["authorization"], format!("Bearer {TOKEN}"));
    assert_eq!(seen[1].body, b"\x89PNG");

    assert_eq!(
        seen[2].line,
        "POST /xrpc/com.atproto.repo.createRecord HTTP/1.1"
    );
    assert_eq!(seen[2].headers["authorization"], format!("Bearer {TOKEN}"));
    assert_eq!(seen[2].headers["content-type"], "application/json");
    let create: Value = serde_json::from_slice(&seen[2].body).unwrap();
    assert_eq!(create["repo"], "did:plc:test");
    assert_eq!(create["collection"], "app.bsky.feed.post");
    assert_eq!(create["record"]["text"], "Penguins https://a.test/p");
    assert_eq!(
        create["record"]["embed"]["images"][0]["image"]["ref"]["$link"],
        "bafkimg"
    );
    assert_eq!(
        create["record"]["embed"]["images"][0]["alt"],
        "Palmer penguins"
    );
    assert_eq!(create["record"]["facets"][0]["index"]["byteStart"], 9);
}

#[test]
fn a_refused_login_says_why_without_the_password() {
    // A misbehaving service that echoes the password back.
    let (base, server) = stub(vec![(
        401,
        json!({"error": "AuthenticationRequired", "message": format!("Invalid identifier or password {PASSWORD}")}).to_string(),
    )]);
    let draft = PostDraft {
        text: "Hi".into(),
        image: None,
        alt: String::new(),
    };
    let error = post_to(&base, &creds(), &draft, NOW).unwrap_err();
    server.join().unwrap();
    let message = error.to_string();
    assert!(message.contains("login"), "{message}");
    assert!(message.contains("HTTP 401"), "{message}");
    assert!(message.contains("AuthenticationRequired"), "{message}");
    assert!(!message.contains(PASSWORD), "{message}");
}

#[test]
fn a_refused_post_hides_the_token() {
    let (base, server) = stub(vec![
        session_reply(),
        (
            400,
            json!({"error": "InvalidRequest", "message": format!("bad token {TOKEN}")}).to_string(),
        ),
    ]);
    let draft = PostDraft {
        text: "Hi".into(),
        image: None,
        alt: String::new(),
    };
    let message = post_to(&base, &creds(), &draft, NOW)
        .unwrap_err()
        .to_string();
    server.join().unwrap();
    assert!(message.contains("refused the post"), "{message}");
    assert!(!message.contains(TOKEN), "{message}");
}

#[test]
fn nothing_is_sent_for_text_over_the_limit_or_to_plain_http_elsewhere() {
    let long = PostDraft {
        text: "a".repeat(301),
        image: None,
        alt: String::new(),
    };
    // No server: a request would fail with a network error, not TooLong.
    assert_eq!(
        post_to("http://127.0.0.1:9", &creds(), &long, NOW),
        Err(PostError::TooLong(301))
    );
    let short = PostDraft {
        text: "Hi".into(),
        image: None,
        alt: String::new(),
    };
    assert!(matches!(
        post_to("http://bsky.social", &creds(), &short, NOW),
        Err(PostError::Service(_))
    ));
}

// ---------- accounts ----------

#[derive(Default)]
struct MemoryStore(RefCell<HashMap<String, String>>);

impl Store for MemoryStore {
    fn has(&self, account: &str) -> Result<bool, String> {
        Ok(self.0.borrow().contains_key(account))
    }
    fn get(&self, account: &str) -> Result<Option<String>, String> {
        Ok(self.0.borrow().get(account).cloned())
    }
    fn set(&self, account: &str, password: &str) -> Result<(), String> {
        self.0.borrow_mut().insert(account.into(), password.into());
        Ok(())
    }
    fn delete(&self, account: &str) -> Result<(), String> {
        self.0.borrow_mut().remove(account);
        Ok(())
    }
}

#[test]
fn environment_pair_overrides_the_saved_account() {
    let store = MemoryStore::default();
    store.set("saved.bsky.social", "saved-pw").unwrap();
    let env = EnvAccount {
        handle: Some("@Env.Test".into()),
        password: Some("env-pw".into()),
    };
    let (creds, source) =
        account::credentials_with(&env, Some("saved.bsky.social".into()), &store).unwrap();
    assert_eq!(
        (creds.handle.as_str(), creds.password.as_str(), source),
        ("env.test", "env-pw", Source::Environment)
    );
    // Only one of the two set: the saved account is used.
    let half = EnvAccount {
        handle: Some("env.test".into()),
        password: None,
    };
    let (creds, source) =
        account::credentials_with(&half, Some("saved.bsky.social".into()), &store).unwrap();
    assert_eq!(
        (creds.handle.as_str(), source),
        ("saved.bsky.social", Source::Keychain)
    );
}

#[test]
fn status_reports_the_handle_and_whether_a_password_is_stored() {
    let store = MemoryStore::default();
    let none = EnvAccount::default();
    assert_eq!(account::status_with(&none, None, &store).unwrap(), None);
    let account = account::status_with(&none, Some("a.bsky.social\n".into()), &store)
        .unwrap()
        .unwrap();
    assert_eq!(
        (account.handle.as_str(), account.has_password),
        ("a.bsky.social", false)
    );
    assert!(account::credentials_with(&none, Some("a.bsky.social".into()), &store).is_err());
}

#[test]
fn saving_checks_the_handle_and_replaces_the_previous_password() {
    let store = MemoryStore::default();
    let saved = RefCell::new(String::new());
    let save_handle = |h: &str| {
        *saved.borrow_mut() = h.to_owned();
        Ok(())
    };
    assert!(account::save_with("not a handle", "pw", None, &store, &save_handle).is_err());
    assert!(account::save_with("a.bsky.social", " ", None, &store, &save_handle).is_err());
    assert_eq!(
        account::save_with("@Old.bsky.social", "pw1", None, &store, &save_handle).unwrap(),
        "old.bsky.social"
    );
    account::save_with(
        "new.bsky.social",
        "pw2",
        Some("old.bsky.social".into()),
        &store,
        &save_handle,
    )
    .unwrap();
    assert_eq!(*saved.borrow(), "new.bsky.social");
    assert_eq!(
        store.get("new.bsky.social").unwrap().as_deref(),
        Some("pw2")
    );
    assert_eq!(store.get("old.bsky.social").unwrap(), None);
}

// ---------- posts.jsonl ----------

#[test]
fn post_records_append_and_read_back() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sub/posts.jsonl");
    let first = record::PostRecord {
        item: "found:42".into(),
        channel: "bluesky".into(),
        url: "https://bsky.app/profile/a.test/post/1".into(),
        time: NOW.into(),
        handle: "a.test".into(),
        status: record::Status::Posted,
    };
    record::append(&path, &first).unwrap();
    std::fs::OpenOptions::new()
        .append(true)
        .open(&path)
        .unwrap()
        .write_all(b"not json\n")
        .unwrap();
    record::append(
        &path,
        &record::PostRecord {
            item: "story:x".into(),
            ..first.clone()
        },
    )
    .unwrap();
    let all = record::read(&path);
    assert_eq!(all.len(), 2);
    assert_eq!(record::for_item(&all, "found:42"), vec![&first]);
    assert!(record::read(&dir.path().join("missing.jsonl")).is_empty());
}

// ---------- command line ----------

fn args(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| (*w).to_owned()).collect()
}

#[test]
fn parses_the_account_and_post_commands() {
    use cli::{Command, parse};
    assert_eq!(
        parse(&args(&[
            "account",
            "bluesky",
            "set",
            "--handle",
            "a.test",
            "--password-env",
            "PW"
        ]))
        .unwrap(),
        Command::Set {
            handle: "a.test".into(),
            password_env: "PW".into()
        }
    );
    assert_eq!(
        parse(&args(&["account", "bluesky", "status"])).unwrap(),
        Command::Status
    );
    assert_eq!(
        parse(&args(&["account", "bluesky", "remove"])).unwrap(),
        Command::Remove
    );
    assert_eq!(
        parse(&args(&[
            "post", "bluesky", "--text", "Hi there", "--image", "a b.png", "--alt", "A"
        ]))
        .unwrap(),
        Command::Post {
            text: "Hi there".into(),
            image: Some("a b.png".into()),
            alt: "A".into(),
            send: false
        }
    );
    assert!(matches!(
        parse(&args(&["post", "bluesky", "--send", "--text", "Hi"])).unwrap(),
        Command::Post { send: true, .. }
    ));
}

#[test]
fn rejects_bad_command_lines() {
    use cli::parse;
    for bad in [
        &["account", "bluesky", "set", "--handle", "a.test"][..],
        &[
            "account",
            "bluesky",
            "set",
            "--handle",
            "a.test",
            "--password",
            "secret",
        ],
        &["account", "bluesky", "set", "--handle"],
        &["post", "bluesky"],
        &["post", "bluesky", "--text", "Hi", "--image", "a.png"],
        &["post", "bluesky", "--text", "Hi", "--alt", "A"],
        &["post", "bluesky", "--text", "Hi", "--text", "Again"],
        &["post", "x", "--text", "Hi"],
        &["account", "mastodon", "status"],
    ] {
        assert!(parse(&args(bad)).is_err(), "{bad:?}");
    }
    // The refusal never repeats a password given on the command line.
    let error = parse(&args(&[
        "account",
        "bluesky",
        "set",
        "--handle",
        "a.test",
        "--password",
        "secret",
    ]))
    .unwrap_err();
    assert!(!error.contains("secret"));
}

#[test]
fn an_upload_reply_without_a_blob_stops_before_the_post() {
    let (base, server) = stub(vec![
        session_reply(),
        (200, json!({"ok": true}).to_string()),
    ]);
    let draft = PostDraft {
        text: "Hi".into(),
        image: Some(PreparedImage {
            bytes: b"x".to_vec(),
            mime: "image/png",
            width: 2,
            height: 1,
        }),
        alt: "A".into(),
    };
    let message = post_to(&base, &creds(), &draft, NOW)
        .unwrap_err()
        .to_string();
    assert_eq!(server.join().unwrap().len(), 2);
    assert!(message.contains("no blob"), "{message}");
}

fn hi() -> PostDraft {
    PostDraft {
        text: "Hi".into(),
        image: None,
        alt: String::new(),
    }
}

#[test]
fn posts_to_the_pds_named_in_the_session_did_doc() {
    let (pds, pds_server) = stub(vec![(
        200,
        json!({"uri": "at://did:plc:test/app.bsky.feed.post/3pds", "cid": "c"}).to_string(),
    )]);
    let did_doc = json!({
        "id": "did:plc:test",
        "service": [
            {"id": "#other", "type": "Other", "serviceEndpoint": "https://wrong.invalid"},
            {"id": "#atproto_pds", "type": "AtprotoPersonalDataServer", "serviceEndpoint": format!("{pds}/")}
        ]
    });
    let (entryway, login_server) = stub(vec![(
        200,
        json!({"accessJwt": TOKEN, "did": "did:plc:test", "handle": "datadeck-test.invalid", "didDoc": did_doc}).to_string(),
    )]);
    let posted = post_to(&entryway, &creds(), &hi(), NOW).unwrap();
    assert!(posted.url.ends_with("/post/3pds"));
    let login = login_server.join().unwrap();
    assert_eq!(login.len(), 1);
    assert!(login[0].line.contains("createSession"));
    let repo = pds_server.join().unwrap();
    assert!(repo[0].line.contains("createRecord"));
    assert_eq!(repo[0].headers["authorization"], format!("Bearer {TOKEN}"));
}

#[test]
fn a_pinned_service_ignores_the_did_doc() {
    let did_doc = json!({"service": [{"id": "#atproto_pds", "type": "AtprotoPersonalDataServer", "serviceEndpoint": "https://elsewhere.invalid"}]});
    let (base, server) = stub(vec![
        (
            200,
            json!({"accessJwt": TOKEN, "did": "did:plc:test", "didDoc": did_doc}).to_string(),
        ),
        (
            200,
            json!({"uri": "at://did:plc:test/app.bsky.feed.post/3x"}).to_string(),
        ),
    ]);
    post_with(&base, Repo::Pinned, &creds(), &hi(), NOW).unwrap();
    assert_eq!(server.join().unwrap().len(), 2);
}

#[test]
fn reads_the_pds_from_a_did_doc() {
    let doc = |id: &str, kind: &str, endpoint: &str| json!({"service": [{"id": id, "type": kind, "serviceEndpoint": endpoint}]});
    let did = "did:plc:abc";
    assert_eq!(
        pds_from_did_doc(
            &doc(
                "#atproto_pds",
                "AtprotoPersonalDataServer",
                "https://pds.example/"
            ),
            did
        ),
        Some("https://pds.example".into())
    );
    assert_eq!(
        pds_from_did_doc(
            &doc(
                "did:plc:abc#atproto_pds",
                "AtprotoPersonalDataServer",
                "https://p.example"
            ),
            did
        ),
        Some("https://p.example".into())
    );
    // Wrong type, plain http elsewhere, not a URL, or no document: not used.
    assert_eq!(
        pds_from_did_doc(&doc("#atproto_pds", "Other", "https://p.example"), did),
        None
    );
    assert_eq!(
        pds_from_did_doc(
            &doc(
                "#atproto_pds",
                "AtprotoPersonalDataServer",
                "http://p.example"
            ),
            did
        ),
        None
    );
    assert_eq!(
        pds_from_did_doc(
            &doc("#atproto_pds", "AtprotoPersonalDataServer", "nonsense"),
            did
        ),
        None
    );
    assert_eq!(pds_from_did_doc(&Value::Null, did), None);
}

#[test]
fn a_failure_after_the_post_was_sent_may_have_posted() {
    for reply in [
        (502, json!({"error": "BadGateway"}).to_string()),
        (200, "not json".to_owned()),
        (
            200,
            json!({"uri": "at://did:plc:test/app.bsky.feed.like/1"}).to_string(),
        ),
        (0, String::new()),
    ] {
        let (base, server) = stub(vec![session_reply(), reply.clone()]);
        let error = post_to(&base, &creds(), &hi(), NOW).unwrap_err();
        server.join().unwrap();
        assert!(error.may_have_posted(), "{reply:?}: {error:?}");
        let message = error.to_string();
        assert!(message.contains("may have been published"), "{message}");
        assert!(!message.contains(TOKEN));
    }
    // A plain refusal of the post (4xx) is not ambiguous.
    let (base, server) = stub(vec![
        session_reply(),
        (400, json!({"error": "InvalidRequest"}).to_string()),
    ]);
    let error = post_to(&base, &creds(), &hi(), NOW).unwrap_err();
    server.join().unwrap();
    assert!(!error.may_have_posted());
    // So is a failure before the post: a refused login.
    let (base, server) = stub(vec![(
        401,
        json!({"error": "AuthenticationRequired"}).to_string(),
    )]);
    let error = post_to(&base, &creds(), &hi(), NOW).unwrap_err();
    server.join().unwrap();
    assert!(!error.may_have_posted());
    assert!(error.to_string().contains(SERVICE_ENV));
}

#[test]
fn unknown_outcomes_block_until_cleared_and_old_lines_still_read() {
    use record::{PostRecord, Status, blocking};
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("posts.jsonl");
    // A line from before the status field: a plain post.
    std::fs::write(
        &path,
        "{\"item\":\"story:a\",\"channel\":\"bluesky\",\"url\":\"u\",\"time\":\"t\",\"handle\":\"h\"}\n",
    )
    .unwrap();
    let line = |status| PostRecord {
        item: "story:a".into(),
        channel: "bluesky".into(),
        url: String::new(),
        time: NOW.into(),
        handle: "post tool".into(),
        status,
    };
    record::append(&path, &line(Status::MayHavePosted)).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("\"status\":\"may-have-posted\""), "{text}");
    let all = record::read(&path);
    assert_eq!(all[0].status, Status::Posted);
    assert!(blocking(&all, "story:a", "bluesky").is_some());
    assert!(blocking(&all, "story:a", "discord").is_none());
    assert!(blocking(&all, "story:b", "bluesky").is_none());
    record::append(&path, &line(Status::Cleared)).unwrap();
    assert!(blocking(&record::read(&path), "story:a", "bluesky").is_none());
    record::append(&path, &line(Status::PostedUnrecorded)).unwrap();
    // A plain post after it does not hide it either.
    record::append(&path, &line(Status::Posted)).unwrap();
    assert_eq!(
        blocking(&record::read(&path), "story:a", "bluesky").map(|r| r.status),
        Some(Status::PostedUnrecorded)
    );
}

#[test]
fn a_closing_parenthesis_stays_only_when_the_link_opened_one() {
    let text = "See https://en.wikipedia.org/wiki/Bridge_(game) and (https://a.test/x).";
    let uris: Vec<String> = link_facets(text)
        .iter()
        .map(|f| f["features"][0]["uri"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(
        uris,
        [
            "https://en.wikipedia.org/wiki/Bridge_(game)",
            "https://a.test/x"
        ]
    );
}
