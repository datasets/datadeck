//! Posting to Bluesky over the AT Protocol, for captures and Mine items that have no
//! `PROMOTION.md` (Factory stories go through the owner's post tool instead).
//!
//! The record builders are pure and tested without a network. [`post`] is a thin
//! client: `com.atproto.server.createSession` with the handle and app password, an
//! optional `com.atproto.repo.uploadBlob` for the image, then
//! `com.atproto.repo.createRecord` with an `app.bsky.feed.post` record. Nothing here
//! logs, prints or returns the password or the session tokens.

pub mod account;
pub mod cli;
pub mod record;
#[cfg(test)]
mod tests;

use serde_json::{Value, json};
use std::fmt;
use std::io::Cursor;
use std::time::Duration;
use unicode_segmentation::UnicodeSegmentation;

pub const DEFAULT_SERVICE: &str = "https://bsky.social";
/// Points the client at another service (a local stub in tests).
pub const SERVICE_ENV: &str = "DATADECK_BLUESKY_SERVICE";
/// `app.bsky.feed.post` text: at most 300 graphemes (and 3000 bytes).
pub const MAX_GRAPHEMES: usize = 300;
const MAX_TEXT_BYTES: usize = 3000;
/// Bluesky's posting guide limits each image to 1,000,000 bytes. The current
/// `app.bsky.embed.images` lexicon allows 2 MB; the smaller limit is safe for both.
pub const MAX_IMAGE_BYTES: usize = 1_000_000;
/// Re-encoded images are at most this many pixels on the longer side.
const MAX_SIDE: u32 = 2000;
/// A capture thumbnail smaller than this is not worth attaching.
pub const MIN_IMAGE: (u32, u32) = (160, 90);
const TIMEOUT: Duration = Duration::from_secs(45);

/// A handle and app password. `Debug` never shows the password.
#[derive(Clone, PartialEq, Eq)]
pub struct Credentials {
    pub handle: String,
    pub password: String,
}

impl fmt::Debug for Credentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Credentials")
            .field("handle", &self.handle)
            .field("password", &"[hidden]")
            .finish()
    }
}

/// A handle as people type it: no `@`, no spaces, lower case.
pub fn normalize_handle(handle: &str) -> String {
    handle.trim().trim_start_matches('@').trim().to_lowercase()
}

/// An image ready to upload: at most [`MAX_IMAGE_BYTES`], with its pixel size.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreparedImage {
    pub bytes: Vec<u8>,
    pub mime: &'static str,
    pub width: u32,
    pub height: u32,
}

/// What [`build_post`] needs to embed an uploaded image.
#[derive(Clone, Debug, PartialEq)]
pub struct ImageMeta {
    /// The `blob` object `uploadBlob` returned.
    pub blob: Value,
    pub width: u32,
    pub height: u32,
}

/// One post: text (links included), and optionally an image with alt text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PostDraft {
    pub text: String,
    pub image: Option<PreparedImage>,
    pub alt: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Posted {
    /// `at://did/app.bsky.feed.post/rkey`
    pub uri: String,
    /// `https://bsky.app/profile/<handle>/post/<rkey>`
    pub url: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PostError {
    TooLong(usize),
    /// Within 300 characters but over Bluesky's 3000-byte limit.
    TooManyBytes(usize),
    Empty,
    /// The service URL is not https (plain http is allowed only for a local stub).
    Service(String),
    Network(String),
    /// Bluesky refused a request; the step and its message.
    Refused {
        step: &'static str,
        status: u16,
        message: String,
    },
    /// The post request went out but its result is unknown (a timeout, a lost or
    /// unreadable reply, a server error, an unexpected URI): it may be on Bluesky.
    Uncertain(String),
}

impl PostError {
    /// Whether the post may have been published despite the error.
    pub fn may_have_posted(&self) -> bool {
        matches!(self, Self::Uncertain(_))
    }
}

impl fmt::Display for PostError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLong(n) => write!(
                f,
                "The post is {n} characters; Bluesky allows {MAX_GRAPHEMES}."
            ),
            Self::TooManyBytes(n) => write!(
                f,
                "The post is {n} bytes; Bluesky allows {MAX_TEXT_BYTES}. Shorten it."
            ),
            Self::Empty => write!(f, "The post has no text."),
            Self::Service(why) => write!(f, "{why}"),
            Self::Network(why) => write!(f, "Could not reach Bluesky: {why}"),
            Self::Refused {
                step,
                status,
                message,
            } if *step == "login" && (*status == 400 || *status == 401) => write!(
                f,
                "Bluesky refused the login (HTTP {status}): {message}. Check the handle and app password; an account hosted elsewhere than bsky.social logs in at its own service ({SERVICE_ENV})."
            ),
            Self::Refused {
                step,
                status,
                message,
            } => write!(f, "Bluesky refused the {step} (HTTP {status}): {message}"),
            Self::Uncertain(why) => write!(
                f,
                "The post may have been published: {why}. Check your Bluesky profile before posting again."
            ),
        }
    }
}

