//! The connector's refusals — each decided before or right after the dial,
//! where no HTTP exchange can reach them — and the IPv6 server name. The
//! happy paths (plain `http://`, TLS with h2 or http/1.1) are the transport
//! oracle's, in `transport/tests.rs`.

use std::net::TcpListener;

use super::*;
use crate::fetch::firefox_tls::{firefox_client_config, webpki_roots};

fn dial(config: ClientConfig, uri: &str) -> BoxError {
    let mut connector = Connector::new(config);
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    rt.block_on(connector.call(uri.parse().unwrap()))
        .err()
        .unwrap()
}

#[test]
fn a_scheme_other_than_http_or_https_is_refused_before_dialling() {
    // Port 1 refuses; the message proves the dial never happened.
    let e = dial(firefox_client_config(webpki_roots()), "ftp://127.0.0.1:1/");
    assert_eq!(e.to_string(), "unsupported scheme ftp");
}

#[test]
fn a_host_rustls_cannot_name_is_refused_before_dialling() {
    let e = dial(firefox_client_config(webpki_roots()), "https://a..b:1/");
    assert!(e.downcast_ref::<InvalidDnsNameError>().is_some(), "{e}");
}

#[test]
fn an_ipv6_literal_is_named_without_its_brackets() {
    let uri = "https://[::1]:8443/".parse().unwrap();
    assert_eq!(
        server_name(&uri).unwrap(),
        ServerName::try_from("::1").unwrap()
    );
}

#[test]
fn a_config_rustls_cannot_open_a_session_with_fails_after_the_dial() {
    // A listening socket completes the TCP handshake from its backlog; rustls
    // then refuses a fragment size below its minimum.
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let mut config = firefox_client_config(webpki_roots());
    config.max_fragment_size = Some(1);
    let e = dial(config, &format!("https://127.0.0.1:{port}/"));
    let io = e.downcast_ref::<io::Error>().unwrap();
    assert_eq!(io.kind(), ErrorKind::Other);
    assert!(e.to_string().contains("fragment"), "{e}");
}
