//! Document fetcher: blocking GET over the hyper h1+h2 transport with sane
//! browser-ish defaults, plus `file://` reads for documents the caller has.
//!
//! Returns the final URL (post-redirect), status (`None` for `file://` — no
//! HTTP response happened), headers, and the body's bytes as they arrived
//! (content-encoding undone); a reader that wants text decodes them
//! ([`FetchResult::text`]). Errors map to the canonical [`crate::envelope::kinds`]
//! taxonomy that the envelope serializer expects.
//!
//! Every request rides one per-invocation [`FetchSession`] (`session.rs`): the
//! session owns the connection pool (one hyper client + tokio runtime), the
//! caller header overrides, and the invocation-local resource cache. The
//! transport is built *once*, in [`build_transport`], and reached only through
//! the session — no call site constructs its own transport, so a page load
//! reuses connections (multiplexed over h2) and presents its TLS identity once.
//!
//! Redirects, content decoding and the error taxonomy are frot's here (the
//! transport does one exchange); `file://` support means frot can reach local
//! disk: callers passing untrusted URLs should validate the scheme themselves.

use crate::envelope::kinds;

mod audio;
mod concurrent;
mod cookie;
mod decode;
mod dispatch;
mod firefox_tls;
mod intent;
mod media;
mod profile;
mod request;
mod session;
mod transport;
mod webgl;

pub(crate) use audio::facts as audio_facts;
pub(crate) use concurrent::fetch_many;
pub(crate) use cookie::{CookieJar, SharedJar};
pub(crate) use decode::{decode_body, decode_declared};
#[cfg(test)]
use dispatch::redirect_target;
pub(crate) use dispatch::{dispatch, Request};
pub use intent::Intent;
pub(crate) use media::non_document;
pub use profile::{BrowserProfile, H2Profile, TlsProfile, FIREFOX_153_ESR};
pub use session::{FetchSession, Navigation, Reading, Reissue};
pub(crate) use transport::Transport;
pub(crate) use webgl::facts as webgl_facts;

/// Requests one hop chain may issue before giving up with
/// [`kinds::FETCH_REDIRECT`] (ureq's old redirect default). A subresource gets a
/// fresh budget; a [`Navigation`] holds one for the whole invocation, so HTTP
/// redirects and document-directed hops draw on the same ten.
pub(crate) const MAX_REDIRECTS: usize = 10;

pub(crate) const TIMEOUT_SECS: u64 = 15;
pub(crate) const MAX_BODY_BYTES: u64 = 16 * 1024 * 1024;

/// Idle HTTP/1.1 connections kept warm per host on the shared pool. Six is
/// Firefox's `network.http.max-persistent-connections-per-server`, the same
/// limit the CSS gather's `MAX_IN_FLIGHT` cites — a full wave of subresources to
/// one origin stays warm for reuse, and frot never keeps more open than the
/// browser it presents as.
pub(crate) const POOL_PER_HOST: usize = 6;

/// The effective User-Agent: a `-H "User-Agent: …"` override when the caller
/// supplied one, else the pinned persona's derived UA
/// ([`BrowserProfile::user_agent`], Firefox 153esr). `navigator.userAgent`
/// (js.md §7) reports this same string, so the shim never lies about who
/// fetched; wiring the *JS-visible* UA to 153esr is bl-3972's, so a transient
/// HTTP-UA/JS-UA gap within this epic is expected and reconciles then.
pub fn user_agent(headers: &[(String, String)]) -> String {
    headers
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case("user-agent"))
        .map_or_else(|| FIREFOX_153_ESR.user_agent(), |(_, v)| v.clone())
}

/// The effective `Accept-Language`: a `-H "Accept-Language: …"` override when the
/// caller supplied one, else the persona's derived value
/// ([`BrowserProfile::accept_language`], `en-US,en;q=0.9`). The JS layer derives
/// `navigator.language`/`.languages` from this *same* string (`bl-3972`,
/// identity.md §4.2/§8), so the header and the `navigator` facts can never
/// disagree — an override updates only the facts those headers imply (I5).
pub fn accept_language(headers: &[(String, String)]) -> String {
    headers
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case("accept-language"))
        .map_or_else(|| FIREFOX_153_ESR.accept_language(), |(_, v)| v.clone())
}