/// Text length as Bluesky counts it: user-perceived characters.
pub fn grapheme_len(text: &str) -> usize {
    text.graphemes(true).count()
}

pub fn validate_text(text: &str) -> Result<(), PostError> {
    if text.trim().is_empty() {
        return Err(PostError::Empty);
    }
    let n = grapheme_len(text);
    if n > MAX_GRAPHEMES {
        return Err(PostError::TooLong(n));
    }
    if text.len() > MAX_TEXT_BYTES {
        return Err(PostError::TooManyBytes(text.len()));
    }
    Ok(())
}

/// `text`, with `link` added on a new line when the text does not already hold it.
pub fn compose_text(text: &str, link: Option<&str>) -> String {
    let text = text.trim();
    match link.map(str::trim).filter(|l| !l.is_empty()) {
        Some(link) if !text.contains(link) => {
            if text.is_empty() {
                link.to_owned()
            } else {
                format!("{text}\n{link}")
            }
        }
        _ => text.to_owned(),
    }
}

/// One link facet per `http(s)://` link in `text`, with UTF-8 byte offsets
/// (`byteStart` inclusive, `byteEnd` exclusive). Trailing sentence punctuation is
/// not part of a link.
pub fn link_facets(text: &str) -> Vec<Value> {
    crate::factory::link_ranges(text)
        .into_iter()
        .map(|range| {
            json!({
                "index": { "byteStart": range.start, "byteEnd": range.end },
                "features": [{ "$type": "app.bsky.richtext.facet#link", "uri": &text[range] }],
            })
        })
        .collect()
}

/// The `app.bsky.feed.post` record: text (with `link` appended when missing), link
/// facets and, with an image, an `app.bsky.embed.images` embed carrying the alt text
/// and aspect ratio. `created_at` is an RFC 3339 time ending in `Z`.
pub fn build_post(
    text: &str,
    link: Option<&str>,
    image: Option<&ImageMeta>,
    alt: &str,
    created_at: &str,
) -> Result<Value, PostError> {
    let text = compose_text(text, link);
    validate_text(&text)?;
    let mut record = json!({
        "$type": "app.bsky.feed.post",
        "text": text,
        "createdAt": created_at,
    });
    let facets = link_facets(&text);
    if !facets.is_empty() {
        record["facets"] = Value::Array(facets);
    }
    if let Some(image) = image {
        record["embed"] = json!({
            "$type": "app.bsky.embed.images",
            "images": [{
                "alt": alt.trim(),
                "image": image.blob,
                "aspectRatio": { "width": image.width.max(1), "height": image.height.max(1) },
            }],
        });
    }
    Ok(record)
}

