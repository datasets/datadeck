# Bluesky posting: plan and record

Branch `bluesky-post`, 29 November 2026. How it works for readers: [README, Posting](../../README.md#posting).

## Goal

Post from the Deck without breaking the Factory's posting rules. Captures and Mine items without a `PROMOTION.md` post to Bluesky from the app. Factory stories post only through the owner's governed post tool. Nothing is sent without a confirm step.

## What was built

- **Parser alignment.** `src/factory/promotion.rs` reads `PROMOTION.md` the way `tools/post/lib.mjs` does: fenced copy, older unfenced copy, `{link}` with the channel's `utm_*` tags, Hacker News as its title. Tests compare every channel with dry-run reports captured from the tool (`tests/fixtures/promotion/`). One known difference: a file with no frontmatter is reported as unreadable, where the tool carries on with no link (and then fails its own checks).
- **Bluesky client** (`src/bluesky.rs`): pure builders for the `app.bsky.feed.post` record (link facets with UTF-8 byte offsets, `app.bsky.embed.images` with alt text and aspect ratio, the 300-grapheme limit, images re-encoded under 1,000,000 bytes) and a `ureq` client: `createSession`, optional `uploadBlob`, `createRecord`. Errors never include the password or tokens. The client is tested against a local TCP stub.
- **Account.** Handle in the `bluesky-handle` preference, app password in the macOS Keychain (service `org.datadeck.bluesky`, account = handle). `DATADECK_BLUESKY_HANDLE` plus `DATADECK_BLUESKY_APP_PASSWORD` override it. CLI: `datadeck account bluesky set|status|remove`, `datadeck post bluesky` (dry run unless `--send`). Accounts sheet in the app with a masked password field.
- **Post panel and confirm step.** "Post to Bluesky…" opens "Post as @handle?" with the final text, count, image and alt text. Only "Post now" sends. Then "Posted · Open post ↗" or a failure and "Try again". A repeat post asks once more first.
- **Record of posts.** `posts.jsonl` in the app's config directory; a capture also gets `posted:` entries in its frontmatter.
- **Post tool for Factory stories** (`src/post_tool.rs`, `src/deck_view/tool.rs`): "Check with post tool" runs the dry run (`--json`) and shows checks, pack hash and the posting rule. When every gate clears, "Post via post tool…" confirms, then runs the tool with `--post` under `dotenvx`. The tool writes `posted:`; the app reads Factory again and never writes `PROMOTION.md`.

## Deliberately not tested live

- No real Bluesky post, session, blob upload or record was made. The request sequence, headers and bodies are checked against a local stub.
- The post tool was never run with `--post`. Its dry run was run with `--offline` on copies of real `PROMOTION.md` files to capture the test fixtures.
- The Keychain was used only with the fake handle `datadeck-test.invalid` and a dummy value, then removed. Reading a stored password back happens only when posting, so that path ran only in unit tests with an in-memory store.

## Manual test steps for the owner (first real post)

1. Build: `cargo build --release --locked`.
2. Save your account without showing the password: `dotenvx run --quiet --strict -f ~/src/rufuspollock/secrets/.env -- ./target/release/datadeck account bluesky set --handle <handle> --password-env BLUESKY_RUFUSPOLLOCK_APP_PASSWORD`. Check with `./target/release/datadeck account bluesky status`.
3. Dry run from the command line and read the record: `./target/release/datadeck post bluesky --text "Test from DataDeck, please ignore https://datahub.io"`.
4. Open the app, select a harmless capture, press P, pick the Bluesky tab and click "Post to Bluesky…". Read the confirm step: handle, text, count, image and alt text.
5. Click "Post now". Open the post with "Open post ↗" and check the link facet, image and alt text on bsky.app. Delete the test post on Bluesky if you like.
6. Check the record: the capture's Markdown file has a `posted:` entry, and `~/Library/Application Support/DataDeck/posts.jsonl` has one line. The panel now shows "posted <date>" and asks again before a second post.
7. Factory: select a story, press P, pick Bluesky, click "Check with post tool". Expect the reasons it will not post until there is an `approve:` hash or a passing fact check. Post via the tool only when you mean to.