#[derive(Debug, Clone)]
pub struct FetchResult {
    pub final_url: String,
    /// The URLs this request was redirected through on its way to
    /// `final_url`, in order; empty when the first answer was the last.
    pub via: Vec<String>,
    /// HTTP status; `None` when no response happened (`file://`).
    pub status: Option<u16>,
    pub headers: Vec<(String, String)>,
    /// The body as it arrived, content-encoding undone — the one
    /// representation (bl-2932): text is decoded from it, never stored.
    pub bytes: Vec<u8>,
    /// The `Referer` the final request sent — `document.referrer` (bl-dc63);
    /// `None` when it sent none.
    pub referrer: Option<String>,
}

impl FetchResult {
    /// The body as text ([`body_text`]).
    pub fn text(&self) -> String {
        body_text(&self.bytes, &self.headers)
    }
}

/// A body's bytes as text, decoded as a document, stylesheet or script reads
/// them ([`decode_body`]: the `Content-Type` charset, a `<meta>` sniff, UTF-8).
pub(crate) fn body_text(bytes: &[u8], headers: &[(String, String)]) -> String {
    decode_body(bytes, header_value(headers, "content-type").as_deref())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FetchError {
    pub kind: String,
    pub message: String,
}

impl FetchError {
    pub fn new(kind: &str, message: impl Into<String>) -> Self {
        Self {
            kind: kind.to_string(),
            message: message.into(),
        }
    }
}

/// Build the one per-invocation transport: the hyper h1+h2 client over the
/// persona TLS config, with the shared connection pool and its tokio runtime.
/// Called exactly once, by [`FetchSession::new`].
pub(crate) fn build_transport() -> Transport {
    Transport::new(firefox_tls::webpki_roots())
}

/// Read a `file://` resource. No response, so no status and no headers; its
/// text decodes by the `<meta>` sniff (or UTF-8), same as a header-less HTTP
/// response.
pub(crate) fn fetch_file(url: &url::Url) -> Result<FetchResult, FetchError> {
    let path = url.to_file_path().map_err(|()| {
        FetchError::new(kinds::FETCH_URL, format!("not a local file path: {}", url))
    })?;
    let len = std::fs::metadata(&path)
        .map_err(|e| FetchError::new(kinds::FETCH_FILE, format!("{}: {}", path.display(), e)))?
        .len();
    check_body_len(len)?;
    let bytes = std::fs::read(&path)
        .map_err(|e| FetchError::new(kinds::FETCH_FILE, format!("{}: {}", path.display(), e)))?;
    Ok(FetchResult {
        final_url: url.to_string(),
        via: Vec::new(),
        status: None,
        headers: Vec::new(),
        bytes,
        referrer: None,
    })
}

/// The one body-size rule, shared by both transports.
pub(crate) fn check_body_len(len: u64) -> Result<(), FetchError> {
    if len > MAX_BODY_BYTES {
        return Err(FetchError::new(
            kinds::FETCH_BODY,
            format!("body is {} bytes; limit is {}", len, MAX_BODY_BYTES),
        ));
    }
    Ok(())
}

/// Whether two URLs share an origin (scheme + host + port, with default
/// ports normalized). Unparseable input is never same-origin.
pub fn same_origin(a: &str, b: &str) -> bool {
    let (Ok(a), Ok(b)) = (url::Url::parse(a), url::Url::parse(b)) else {
        return false;
    };
    a.scheme() == b.scheme()
        && a.host_str() == b.host_str()
        && a.port_or_known_default() == b.port_or_known_default()
}

pub(crate) fn validate_url(url: &str) -> Result<url::Url, FetchError> {
    let parsed = url::Url::parse(url)
        .map_err(|e| FetchError::new(kinds::FETCH_URL, format!("invalid URL: {}", e)))?;
    if !matches!(parsed.scheme(), "http" | "https" | "file") {
        return Err(FetchError::new(
            kinds::FETCH_URL,
            format!("unsupported scheme: {}", parsed.scheme()),
        ));
    }
    Ok(parsed)
}

/// Case-insensitive response-header lookup, shared with `needs::challenge`.
pub(crate) fn header_value(headers: &[(String, String)], name: &str) -> Option<String> {
    headers
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case(name))
        .map(|(_, v)| v.clone())
}

#[cfg(test)]
mod tests;
