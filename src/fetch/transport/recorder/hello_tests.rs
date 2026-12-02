//! The byte-exact ClientHello oracle (identity.md §16.7, `bl-aaa7`).
//!
//! The fixture beside this file is the first ClientHello the pinned Firefox
//! 153.0esr sent to `https://localhost:<port>/`, read off loopback (§16.1;
//! recapture with `docs/design/identity-evidence/capture/`). Two tests:
//!
//! - **fixture = profile**: the fixture's lists equal `pin.rs`, so a re-pin
//!   that moves only one side fails.
//! - **frot = fixture**: frot's own hello, captured through the production
//!   path, equals the fixture byte for byte once [`mask`] has blanked what
//!   varies per connection. Until frot sends the fork's hello (`bl-b225`) the
//!   two differ in exactly the fields [`RESIDUALS`] names; the switch deletes
//!   those rows, and an empty ledger *is* the byte-equality assertion.

use std::collections::BTreeMap;

use super::capture_raw;
use crate::fetch::profile::FIREFOX_153_ESR;

/// The recorded first ClientHello, as hex text (whitespace ignored).
const FIREFOX_FRESH: &str = include_str!("firefox-153.0esr-fresh.hex");

/// Where frot's masked hello differs from Firefox's, in the order
/// [`differing_fields`] reports them: the fixture's fields in wire order, then
/// fields only frot sends. Each row is a declared residual of stock rustls
/// (§16.2). A row whose difference disappears turns this test red: delete it.
const RESIDUALS: &[(&str, &str)] = &[
    (
        "record header",
        "the record length follows from the rows below",
    ),
    (
        "handshake header",
        "the hello length follows from the rows below",
    ),
    (
        "cipher suites",
        "9 AEAD suites + 00ff; rustls has no CBC or RSA suite",
    ),
    ("extensions length", "follows from the extension rows"),
    ("extension order", "rustls shuffles it on every connection"),
    (
        "extension 65281",
        "not sent; rustls signals it with the 00ff suite",
    ),
    (
        "extension 10",
        "4 of the 7 groups; no P-521, ffdhe2048, ffdhe3072",
    ),
    ("extension 34", "delegated credentials: not sent"),
    ("extension 18", "signed certificate timestamps: not sent"),
    (
        "extension 51",
        "2 key shares (hybrid, X25519), not 3; no P-256",
    ),
    (
        "extension 13",
        "rustls's provider order, with ed25519/ed448, no SHA-1",
    ),
    ("extension 28", "record size limit: not sent"),
    ("extension 27", "certificate compression: not sent"),
    ("extension 65037", "ECH placeholder: not sent"),
];

fn unhex(s: &str) -> Vec<u8> {
    let s: String = s.split_whitespace().collect();
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}

fn be16(b: &[u8]) -> usize {
    u16::from_be_bytes([b[0], b[1]]) as usize
}

fn u16s(b: &[u8]) -> Vec<u16> {
    b.chunks(2).map(|c| be16(c) as u16).collect()
}

/// A ClientHello record cut into named byte fields, in wire order. Every byte
/// of the record lies in exactly one field.
fn fields(b: &[u8]) -> Vec<(String, &[u8])> {
    let mut out = Vec::new();
    let mut p = 0;
    let mut take = |name: String, n: usize, p: &mut usize| {
        out.push((name, &b[*p..*p + n]));
        *p += n;
    };
    take("record header".into(), 5, &mut p);
    take("handshake header".into(), 4, &mut p);
    take("legacy version".into(), 2, &mut p);
    take("random".into(), 32, &mut p);
    take("session id".into(), 1 + b[p] as usize, &mut p);
    take("cipher suites".into(), 2 + be16(&b[p..]), &mut p);
    take("compression".into(), 1 + b[p] as usize, &mut p);
    take("extensions length".into(), 2, &mut p);
    while p < b.len() {
        let name = format!("extension {}", be16(&b[p..]));
        take(name, 4 + be16(&b[p + 2..]), &mut p);
    }
    out
}

/// The extension types in wire order.
fn extension_order(b: &[u8]) -> Vec<u16> {
    let exts = fields(b).into_iter().skip(8);
    exts.map(|(_, f)| be16(f) as u16).collect()
}

/// The body of extension `ty`, without its type and length.
fn extension(b: &[u8], ty: u16) -> &[u8] {
    let name = format!("extension {ty}");
    fields(b).into_iter().find(|(n, _)| *n == name).unwrap().1[4..].as_ref()
}

/// The one home of "what varies per connection" (§16.1): the client random,
/// the legacy session id, the key-share payloads, and in the ECH placeholder
/// the AEAD id, config id, key and payload. Zeroed in place; lengths are never
/// masked.
fn mask(b: &[u8]) -> Vec<u8> {
    let mut out = b.to_vec();
    let mut at = 0;
    for (name, f) in fields(b) {
        let zero = |out: &mut Vec<u8>, from: usize, n: usize| out[at + from..at + from + n].fill(0);
        match name.as_str() {
            "random" => zero(&mut out, 0, 32),
            "session id" => zero(&mut out, 1, f.len() - 1),
            "extension 51" => {
                let mut q = 6;
                while q < f.len() {
                    let n = be16(&f[q + 2..]);
                    zero(&mut out, q + 4, n);
                    q += 4 + n;
                }
            }
            "extension 65037" => {
                let enc = be16(&f[10..]);
                zero(&mut out, 7, 3); // AEAD id, config id
                zero(&mut out, 12, enc);
                zero(&mut out, 14 + enc, be16(&f[12 + enc..]));
            }
            _ => {}
        }
        at += f.len();
    }
    out
}

