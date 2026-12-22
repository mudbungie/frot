//! ClientHello recorder — the §12 oracle for the TLS fingerprint layer.
//!
//! A raw TCP server captures the exact ClientHello frot puts on the wire (before
//! any handshake completes). Two readings of it:
//!
//! - **Here**, parsed into the ordered lists JA4 reads: each equals the
//!   profile's, no GREASE on either side, and the JA4 computed from the wire
//!   equals the JA4 computed from the profile (`ja4.rs`). Neither string is
//!   stored, which is what §12's "hashes are assertions, not fixtures" and
//!   §4.2's "nothing to regenerate" require.
//! - **`hello_tests`**, whole: the bytes equal the recorded Firefox 153 hello
//!   once what varies per connection is masked (§16.7).
//!
//! Until `bl-b225` frot ran on stock rustls and these tests asserted the
//! difference — nine cipher suites, a shuffled extension order, two key shares
//! — as declared residuals. The fork closed them; none is declared now.

use std::io::Read;
use std::net::TcpListener;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use super::ja4::{is_grease, Ja4Hello};
use super::Transport;
use crate::fetch::firefox_tls::webpki_roots;
use crate::fetch::profile::FIREFOX_153_ESR;
use crate::fetch::MAX_BODY_BYTES;

/// Parsed ordered fields of a ClientHello — everything JA4 reads plus the
/// `supported_groups` list.
struct ClientHello {
    ciphers: Vec<u16>,
    extensions: Vec<u16>,
    groups: Vec<u16>,
    sig_algs: Vec<u16>,
    versions: Vec<u16>,
    alpn: String,
}

fn be16(b: &[u8], i: usize) -> u16 {
    u16::from_be_bytes([b[i], b[i + 1]])
}

/// The `u16` list of `len` bytes starting at `at`.
fn u16s(b: &[u8], at: usize, len: usize) -> Vec<u16> {
    b[at..at + len]
        .chunks(2)
        .map(|c| u16::from_be_bytes([c[0], c[1]]))
        .collect()
}

/// Parse a ClientHello record. Input is always a well-formed handshake from
/// rustls, so offsets are read directly (an out-of-range slice would panic in
/// core, not leave an uncovered arm here).
fn parse(buf: &[u8]) -> ClientHello {
    let mut p = 5 + 4 + 2 + 32; // record header, handshake header, version, random
    p += 1 + buf[p] as usize; // session_id
    let cs_len = be16(buf, p) as usize;
    p += 2;
    let ciphers = u16s(buf, p, cs_len);
    p += cs_len;
    p += 1 + buf[p] as usize; // compression methods
    p += 2; // extensions length
    let mut hello = ClientHello {
        ciphers,
        extensions: Vec::new(),
        groups: Vec::new(),
        sig_algs: Vec::new(),
        versions: Vec::new(),
        alpn: String::new(),
    };
    while p + 4 <= buf.len() {
        let ty = be16(buf, p);
        let len = be16(buf, p + 2) as usize;
        hello.extensions.push(ty);
        // Each body carries its own list-length prefix: two bytes for the u16
        // lists, one for `supported_versions`, and ALPN's outer two then a
        // one-byte length per protocol (only the first is JA4-relevant).
        if ty == 0x000a {
            hello.groups = u16s(buf, p + 6, be16(buf, p + 4) as usize);
        }
        if ty == 0x000d {
            hello.sig_algs = u16s(buf, p + 6, be16(buf, p + 4) as usize);
        }
        if ty == 0x002b {
            hello.versions = u16s(buf, p + 5, buf[p + 4] as usize);
        }
        if ty == 0x0010 {
            let first = buf[p + 6] as usize;
            hello.alpn = String::from_utf8(buf[p + 7..p + 7 + first].to_vec()).unwrap();
        }
        p += 4 + len;
    }
    hello
}

