//! The persona rustls config: which of the profile's groups and cipher suites
//! have an implementation, in the profile's order, and which key shares a
//! hello carries. The hello's bytes are held to Firefox's in
//! `transport/recorder`; the handshake itself — ALPN-selected h2 and h1
//! fallback against local TLS servers with verification on — is exercised end
//! to end in `transport/tests.rs`.

use super::*;

#[test]
fn kx_groups_are_the_five_implemented_persona_groups_pq_first() {
    // The profile lists seven; the two FFDHE groups are advertised only.
    let groups: Vec<u16> = firefox_kx_groups()
        .iter()
        .map(|g| u16::from(g.name()))
        .collect();
    // X25519MLKEM768 first; secp521r1 (frot's own, `p521`) last.
    assert_eq!(groups, [4588, 29, 23, 24, 25]);
}

#[test]
fn cipher_suites_are_the_nine_implemented_suites_in_profile_order() {
    // The profile lists 16; its first nine are rustls's AEAD suites.
    let suites: Vec<u16> = firefox_cipher_suites()
        .iter()
        .map(|s| u16::from(s.suite()))
        .collect();
    assert_eq!(suites, FIREFOX_153_ESR.tls.ciphers[..9]);
}

#[test]
fn a_key_share_is_selected_for_each_profile_key_share_group() {
    // Positions in the provider's group list: the hybrid, X25519, P-256.
    let selection = PersonaShares.select_key_shares(None, &firefox_kx_groups());
    assert_eq!(selection, KeyShareSelection::new().with(0).with(1).with(2));
    assert_eq!(FIREFOX_153_ESR.tls.key_share_groups, &[4588, 29, 23]);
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