/// The names of the fields where masked `ours` differs from masked `theirs`:
/// `theirs`'s fields in wire order, with "extension order" before the
/// extensions, then fields only `ours` has, by name.
fn differing_fields(ours: &[u8], theirs: &[u8]) -> Vec<String> {
    let (ours, theirs) = (mask(ours), mask(theirs));
    let mut mine: BTreeMap<String, &[u8]> = fields(&ours).into_iter().collect();
    let mut out = Vec::new();
    for (i, (name, f)) in fields(&theirs).into_iter().enumerate() {
        if i == 8 && extension_order(&ours) != extension_order(&theirs) {
            out.push("extension order".to_string());
        }
        if mine.remove(&name) != Some(f) {
            out.push(name);
        }
    }
    out.extend(mine.into_keys());
    out
}

#[test]
fn the_recorded_firefox_hello_is_the_pinned_profile() {
    let b = unhex(FIREFOX_FRESH);
    let (p, tls) = (&FIREFOX_153_ESR, FIREFOX_153_ESR.tls);
    let f: BTreeMap<String, &[u8]> = fields(&b).into_iter().collect();
    assert_eq!(u16s(&f["cipher suites"][2..]), tls.ciphers);
    assert_eq!(extension_order(&b), tls.extensions);
    assert_eq!(u16s(&extension(&b, 10)[2..]), tls.groups);
    let mut shares = Vec::new();
    let ks = extension(&b, 51);
    let mut q = 2;
    while q < ks.len() {
        shares.push(be16(&ks[q..]) as u16);
        q += 4 + be16(&ks[q + 2..]);
    }
    assert_eq!(shares, tls.key_share_groups);
    assert_eq!(u16s(&extension(&b, 13)[2..]), tls.sig_algs);
    let alpn = extension(&b, 16);
    let (mut protos, mut q) = (Vec::new(), 2);
    while q < alpn.len() {
        let n = alpn[q] as usize;
        protos.push(std::str::from_utf8(&alpn[q + 1..q + 1 + n]).unwrap());
        q += 1 + n;
    }
    assert_eq!(protos, p.alpn);
    assert_eq!(be16(extension(&b, 28)) as u16, tls.record_size_limit);
    assert_eq!(u16s(&extension(&b, 27)[1..]), tls.cert_compression);
    assert_eq!(u16s(&extension(&b, 34)[2..]), tls.delegated_credentials);
    assert_eq!(&extension(&b, 11)[1..], tls.point_formats);
    assert_eq!(&extension(&b, 45)[1..], tls.psk_modes);
    assert_eq!(u16s(&extension(&b, 43)[1..]), tls.versions);
    // ECH placeholder: type 0 (outer), kdf, aead, config id, enc, payload.
    let ech = extension(&b, 65037);
    let enc = be16(&ech[6..]);
    assert_eq!(ech[0], 0);
    assert_eq!(be16(&ech[1..]) as u16, tls.ech_grease.kdf);
    assert!(tls.ech_grease.aeads.contains(&(be16(&ech[3..]) as u16)));
    assert_eq!(enc as u16, tls.ech_grease.enc_len);
    assert_eq!(be16(&ech[8 + enc..]) as u16, tls.ech_grease.payload_len);
    assert_eq!(ech.len(), 10 + enc + tls.ech_grease.payload_len as usize);
}

#[test]
fn the_mask_blanks_only_what_varies_and_keeps_every_length() {
    let b = unhex(FIREFOX_FRESH);
    let m = mask(&b);
    assert_eq!(m.len(), b.len());
    assert_eq!(mask(&m), m, "masking is idempotent");
    // The §16.1 list is zeroed and nothing else: 32 random + 32 session id +
    // the three key-share payloads (1216 + 32 + 65) + ECH's AEAD id (2), config
    // id (1), key (32) and payload (239). A random byte is already zero one
    // time in 256, so a handful of the 1,651 may not change.
    let masked = 32 + 32 + 1216 + 32 + 65 + 2 + 1 + 32 + 239;
    let changed = b.iter().zip(&m).filter(|(x, y)| x != y).count();
    assert!((masked - 16..=masked).contains(&changed), "{changed}");
    assert!(b.iter().zip(&m).all(|(x, y)| x == y || *y == 0));
    assert_eq!(differing_fields(&b, &b), Vec::<String>::new());
    // Negative controls: a changed random byte is invisible, a changed cipher
    // byte is named.
    let (mut random, mut cipher) = (b.clone(), b.clone());
    random[20] ^= 0xff;
    cipher[80] ^= 0xff;
    assert_eq!(differing_fields(&random, &b), Vec::<String>::new());
    assert_eq!(differing_fields(&cipher, &b), ["cipher suites"]);
}

#[test]
fn frot_sends_the_firefox_hello_except_the_declared_residuals() {
    let ours = capture_raw();
    let theirs = unhex(FIREFOX_FRESH);
    let rows: Vec<&str> = RESIDUALS.iter().map(|(field, _)| *field).collect();
    assert_eq!(differing_fields(&ours, &theirs), rows);
    assert_eq!(mask(&ours) == mask(&theirs), RESIDUALS.is_empty());
}