/// A raw TCP server that records the first ClientHello record and returns its
/// port and a channel carrying the captured bytes.
fn spawn_recorder() -> (u16, mpsc::Receiver<Vec<u8>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let (mut sock, _) = listener.accept().unwrap();
        // rustls writes the ClientHello in one call, so on loopback it lands in
        // one read — the same single-segment assumption the persona-head recorder
        // relies on. The PQ key share fits well under the buffer.
        let mut buf = vec![0u8; 1 << 16];
        let n = sock.read(&mut buf).unwrap();
        buf.truncate(n);
        let _ = tx.send(buf);
    });
    (port, rx)
}

/// One real ClientHello record, taken off the wire through the production path.
fn capture_raw() -> Vec<u8> {
    let (port, rx) = spawn_recorder();
    // The handshake will not complete (the recorder is not a TLS server); we only
    // need the ClientHello frot sends, so the request error is discarded.
    let _ = Transport::new(webpki_roots()).request_once(
        &format!("https://localhost:{port}/"),
        &[],
        MAX_BODY_BYTES,
        Duration::from_secs(5),
    );
    rx.recv().unwrap()
}

/// [`capture_raw`], parsed.
fn capture() -> ClientHello {
    parse(&capture_raw())
}

/// The persona's §4.1 lists as a JA4 input — a *declaration*, not an observation.
fn persona_hello() -> Ja4Hello<'static> {
    let tls = FIREFOX_153_ESR.tls;
    Ja4Hello {
        version: tls.versions[0],
        sni: true,
        ciphers: tls.ciphers,
        extensions: tls.extensions,
        sig_algs: tls.sig_algs,
        alpn: FIREFOX_153_ESR.alpn[0],
    }
}

#[test]
fn the_client_hello_carries_the_profiles_lists_in_order() {
    let hello = capture();
    let tls = FIREFOX_153_ESR.tls;
    assert_eq!(hello.ciphers, tls.ciphers);
    assert_eq!(hello.groups, tls.groups);
    assert_eq!(hello.extensions, tls.extensions);
    assert_eq!(hello.sig_algs, tls.sig_algs);
    assert_eq!(hello.versions, tls.versions);
    assert_eq!(hello.alpn, FIREFOX_153_ESR.alpn[0]);
}

#[test]
fn neither_side_greases() {
    let hello = capture();
    let tls = FIREFOX_153_ESR.tls;
    // Firefox 153esr sends no GREASE value and neither does frot. Asserted on
    // the wire and on the declaration by the *class* — `ja4::is_grease`, the
    // one definition of RFC 8701's `0x?a?a` — so no GREASE literal is written
    // down here at all. (The ECH placeholder, 65037, is not one of these.)
    let greased = |v: &u16| is_grease(*v);
    assert!(!hello.extensions.iter().any(greased), "GREASE on the wire");
    assert!(
        !hello.ciphers.iter().any(greased),
        "GREASE cipher on the wire"
    );
    assert!(
        !tls.extensions.iter().any(greased) && !tls.ciphers.iter().any(greased),
        "the persona declares no GREASE either"
    );
}

#[test]
fn ja4_from_the_wire_equals_ja4_from_the_profile() {
    let captured = capture();
    let wire = Ja4Hello {
        version: *captured.versions.iter().max().unwrap(),
        sni: captured.extensions.contains(&0x0000),
        ciphers: &captured.ciphers,
        extensions: &captured.extensions,
        sig_algs: &captured.sig_algs,
        alpn: &captured.alpn,
    };
    let persona = persona_hello();
    // Neither string is stored: both are computed by the same function, one
    // from the wire and one from §4.1.
    assert_eq!(wire.ja4(), persona.ja4());
    assert_eq!(wire.raw(true), persona.raw(true));
    // JA4_ro is the same fingerprint unsorted; it must stay a distinct reading
    // of the same capture, which is the only thing that makes the sorted form
    // a fingerprint rather than a transcript.
    assert_eq!(wire.raw(false), persona.raw(false));
    assert_ne!(wire.raw(false), wire.raw(true));
}

/// The byte-exact oracle against the recorded Firefox hello (§16.7, `bl-aaa7`).
mod hello_tests;
