# Deck build plan

Build the Deck shell from [DESIGN.md](../../DESIGN.md) ("The Deck") in the real app. Target look and layout: [chosen.html](../mockups/chosen.html), screenshots `docs/mockups/shots/chosen-{1..5}.png` (1 List, 2 Wall, 3 Triage, 4 search, 5 Post). Branch `deck-build`. Tasks are in Beads under the epic named in this file's commit; this file is the shared technical reference for the people and agents doing them.

## Goal and done-check

The app opens on the Deck: List (Mine from Factory files plus Found from the inbox), Wall, Triage, one search box with paste-to-capture, and a Post panel that loads copy from `PROMOTION.md`. The viewer stays reachable. Done when `cargo test --locked` and `cargo build --release --locked` pass, real screenshots of each view sit beside the mockups in `docs/mockups/shots/app-*.png`, and the work is on `main` with Beads up to date.

## Constraints (decided with Rufus, 2026-11-28)

- **Nothing is sent and nothing is written to Factory.** Post offers Copy text, Copy image, Open story and Open X compose (an intent URL in the browser). No API posting, no writing `approve:` or `posted:`.
- Factory is read-only. Default path `~/src/datasets/factory`; override with env `DATADECK_FACTORY_DIR` or preference `factory-dir`. A missing directory gives an empty Mine with a hint naming the path.
- No new database. No dark mode. No release, signing or publishing.
- Every package leaves `cargo test --locked` green and the app runnable, and is committed on `deck-build`.

## Capture is a primary feature (Rufus, 2026-11-28)

Rufus: "I just want to paste a URL and like literally just come to the app and not even have to select a text box, just hit paste and I get something working. It's also the case that I might want to be able to hit paste with a data file and it just previews it for me." The Deck must keep and improve what the current app already does (`Deck::paste_data` in `src/main.rs`, `capture_bookmark` and `open_location` in `src/library_navigation.rs`, link drop in `src/web_links.rs`):

- **⌘V anywhere on the Deck, no field focused.** Bind paste under the `DeckShell` context to the existing `PasteData` path. Dropping a link on the window does the same.
- **A web link** is captured: a new Found card appears at the top at once, selected, marked as capturing while title, thumbnail and data files are fetched in the background (existing enrichment). The user stays on the Deck. The right column shows the capture with its note field focused so they can type or dictate straight away; pasting again captures the next link.
- **A link to a data file** (existing `web_links::looks_like_table`) is both saved to Found and opened in the viewer as a preview. Back returns to the Deck.
- **Copied cells or delimited text** open in the viewer as now (`capture::clipboard_table`).
- **The Wall with the Found filter is the pinboard**: captures only, thumbnails first. Capture works from every view.
- Later, not in this build: a "to process" state on Found items so Found can act as an inbox of datasets to work on.

## Architecture

Keep `struct Deck` in `src/main.rs` as the window root. Add the shell as a child entity, the way `LibraryView` is mounted today.

**New files**

- `src/factory.rs`, `src/factory/{promotion,rollup,tests}.rs`: no gpui, pure functions.
- `src/deck_view.rs`: `pub struct DeckView`, events, actions, `bind_keys`.
- `src/deck_view/{state,style,topbar,list,wall,triage,post}.rs`. `state.rs` is gpui-free.
- `tests/fixtures/factory/`: trimmed `publications.csv`, `inventory/datasets-repos.csv`, `inventory/stories.csv`, two `releases/<slug>/PROMOTION.md`, one small `promo/*.png`.
- `tests/fixtures/config/datadeck/inbox/`: a few capture Markdown files with thumbnails.

**Data model (`factory.rs`)**

```rust
pub enum MineKind { Story, Dataset }
pub enum Stage { Draft, Review, Live }
pub enum MineGroup { CopyReadyUnposted, Stuck, Broken404, Datasets, Fine }
pub struct MineItem { kind, slug, title, short, desc, stage: Option<Stage>, group, reason: String,
  live_at: Option<String>, url: Option<String>, updated: Option<NaiveDate>,
  promotion: Option<Promotion>, chart: Option<PathBuf>, broken: bool }
pub struct Promotion { path, title, url, image: Option<PathBuf>, alt, channels: Vec<ChannelCopy> }
pub struct ChannelCopy { id: Channel, body: String, approve: Option<String>, posted: Option<String> }
pub enum Channel { X, Bluesky, Discord, Reddit, Hn, Linkedin }
pub struct Tally { stories, live, copy_ready, posted, review, repos, broken, found }
pub struct Factory { items: Vec<MineItem>, warnings: Vec<String>, missing: bool }

pub fn factory_dir() -> PathBuf            // DATADECK_FACTORY_DIR > preference "factory-dir" > ~/src/datasets/factory
pub fn load(dir: &Path, today: NaiveDate) -> Factory            // IO only, never errors
pub fn roll_up(pubs: &[PubRow], repos: &[RepoRow], promos: HashMap<String, Promotion>, today) -> Vec<MineItem>
pub fn parse_promotion(text: &str, dir: &Path) -> Result<Promotion, String>
pub fn x_length(text: &str) -> usize       // each URL counts 23
pub fn x_intent_url(text: &str) -> String  // https://x.com/intent/post?text=…
pub fn age_label(from: NaiveDate, today: NaiveDate) -> String   // 13d, 7w
```

