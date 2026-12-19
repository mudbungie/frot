//! The persona rustls config: kx-group order (with the residual groups
//! filtered), cipher order and certificate decompressors. ALPN and the handshake itself — ALPN-selected h2
//! and h1 fallback against local TLS servers with verification on — are
//! exercised end to end in `transport/tests.rs`.

use super::*;

#[test]
fn kx_groups_are_the_five_reachable_persona_groups_pq_first() {
    // The profile lists seven; frot negotiates five (the two FFDHE groups are
    // declared residuals). One call exercises every match arm because each
    // listed group hits exactly one.
    let groups: Vec<u16> = firefox_kx_groups()
        .iter()
        .map(|g| u16::from(g.name()))
        .collect();
    // X25519MLKEM768 first; secp521r1 (frot's own, `p521`) last.
    assert_eq!(groups, [4588, 29, 23, 24, 25]);
}

#[test]
fn cipher_suites_are_the_nine_aead_suites_tls13_first() {
    let suites = firefox_cipher_suites();
    assert_eq!(suites.len(), 9);
    assert_eq!(
        suites[0].suite(),
        rustls::CipherSuite::TLS13_AES_128_GCM_SHA256
    );
}

#[test]
fn client_config_offers_the_persona_alpn() {
    // frot's connector sends the config's ALPN offer as is, so the config
    // carries the persona's, in order.
    let config = firefox_client_config(webpki_roots());
    assert_eq!(
        config.alpn_protocols,
        [b"h2".to_vec(), b"http/1.1".to_vec()]
    );
}
