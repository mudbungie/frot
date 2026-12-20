//! A stand-in declared by a redirect (`docs/design/needs.md` §3.1): the
//! navigation came to rest on a URL that holds, as a query-parameter value, a
//! URL it was asked for on the way — the server kept the return address, so
//! what it served there is not the resource at that address.
//!
//! A transport fact like its header siblings in [`super::challenge`]: two
//! URLs compared, no body copy, no site name.

use crate::fetch::FetchResult;
use url::Url;

/// What `challenge.declared` says when the declaration was a redirect: the
/// header that carried it. The one value that is not a header of the delivered
/// response, so it is not in `http.headers`; a caller sees the evidence as
/// `url.requested` against `url.final`.
pub const LOCATION: &str = "location";

/// The URL the response in `fetched` stands in for, when a redirect declared
/// it a stand-in: the caller's URL (`asked`) or a URL the request was
/// redirected through, whichever its final URL holds as a query-parameter
/// value — without its fragment, which no server sees. `None` for every other
/// response: it answers for its own URL.
///
/// A value is read as the server that wrote it would: decoded once
/// (`application/x-www-form-urlencoded`), then an absolute URL as it stands
/// and a value starting `/` against the final URL. Two URLs are the same when
/// the URL parser says so (scheme and host case, a default port, an empty
/// path), fragments apart.
pub fn stood_for(asked: &str, fetched: &FetchResult) -> Option<String> {
    let landed = Url::parse(&fetched.final_url).ok()?;
    let held: Vec<Url> = landed
        .query_pairs()
        .filter_map(|(_, value)| {
            let rooted = value.starts_with('/');
            if rooted {
                landed.join(&value)
            } else {
                Url::parse(&value)
            }
            .ok()
        })
        .map(bare)
        .collect();
    std::iter::once(asked)
        .chain(fetched.via.iter().map(String::as_str))
        .filter_map(|url| Url::parse(url).ok())
        .map(bare)
        .find(|url| held.contains(url))
        .map(String::from)
}

fn bare(mut url: Url) -> Url {
    url.set_fragment(None);
    url
}

#[cfg(test)]
mod tests;
