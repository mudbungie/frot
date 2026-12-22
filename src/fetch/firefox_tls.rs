//! The persona's TLS client config: Firefox 153's ClientHello, byte for byte.
//!
//! WAFs fingerprint the TLS ClientHello (JA3/JA4, and beyond them the order and
//! bodies of its extensions). frot runs on `frot-rustls`, its own fork of
//! rustls 0.23 (identity.md §16; Mark, 2026-12-18), whose one patch lets a
//! client fix the hello's shape. This module builds that shape from the one
//! profile ([`FIREFOX_153_ESR`]) and writes no cipher, group, scheme or
//! extension id a second time (I1): the 16 cipher suites, 7 groups, 11
//! signature schemes and 17 extensions in Firefox's order, its three key
//! shares, and its certificate compression offer ([`decompress`]).
//!
//! Seven of those cipher suites, the two FFDHE groups, the two SHA-1 signature
//! schemes and delegated credentials are **advertised only** — on the wire
//! because Firefox sends them, with no implementation behind them. A server
//! that takes one up ends the handshake with an error naming the choice
//! (I2 as amended, §16.5; `transport/refusal_tests.rs`). Nothing is accepted
//! unverified.
//!
//! The config is consumed by [`super::transport`], whose own connector runs the
//! handshake so one client speaks both h2 and http/1.1 by ALPN. No rustls
//! handshake type leaks past that seam.

use std::sync::Arc;

use rustls::client::{ClientHelloShape, KeyShareSelection, KeyShareSelector};
use rustls::crypto::aws_lc_rs::kx_group;
use rustls::crypto::{aws_lc_rs, CryptoProvider, SupportedKxGroup};
use rustls::{ClientConfig, RootCertStore, SupportedCipherSuite};

use super::profile::FIREFOX_153_ESR;

mod decompress;
mod p521;

/// The Mozilla webpki root set (the roots ureq/rustls default to). The tests
/// inject a throwaway CA instead so a local server is reachable with real
/// verification.
pub(crate) fn webpki_roots() -> RootCertStore {
    let mut roots = RootCertStore::empty();
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    roots
}

/// The persona's ClientHello, every list read from the profile.
static SHAPE: ClientHelloShape = ClientHelloShape {
    extension_order: FIREFOX_153_ESR.tls.extension_order,
    cipher_suites: FIREFOX_153_ESR.tls.ciphers,
    groups: FIREFOX_153_ESR.tls.groups,
    signature_schemes: FIREFOX_153_ESR.tls.sig_algs,
    delegated_credentials: FIREFOX_153_ESR.tls.delegated_credentials,
    record_size_limit: Some(FIREFOX_153_ESR.tls.record_size_limit),
    signed_certificate_timestamp: true,
    renegotiation_info: true,
    ech_grease: true,
};

/// The groups frot can negotiate: rustls's four over aws-lc-rs, and secp521r1,
/// frot's own over the same library ([`p521`]).
static IMPLEMENTED_GROUPS: [&dyn SupportedKxGroup; 5] = [
    kx_group::X25519MLKEM768,
    kx_group::X25519,
    kx_group::SECP256R1,
    kx_group::SECP384R1,
    p521::SECP521R1,
];

/// The profile's groups frot implements, in the profile's order (PQ hybrid
/// first). The two FFDHE groups have no implementation: advertised only.
fn firefox_kx_groups() -> Vec<&'static dyn SupportedKxGroup> {
    let implemented = |id: &u16| {
        IMPLEMENTED_GROUPS
            .iter()
            .copied()
            .find(|group| u16::from(group.name()) == *id)
    };
    FIREFOX_153_ESR
        .tls
        .groups
        .iter()
        .filter_map(implemented)
        .collect()
}

/// The profile's cipher suites rustls implements — its nine AEAD suites — in
/// the profile's order. The seven CBC and RSA-key-exchange suites are
/// advertised only.
fn firefox_cipher_suites() -> Vec<SupportedCipherSuite> {
    let implemented = |id: &u16| {
        aws_lc_rs::ALL_CIPHER_SUITES
            .iter()
            .copied()
            .find(|suite| u16::from(suite.suite()) == *id)
    };
    FIREFOX_153_ESR
        .tls
        .ciphers
        .iter()
        .filter_map(implemented)
        .collect()
}

/// Firefox's key shares: one for each of the profile's `key_share_groups`.
#[derive(Debug)]
struct PersonaShares;

impl KeyShareSelector for PersonaShares {
    fn select_key_shares(
        &self,
        _hint: Option<usize>,
        supported: &[&'static dyn SupportedKxGroup],
    ) -> KeyShareSelection {
        let mut selection = KeyShareSelection::new();
        for (index, group) in supported.iter().enumerate() {
            if FIREFOX_153_ESR
                .tls
                .key_share_groups
                .contains(&u16::from(group.name()))
            {
                selection.insert(index);
            }
        }
        selection
    }
}

/// The persona client config over `roots`: an aws-lc-rs provider carrying the
/// suites and groups frot implements, TLS 1.2+1.3, real certificate
/// verification, the persona's ClientHello ([`SHAPE`]), key shares, certificate
/// decompression and ALPN offer (profile `alpn`: `h2, http/1.1`).
pub(crate) fn firefox_client_config(roots: RootCertStore) -> ClientConfig {
    let provider = CryptoProvider {
        cipher_suites: firefox_cipher_suites(),
        kx_groups: firefox_kx_groups(),
        ..aws_lc_rs::default_provider()
    };
    let mut config = ClientConfig::builder_with_provider(Arc::new(provider))
        .with_protocol_versions(&[&rustls::version::TLS13, &rustls::version::TLS12])
        .expect("aws-lc-rs provider supports TLS 1.2 and 1.3")
        .with_root_certificates(roots)
        .with_no_client_auth();
    config.hello_shape = Some(&SHAPE);
    config.kx_selector = &PersonaShares;
    config.cert_decompressors = decompress::FIREFOX.to_vec();
    config.alpn_protocols = FIREFOX_153_ESR
        .alpn
        .iter()
        .map(|p| p.as_bytes().to_vec())
        .collect();
    config
}

#[cfg(test)]
mod handshake_tests;
#[cfg(test)]
mod tests;