/// The post's page on bsky.app from the `at://` URI `createRecord` returned.
pub fn post_web_url(handle: &str, at_uri: &str) -> Option<String> {
    let rest = at_uri.strip_prefix("at://")?;
    let mut parts = rest.split('/');
    let (_repo, collection, rkey) = (parts.next()?, parts.next()?, parts.next()?);
    if collection != "app.bsky.feed.post" || rkey.is_empty() || parts.next().is_some() {
        return None;
    }
    Some(format!(
        "https://bsky.app/profile/{}/post/{rkey}",
        normalize_handle(handle)
    ))
}

/// Re-encodes an image for upload when it must: a PNG, JPEG or WebP already under
/// [`MAX_IMAGE_BYTES`] is kept as is; anything else becomes a JPEG (transparency
/// over white), scaled down until it fits.
pub fn prepare_image(bytes: &[u8]) -> Result<PreparedImage, String> {
    use image::{GenericImageView, ImageFormat};
    let format = image::guess_format(bytes).map_err(|e| e.to_string())?;
    let decoded = image::load_from_memory(bytes).map_err(|e| e.to_string())?;
    let (width, height) = decoded.dimensions();
    let kept = match format {
        ImageFormat::Png => Some("image/png"),
        ImageFormat::Jpeg => Some("image/jpeg"),
        ImageFormat::WebP => Some("image/webp"),
        _ => None,
    };
    if let Some(mime) = kept
        && bytes.len() <= MAX_IMAGE_BYTES
    {
        return Ok(PreparedImage {
            bytes: bytes.to_vec(),
            mime,
            width,
            height,
        });
    }
    let mut side = width.max(height).min(MAX_SIDE);
    loop {
        let scaled = if width.max(height) > side {
            decoded.resize(side, side, image::imageops::FilterType::Triangle)
        } else {
            decoded.clone()
        };
        let jpeg = encode_jpeg(&scaled)?;
        if jpeg.len() <= MAX_IMAGE_BYTES {
            let (width, height) = scaled.dimensions();
            return Ok(PreparedImage {
                bytes: jpeg,
                mime: "image/jpeg",
                width,
                height,
            });
        }
        if side < 200 {
            return Err("it is still over 1 MB at 200 pixels".into());
        }
        side = side * 4 / 5;
    }
}

fn encode_jpeg(image: &image::DynamicImage) -> Result<Vec<u8>, String> {
    let rgba = image.to_rgba8();
    let mut rgb = image::RgbImage::new(rgba.width(), rgba.height());
    for (out, px) in rgb.pixels_mut().zip(rgba.pixels()) {
        let [r, g, b, a] = px.0;
        let over = |c: u8| ((u16::from(c) * u16::from(a) + 255 * (255 - u16::from(a))) / 255) as u8;
        *out = image::Rgb([over(r), over(g), over(b)]);
    }
    let mut buffer = Cursor::new(Vec::new());
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buffer, 85)
        .encode_image(&rgb)
        .map_err(|e| e.to_string())?;
    Ok(buffer.into_inner())
}

/// Whether a capture's preview is large enough to attach.
pub fn worth_attaching(width: u32, height: u32) -> bool {
    width >= MIN_IMAGE.0 && height >= MIN_IMAGE.1
}

/// `DATADECK_BLUESKY_SERVICE` when set: it then pins every request to that service.
pub fn service_override() -> Option<String> {
    std::env::var(SERVICE_ENV)
        .ok()
        .map(|s| s.trim().trim_end_matches('/').to_owned())
        .filter(|s| !s.is_empty())
}

/// Plain http only for a stub on this machine, so a password never crosses a network
/// unencrypted.
fn check_service(service: &str) -> Result<(), PostError> {
    let url = url::Url::parse(service)
        .map_err(|_| PostError::Service(format!("{service} is not a valid service URL.")))?;
    let local = matches!(url.host_str(), Some("127.0.0.1" | "localhost" | "[::1]"));
    if url.scheme() == "https" || (url.scheme() == "http" && local) {
        Ok(())
    } else {
        Err(PostError::Service(format!(
            "{service} must use https (plain http only for 127.0.0.1)."
        )))
    }
}