**Roll-up rules (checked against the real files)**

- `publications.csv` columns: `kind,slug,title,source_path,venue,url,status,updated`. Most rows are `kind=post`; keep only `story` and `dataset`, ignore `post` and `index`.
- A slug has several venue rows (site, datahub, flowershow-drafts, artifact, datahub-blog). Emit one item per `(kind, slug)`: stage is the highest status, title comes from the newest `updated` row, `live_at` prefers datahub-blog, then datahub, then site.
- `CopyReadyUnposted`: live, has a `PROMOTION.md`, fewer channels posted than exist.
- `Stuck`: not live and older than 28 days, or venues disagree (live on site, draft on DataHub). `reason` says which.
- `Broken404`: `datahub_status == "http-404"` in `inventory/datasets-repos.csv` (columns `name,class,description,pushed_at,archived,has_datapackage,datahub_url,datahub_status`).
- `Datasets`: remaining non-archived repos by `pushed_at` descending; the List shows the first 8 unless "show all" or a search is active.
- `Fine`: everything else, shown only in search.
- Fields contain quoted commas: use the `csv` crate with `flexible(true)`.
- `short` is the humanised slug (the mockup's short titles were hand-written). There is no tasks column for now. Counts come from the files, not the mockup.

**PROMOTION.md**

- YAML frontmatter `title`, `url`, `image`, `alt`, then `## x`, `## bluesky`, … sections. Sections include non-channels ("Newsletter excerpt", "Observation record"): whitelist the six channel ids.
- A channel body is the text before `approve:`. Drop `<!-- -->` comments and Reddit's `subreddit:` and `title:` lines. Expand `{link}` to `url`.
- The posted denominator is the number of whitelisted sections present.
- One story's image is an SVG with no `promo/` directory: treat it as chartless.

**View state (`deck_view/state.rs`)**

```rust
pub enum ViewMode { List, Wall, Triage }
pub enum ItemId { Mine(MineKind, String), Found(i64) }
pub struct DeckState { mode, query: String, selected: Option<ItemId>, post: Option<PostState>,
  show_all: HashSet<MineGroup>, triage_skipped: Vec<ItemId> }
pub struct PostState { item: ItemId, channel: Channel, checked: Vec<Channel> }
pub enum MineRow { Header(MineGroup, usize), Item(usize) }
pub fn parse_query(q: &str) -> Query          // words + mine:/found:/is:review/is:unposted
pub fn mine_rows(items, &Query, &show_all) -> Vec<MineRow>
pub fn found_hits(found: &[FoundItem], &Query) -> Vec<usize>
impl DeckState { fn move_selection(&mut self, delta: isize, rows, found); fn triage_queue(&self, items) -> Vec<usize> }
```

`DeckView` holds `DeckState`, `Factory`, `Vec<FoundItem>` (bookmark, thumbnail, host), a search input entity, scroll handles and a focus handle. It emits `DeckEvent::{OpenData(String), OpenFound(i64), Capture(..), OpenFile}`.

**Integration with `Deck`**

- Add `deck: Entity<DeckView>` and `deck_open: bool`. In `render`, test `deck_open` first and return the deck as the whole window content. `DeckView` draws its own 56 px bar with the drag region and the traffic-light inset.
- Starting with no argument opens the Deck. `--library` keeps today's behaviour.
- `DeckEvent::Capture` calls the existing capture path. `OpenFound(id)` shows that capture's notes in the existing Library view. `OpenData` calls the existing open-location path.
- The old "Saved" toolbar button returns to the Deck.
- Reused unchanged: `Library`, capture, enrichment, the notes editor, the whole viewer, `UrlInput`, preferences. Add one `LibraryEvent::Changed` so `DeckView` re-reads Found.

## Work packages

Order: 1, then 2, then 3. After 3: 4, 5 and 6 touch separate files. 9 follows 4. 7 follows 6. 8 is last.

1. **Factory model, parsers, roll-up.** `src/factory*`, fixtures, `mod factory;`. Unit tests: grouping, one item per slug, tally, missing directory, promotion sections, `{link}`, `x_length`, intent encoding, `age_label`.
2. **Shell skeleton, fonts, tokens.** Bundle `assets/fonts/IBMPlexSans-{Regular,Medium,SemiBold}.ttf` (already downloaded from the IBM/plex repository, OFL) via `add_fonts`. `deck_view.rs`, `state.rs`, `style.rs`, `topbar.rs`, stubs for the four views, `main.rs`. App opens on the Deck with the real tally; ⌘V anywhere and link drop keep working through the existing paste path (see Capture above); ⌘1/⌘2/⌘3 switch placeholder views; last view persisted; Open file works; `--library` unchanged. Register every action, key binding, CLI flag and env var here so later packages edit only their own file.
3. **List view.** `deck_view/list.rs`. Mine rows 34 px with a 2 px selection child; group headers are list rows of the same height; Found rows fixed height with a 96×64 thumbnail. Tests for `mine_rows` and `move_selection`. Enter opens a story URL, a Found data file or notes. Empty-Mine hint names the path.
4. **Search and capture.** `state.rs`, `topbar.rs`, `source.rs`. Tests for `parse_query` and hits. ⌘K focuses; pasting a URL captures.
5. **Wall.** `deck_view/wall.rs`. Uniform cells for items with a chart. Test for `wall_items`.
6. **Post panel.** `deck_view/post.rs`. `P` opens, Esc closes. Chart, caption per channel (read-only text), X character count, channel checklist (display only), Copy text, Copy image, Open story, Open X compose. No file writes.
7. **Triage.** `deck_view/triage.rs`. One waiting item at a time; Post uses the panel's actions; Queue and Skip advance in memory only. Test for `triage_queue`.
9. **Capture on the Deck.** `deck_view/capture.rs` (new), `deck_view.rs`, `library_navigation.rs`. Paste or drop a link: the card appears at the top of Found, selected, with a capturing state; the right column shows the capture's detail and a focused note field (reuse `NotesEditor` and the Library's save path); a data-file link also opens the viewer preview. Wall gets the All / Mine / Found filter. Test the pure parts (what a pasted text becomes: capture, data preview or table).
8. **Screenshots and docs.** `scripts/shoot-app.sh`, `docs/mockups/shots/app-*.png`, README, DESIGN.md, changelog.

