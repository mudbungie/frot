//! The persona client config against rustls's own server, in memory: the two
//! things `bl-beec` adds are really negotiated. A server whose only group is
//! secp521r1 is answered; a TLS 1.3 server that compresses its certificate
//! with zlib, brotli or zstd is verified as if it had not; a corrupt
//! compressed certificate ends the handshake with rustls's error for it.

use rustls::compress::CertCompressor;
use rustls::crypto::aws_lc_rs::default_provider;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName};
use rustls::{
    CertificateCompressionAlgorithm as Algorithm, ClientConnection, HandshakeKind, NamedGroup,
    PeerMisbehaved, ServerConfig, ServerConnection,
};

use super::decompress::tests::Compress;
use super::*;

fn roots() -> RootCertStore {
    let mut roots = RootCertStore::empty();
    roots
        .add(CertificateDer::from_slice(include_bytes!(
            "testdata/ca.der"
        )))
        .unwrap();
    roots
}

fn server(provider: CryptoProvider, compressors: Vec<&'static dyn CertCompressor>) -> ServerConfig {
    let mut config = ServerConfig::builder_with_provider(Arc::new(provider))
        .with_protocol_versions(&[&rustls::version::TLS13])
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(
            vec![CertificateDer::from_slice(include_bytes!(
                "testdata/leaf.der"
            ))],
            PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(
                include_bytes!("testdata/leaf.key.der").to_vec(),
            )),
        )
        .unwrap();
    config.cert_compressors = compressors;
    config
}

/// Shuttle records between the persona client and `server` until both fall
/// silent or the client refuses something.
fn handshake(server: ServerConfig) -> Result<ClientConnection, rustls::Error> {
    let mut client = ClientConnection::new(
        Arc::new(firefox_client_config(roots())),
        ServerName::try_from("localhost").unwrap(),
    )
    .unwrap();
    let mut server = ServerConnection::new(Arc::new(server)).unwrap();
    loop {
        let (mut to_server, mut to_client) = (Vec::new(), Vec::new());
        while client.wants_write() {
            client.write_tls(&mut to_server).unwrap();
        }
        let mut unread = to_server.as_slice();
        while !unread.is_empty() {
            server.read_tls(&mut unread).unwrap();
            server.process_new_packets().unwrap();
        }
        while server.wants_write() {
            server.write_tls(&mut to_client).unwrap();
        }
        if to_client.is_empty() {
            return Ok(client);
        }
        let mut unread = to_client.as_slice();
        while !unread.is_empty() {
            client.read_tls(&mut unread).unwrap();
            client.process_new_packets()?;
        }
    }
}

#[test]
fn a_server_whose_only_group_is_secp521r1_is_answered() {
    let provider = CryptoProvider {
        kx_groups: vec![p521::SECP521R1],
        ..default_provider()
    };
    let client = handshake(server(provider, Vec::new())).unwrap();
    assert!(!client.is_handshaking());
    // The persona sends no P-521 share, so the server asks for one.
    assert_eq!(
        client.handshake_kind(),
        Some(HandshakeKind::FullWithHelloRetryRequest)
    );
    let group = client.negotiated_key_exchange_group().unwrap();
    assert_eq!(group.name(), NamedGroup::secp521r1);
}

/// A test server's compressors, one per algorithm the persona offers.
const fn compressors(corrupt: bool) -> [Compress; 3] {
    const fn with(algorithm: Algorithm, corrupt: bool) -> Compress {
        Compress { algorithm, corrupt }
    }
    [
        with(Algorithm::Zlib, corrupt),
        with(Algorithm::Brotli, corrupt),
        with(Algorithm::Zstd, corrupt),
    ]
}

#[test]
fn a_certificate_compressed_with_each_offered_algorithm_is_verified() {
    static EACH: [Compress; 3] = compressors(false);
    for compressor in &EACH {
        let client = handshake(server(default_provider(), vec![compressor])).unwrap();
        assert!(!client.is_handshaking());
        assert_eq!(client.handshake_kind(), Some(HandshakeKind::Full));
        assert_eq!(client.peer_certificates().unwrap().len(), 1);
    }
}

#[test]
fn a_corrupt_compressed_certificate_ends_the_handshake_with_rustlss_error() {
    static CORRUPT: [Compress; 3] = compressors(true);
    for compressor in &CORRUPT {
        let err = handshake(server(default_provider(), vec![compressor]))
            .err()
            .unwrap();
        assert_eq!(err, PeerMisbehaved::InvalidCertCompression.into());
    }
}