/// The account's PDS from the `didDoc` that `createSession` may return: the
/// `service` entry with id `#atproto_pds` (or `<did>#atproto_pds`) and type
/// `AtprotoPersonalDataServer`, as `@atproto/api` reads it. `None` when absent or
/// not a usable URL (https, or http on this machine).
pub fn pds_from_did_doc(did_doc: &Value, did: &str) -> Option<String> {
    let services = did_doc.get("service")?.as_array()?;
    let full_id = format!("{did}#atproto_pds");
    let service = services.iter().find(|s| {
        s["id"]
            .as_str()
            .is_some_and(|id| id == "#atproto_pds" || id == full_id)
    })?;
    if service["type"].as_str() != Some("AtprotoPersonalDataServer") {
        return None;
    }
    let endpoint = service["serviceEndpoint"]
        .as_str()?
        .trim()
        .trim_end_matches('/');
    check_service(endpoint).ok()?;
    Some(endpoint.to_owned())
}

/// The current time as `createdAt` wants it: RFC 3339, milliseconds, `Z`.
pub fn now() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

/// Where the repo requests (`uploadBlob`, `createRecord`) go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Repo {
    /// The PDS named in the session's `didDoc`, else the login service.
    FromSession,
    /// Always the login service (`DATADECK_BLUESKY_SERVICE` is set).
    Pinned,
}

/// Posts `draft` as `creds`: to `DATADECK_BLUESKY_SERVICE` when set, else logs in at
/// `https://bsky.social` and posts to the account's own PDS.
pub fn post(creds: &Credentials, draft: &PostDraft) -> Result<Posted, PostError> {
    match service_override() {
        Some(service) => post_with(&service, Repo::Pinned, creds, draft, &now()),
        None => post_with(DEFAULT_SERVICE, Repo::FromSession, creds, draft, &now()),
    }
}

/// [`post_with`], resolving the PDS from the session.
#[cfg(test)]
pub fn post_to(
    service: &str,
    creds: &Credentials,
    draft: &PostDraft,
    created_at: &str,
) -> Result<Posted, PostError> {
    post_with(service, Repo::FromSession, creds, draft, created_at)
}

/// Session, optional blob upload, then the record. Every error message is scrubbed
/// of the password and tokens. A failure once `createRecord` may have reached the
/// server is [`PostError::Uncertain`], never a plain refusal.
pub fn post_with(
    service: &str,
    repo: Repo,
    creds: &Credentials,
    draft: &PostDraft,
    created_at: &str,
) -> Result<Posted, PostError> {
    let service = service.trim_end_matches('/');
    check_service(service)?;
    // Fail on the text before anything is sent.
    build_post(&draft.text, None, None, "", created_at)?;
    let mut secrets = vec![creds.password.clone()];
    let result = (|| {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(TIMEOUT))
            .http_status_as_error(false)
            .max_redirects(0)
            .build()
            .into();
        let session = call(
            &agent,
            service,
            "com.atproto.server.createSession",
            "login",
            None,
            "application/json",
            json!({ "identifier": creds.handle, "password": creds.password })
                .to_string()
                .into_bytes(),
        )
        .map_err(|f| f.error)?;
        let token = text_field(&session, "accessJwt", "login")?;
        secrets.push(token.clone());
        if let Some(refresh) = session["refreshJwt"].as_str() {
            secrets.push(refresh.to_owned());
        }
        let did = text_field(&session, "did", "login")?;
        let handle = session["handle"]
            .as_str()
            .map_or_else(|| creds.handle.clone(), str::to_owned);
        let pds = match repo {
            Repo::Pinned => service.to_owned(),
            Repo::FromSession => {
                pds_from_did_doc(&session["didDoc"], &did).unwrap_or_else(|| service.to_owned())
            }
        };
        let image = match &draft.image {
            Some(image) => {
                let uploaded = call(
                    &agent,
                    &pds,
                    "com.atproto.repo.uploadBlob",
                    "image upload",
                    Some(&token),
                    image.mime,
                    image.bytes.clone(),
                )
                .map_err(|f| f.error)?;
                if !uploaded["blob"].is_object() {
                    return Err(PostError::Refused {
                        step: "image upload",
                        status: 200,
                        message: "the reply has no blob".into(),
                    });
                }
                Some(ImageMeta {
                    blob: uploaded["blob"].clone(),
                    width: image.width,
                    height: image.height,
                })
            }
            None => None,
        };
        let record = build_post(&draft.text, None, image.as_ref(), &draft.alt, created_at)?;
        let created = call(
            &agent,
            &pds,
            "com.atproto.repo.createRecord",
            "post",
            Some(&token),
            "application/json",
            json!({ "repo": did, "collection": "app.bsky.feed.post", "record": record })
                .to_string()
                .into_bytes(),
        )
        .map_err(|f| {
            if f.maybe_sent {
                PostError::Uncertain(f.error.to_string())
            } else {
                f.error
            }
        })?;
        let uri = created["uri"].as_str().map(str::to_owned).ok_or_else(|| {
            PostError::Uncertain("Bluesky's reply to the post has no post URI".into())
        })?;
        let url = post_web_url(&handle, &uri).ok_or_else(|| {
            PostError::Uncertain(format!(
                "Bluesky answered with an unexpected post URI {uri}"
            ))
        })?;
        Ok(Posted { uri, url })
    })();
    result.map_err(|error| scrub(error, &secrets))
}

