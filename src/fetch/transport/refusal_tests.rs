//! Fail closed, by name (identity.md §5 I2, §16.5): the persona's hello lists
//! things frot cannot speak — seven cipher suites, two FFDHE groups, two SHA-1
//! signature schemes, delegated credentials. A server that takes one of those
//! up ends the fetch with `fetch.tls` and a message naming the choice.
//!
//! No TLS library's server will make these choices, so each server here is a
//! raw socket answering frot's real ClientHello with hand-written messages: in
//! the clear for three cases, and for the delegated credential — which rides a
//! TLS 1.3 certificate entry — under handshake keys derived here (RFC 8446 §7.1).

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;
use std::time::Duration;

use aws_lc_rs::aead::{Aad, LessSafeKey, Nonce, UnboundKey, AES_128_GCM};
use aws_lc_rs::agreement::{agree_ephemeral, EphemeralPrivateKey, UnparsedPublicKey, X25519};
use aws_lc_rs::digest::{digest, SHA256};
use aws_lc_rs::hkdf::{KeyType, Prk, Salt, HKDF_SHA256};
use aws_lc_rs::rand::SystemRandom;

use super::tests::test_roots;
use super::Transport;
use crate::fetch::{kinds, MAX_BODY_BYTES};

const LEAF: &[u8] = include_bytes!("../firefox_tls/testdata/leaf.der");
const X25519_GROUP: [u8; 2] = [0x00, 0x1d];

/// `body` behind a big-endian length of `width` bytes.
fn prefixed(width: usize, body: &[u8]) -> Vec<u8> {
    let mut out = body.len().to_be_bytes()[8 - width..].to_vec();
    out.extend_from_slice(body);
    out
}

/// A handshake message of type `ty`.
fn message(ty: u8, body: &[u8]) -> Vec<u8> {
    [vec![ty], prefixed(3, body)].concat()
}

/// A TLS record of content type `ty`.
fn record(ty: u8, body: &[u8]) -> Vec<u8> {
    [vec![ty, 3, 3], prefixed(2, body)].concat()
}

fn extension(ty: u16, body: &[u8]) -> Vec<u8> {
    [ty.to_be_bytes().to_vec(), prefixed(2, body)].concat()
}

/// The client's legacy session id, length byte included. A TLS 1.3 ServerHello
/// echoes it; a TLS 1.2 one must not.
fn session_id(hello: &[u8]) -> &[u8] {
    let at = 5 + 4 + 2 + 32;
    &hello[at..=at + hello[at] as usize]
}

/// No session id: a TLS 1.2 server that resumes nothing.
const NO_SESSION: &[u8] = &[0];

/// A ServerHello: `random`, `session` (length byte included), `suite`,
/// `extensions`.
fn server_hello(session: &[u8], random: [u8; 32], suite: u16, extensions: &[u8]) -> Vec<u8> {
    let body = [
        &[3, 3][..],
        &random,
        session,
        &suite.to_be_bytes(),
        &[0],
        &prefixed(2, extensions),
    ]
    .concat();
    message(2, &body)
}

/// The fetch error a server replying `reply(client hello record)` produces.
fn refused(reply: impl FnOnce(&[u8]) -> Vec<u8> + Send + 'static) -> crate::fetch::FetchError {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    thread::spawn(move || {
        let (mut sock, _) = listener.accept().unwrap();
        // One write on loopback, one read: the recorder's assumption.
        let mut hello = vec![0u8; 1 << 16];
        let n = sock.read(&mut hello).unwrap();
        sock.write_all(&reply(&hello[..n])).unwrap();
        // Hold the socket open until the client has answered with its alert.
        let _ = sock.read(&mut hello);
    });
    let error = Transport::new(test_roots())
        .request_once(
            &format!("https://localhost:{port}/"),
            &[],
            MAX_BODY_BYTES,
            Duration::from_secs(5),
        )
        .unwrap_err();
    assert_eq!(error.kind, kinds::FETCH_TLS, "{}", error.message);
    error
}

fn names(error: &crate::fetch::FetchError, refusal: &str) {
    let expected = format!("peer is incompatible: {refusal}");
    assert!(error.message.ends_with(&expected), "{}", error.message);
}

#[test]
fn a_server_choosing_an_advertised_only_cipher_suite_is_refused_by_name() {
    // TLS_RSA_WITH_AES_128_CBC_SHA (0x002f): on the persona's list, not in rustls.
    let error = refused(|_| record(22, &server_hello(NO_SESSION, [0; 32], 0x002f, &[])));
    names(&error, "SelectedAdvertisedOnlyCipherSuite");
}

#[test]
fn a_retry_request_for_an_advertised_only_group_is_refused_by_name() {
    // RFC 8446 §4.1.3: this ServerHello random marks a HelloRetryRequest.
    const RETRY: [u8; 32] = [
        0xcf, 0x21, 0xad, 0x74, 0xe5, 0x9a, 0x61, 0x11, 0xbe, 0x1d, 0x8c, 0x02, 0x1e, 0x65, 0xb8,
        0x91, 0xc2, 0xa2, 0x11, 0x16, 0x7a, 0xbb, 0x8c, 0x5e, 0x07, 0x9e, 0x09, 0xe2, 0xc8, 0xa8,
        0x33, 0x9c,
    ];
    // key_share names ffdhe2048 (256): listed in supported_groups, no implementation.
    let extensions = [extension(43, &[3, 4]), extension(51, &[1, 0])].concat();
    let error = refused(move |hello| {
        record(
            22,
            &server_hello(session_id(hello), RETRY, 0x1301, &extensions),
        )
    });
    names(&error, "SelectedAdvertisedOnlyKxGroup");
}