Style constants (`deck_view/style.rs`): `INK 0x141414`, `MID 0x5c5c58`, `DIM 0x9a9a94`, `RULE 0xe7e6e1`, `WASH 0xf6f5f1`, `ACC 0xea580c`, `ACC_FILL 0xfb923c`, `ACC_WASH 0xfff7ed`, sans "IBM Plex Sans", mono "IBM Plex Mono".

## GPUI 0.2.2 notes (read from the crate source, not compiled)

- Lists: `uniform_list(id, count, |range, window, cx| Vec<R>)`; follow `library_view/catalog.rs`. All rows one height.
- Wall: `.grid().grid_cols(n)` inside `overflow_y_scroll()` is fine under about 100 cells.
- Images: `img(PathBuf)` with `.object_fit(ObjectFit::Cover|Contain)`. There is no object-position, so pre-crop thumbnails. Promo PNGs are 1200×912: make row and wall thumbnails off the main thread with the `image` crate; reuse `library/preview.rs::thumbnail`.
- Clipboard: `cx.write_to_clipboard(ClipboardItem::new_string(..))`; images with `ClipboardItem::new_image(&Image::from_bytes(ImageFormat::Png, bytes))`.
- Opening: `cx.open_url(&str)`, `cx.open_with_system(&Path)`.
- Keys: bind under a `DeckShell` key context so they override global bindings only inside the Deck: `secondary-k`, `secondary-1/2/3`, `p`, `j`/`k`, arrows, `enter`, `escape`.
- Fonts: `cx.text_system().add_fonts(..)` as in `main.rs`.
- Tests: no gpui test support in this crate; keep logic in `factory` and `state.rs` and test it with plain `#[test]`.

## Screenshots of the real app

Flags (added in package 2): `--view list|wall|triage`, `--query TEXT`, `--select SLUG`, `--post`, `--window-size 1280x800`, `--print-window-id`. Env: `DATADECK_FACTORY_DIR`, `DATADECK_TODAY=2026-11-28` for stable ages, and the existing `XDG_CONFIG_HOME` pointed at a copy of `tests/fixtures/config`. `scripts/shoot-app.sh` launches the debug binary per scene, reads the window id, waits for thumbnails, runs `screencapture -x -o -l "$id"`, then quits the app. The terminal needs Screen Recording permission and the window must be on screen; if that is not available the script says so and the step is reported as blocked rather than faked.