/// A failed request, and whether it may have reached the server and been acted on.
struct Failure {
    error: PostError,
    maybe_sent: bool,
}

fn call(
    agent: &ureq::Agent,
    service: &str,
    method: &str,
    step: &'static str,
    token: Option<&str>,
    content_type: &str,
    body: Vec<u8>,
) -> Result<Value, Failure> {
    let mut request = agent
        .post(format!("{service}/xrpc/{method}"))
        .header("Content-Type", content_type)
        .header("Accept", "application/json");
    if let Some(token) = token {
        request = request.header("Authorization", format!("Bearer {token}"));
    }
    let mut response = request.send(&body[..]).map_err(|e| Failure {
        // No connection was made for these two; anything else (a timeout, a reset)
        // may have come after the request was sent.
        maybe_sent: !matches!(e, ureq::Error::HostNotFound | ureq::Error::ConnectionFailed),
        error: PostError::Network(e.to_string()),
    })?;
    let status = response.status().as_u16();
    let text = response.body_mut().read_to_string().map_err(|e| Failure {
        error: PostError::Network(e.to_string()),
        maybe_sent: true,
    })?;
    let value: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    if !(200..300).contains(&status) {
        let message = match (value["error"].as_str(), value["message"].as_str()) {
            (Some(error), Some(message)) => format!("{error}: {message}"),
            (Some(error), None) => error.to_owned(),
            (None, Some(message)) => message.to_owned(),
            (None, None) => "no explanation given".to_owned(),
        };
        return Err(Failure {
            error: PostError::Refused {
                step,
                status,
                message,
            },
            // A server error (or a gateway in front of it) may come after the work.
            maybe_sent: status >= 500,
        });
    }
    Ok(value)
}

fn text_field(value: &Value, key: &str, step: &'static str) -> Result<String, PostError> {
    value[key]
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| PostError::Refused {
            step,
            status: 200,
            message: format!("the reply has no {key}"),
        })
}

/// Removes any secret that found its way into an error message.
fn scrub(error: PostError, secrets: &[String]) -> PostError {
    let clean = |text: String| {
        secrets
            .iter()
            .filter(|s| s.len() >= 4)
            .fold(text, |t, s| t.replace(s.as_str(), "[hidden]"))
    };
    match error {
        PostError::Refused {
            step,
            status,
            message,
        } => PostError::Refused {
            step,
            status,
            message: clean(message),
        },
        PostError::Network(m) => PostError::Network(clean(m)),
        PostError::Service(m) => PostError::Service(clean(m)),
        PostError::Uncertain(m) => PostError::Uncertain(clean(m)),
        other => other,
    }
}