#[test]
fn a_key_exchange_signed_with_an_advertised_only_scheme_is_refused_by_name() {
    // A TLS 1.2 flight whose ECDHE parameters are signed rsa_pkcs1_sha1
    // (0x0201). The certificate is the test CA's and verifies; the signature
    // bytes are never looked at, because the scheme is refused first.
    let certificate = message(11, &prefixed(3, &prefixed(3, LEAF)));
    let key_exchange = [
        &[3][..], // named curve
        &X25519_GROUP,
        &prefixed(1, &[9; 32]),
        &[2, 1],
        &prefixed(2, &[0; 256]),
    ]
    .concat();
    let error = refused(move |_| {
        let flight = [
            server_hello(NO_SESSION, [0; 32], 0xc02f, &[]),
            certificate,
            message(12, &key_exchange),
            message(14, &[]),
        ];
        record(22, &flight.concat())
    });
    names(&error, "SignedWithAdvertisedOnlySignatureScheme");
}

/// An HKDF output length.
struct Len(usize);

impl KeyType for Len {
    fn len(&self) -> usize {
        self.0
    }
}

/// HKDF-Expand-Label (RFC 8446 §7.1).
fn expand_label(secret: &Prk, label: &str, context: &[u8], len: usize) -> Vec<u8> {
    let info = [
        &(len as u16).to_be_bytes()[..],
        &prefixed(1, format!("tls13 {label}").as_bytes()),
        &prefixed(1, context),
    ]
    .concat();
    let mut out = vec![0; len];
    let info = [info.as_slice()];
    let okm = secret.expand(&info, Len(len)).unwrap();
    okm.fill(&mut out).unwrap();
    out
}

/// The client's X25519 key share, out of its `key_share` extension (51).
fn x25519_share(hello: &[u8]) -> &[u8] {
    let mut at = 5 + 4 + 2 + 32;
    at += 1 + hello[at] as usize; // session id
    at += 2 + u16::from_be_bytes([hello[at], hello[at + 1]]) as usize; // cipher suites
    at += 1 + hello[at] as usize + 2; // compression, extensions length
    while hello[at..at + 2] != 51u16.to_be_bytes() {
        at += 4 + u16::from_be_bytes([hello[at + 2], hello[at + 3]]) as usize;
    }
    at += 6; // type, length, list length
    while hello[at..at + 2] != X25519_GROUP {
        at += 4 + u16::from_be_bytes([hello[at + 2], hello[at + 3]]) as usize;
    }
    &hello[at + 4..at + 4 + 32]
}

/// A TLS 1.3 server flight up to a Certificate whose one entry carries a
/// `delegated_credential` extension (34), encrypted under the server handshake
/// traffic keys for TLS_AES_128_GCM_SHA256 over X25519.
fn delegated_credential_flight(hello: &[u8]) -> Vec<u8> {
    let private = EphemeralPrivateKey::generate(&X25519, &SystemRandom::new()).unwrap();
    let public = private.compute_public_key().unwrap();
    let key_share = [&X25519_GROUP[..], &prefixed(2, public.as_ref())].concat();
    let extensions = [extension(43, &[3, 4]), extension(51, &key_share)].concat();
    let server_hello = server_hello(session_id(hello), [0; 32], 0x1301, &extensions);

    let zeros = [0u8; 32];
    let early = Salt::new(HKDF_SHA256, &zeros).extract(&zeros);
    let derived = expand_label(&early, "derived", digest(&SHA256, b"").as_ref(), 32);
    let peer = UnparsedPublicKey::new(&X25519, x25519_share(hello));
    let handshake = agree_ephemeral(private, peer, (), |shared| {
        Ok(Salt::new(HKDF_SHA256, &derived).extract(shared))
    })
    .unwrap();
    let transcript = digest(&SHA256, &[&hello[5..], &server_hello[..]].concat());
    let traffic = expand_label(&handshake, "s hs traffic", transcript.as_ref(), 32);
    let traffic = Prk::new_less_safe(HKDF_SHA256, &traffic);
    let key = expand_label(&traffic, "key", &[], 16);
    let iv: [u8; 12] = expand_label(&traffic, "iv", &[], 12).try_into().unwrap();

    let entry = [prefixed(3, LEAF), prefixed(2, &extension(34, &[0; 8]))].concat();
    let certificate = [prefixed(1, &[]), prefixed(3, &entry)].concat();
    // EncryptedExtensions (none), Certificate, then the inner content type.
    let mut sealed = [message(8, &[0, 0]), message(11, &certificate), vec![22]].concat();
    let length = ((sealed.len() + 16) as u16).to_be_bytes();
    let header = [23, 3, 3, length[0], length[1]];
    LessSafeKey::new(UnboundKey::new(&AES_128_GCM, &key).unwrap())
        // Record sequence number 0: the nonce is the iv itself.
        .seal_in_place_append_tag(
            Nonce::assume_unique_for_key(iv),
            Aad::from(header),
            &mut sealed,
        )
        .unwrap();
    [record(22, &server_hello), header.to_vec(), sealed].concat()
}

#[test]
fn a_server_sending_a_delegated_credential_is_refused_by_name() {
    let error = refused(delegated_credential_flight);
    names(&error, "SentDelegatedCredential");
}
