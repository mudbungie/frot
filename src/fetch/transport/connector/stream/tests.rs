//! The TLS stream against itself run as the server, over loopback: the paths
//! hyper's happy-path exchanges never take — a peer that resets, a socket
//! that fills, an EOF without `close_notify` — plus the `std::io` methods
//! rustls never calls.

use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use rustls::pki_types::ServerName;
use rustls::{ClientConnection, ServerConnection};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use super::*;
use crate::fetch::firefox_tls::firefox_client_config;
use crate::fetch::transport::accept;
use crate::fetch::transport::tests::{server_config, test_roots};

type Client = TlsStream<ClientConnection>;
type Server = TlsStream<ServerConnection>;

fn run<F: Future>(f: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(f)
}

/// A dialled socket and the listener's end of it, before any TLS.
async fn sockets() -> (TcpStream, TcpStream) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let client = TcpStream::connect(listener.local_addr().unwrap())
        .await
        .unwrap();
    (client, listener.accept().await.unwrap().0)
}

fn client_session() -> ClientConnection {
    let config = Arc::new(firefox_client_config(test_roots()));
    ClientConnection::new(config, ServerName::try_from("localhost").unwrap()).unwrap()
}

/// Both ends after their handshakes; `server_tcp` may be tuned before its own.
async fn pair(tune: fn(&TcpStream)) -> (Client, Server) {
    let (client, server) = sockets().await;
    tune(&server);
    let server = tokio::spawn(accept(server, server_config(vec![])));
    let client = handshake(client, client_session()).await.unwrap();
    (client, server.await.unwrap().unwrap())
}

/// Close with an RST instead of a FIN once the stream holding it is dropped.
fn rst_on_drop(tcp: &TcpStream) {
    tcp.set_zero_linger().unwrap();
}

#[test]
fn plaintext_round_trips_and_close_notify_reads_as_eof() {
    run(async {
        let (mut client, mut server) = pair(|_| {}).await;
        client.write_all(b"ping").await.unwrap();
        client.flush().await.unwrap();
        let mut got = [0u8; 4];
        server.read_exact(&mut got).await.unwrap();
        assert_eq!(&got, b"ping");
        server.shutdown().await.unwrap();
        // The close_notify is a clean end: zero bytes, not an error.
        assert_eq!(client.read(&mut got).await.unwrap(), 0);
        client.shutdown().await.unwrap();
        assert!(client.is_write_vectored());
    });
}

#[test]
fn an_eof_without_close_notify_is_unexpected() {
    run(async {
        let (mut client, server) = pair(|_| {}).await;
        drop(server);
        let e = client.read(&mut [0u8; 8]).await.unwrap_err();
        assert_eq!(e.kind(), ErrorKind::UnexpectedEof);
    });
}

#[test]
fn a_reset_peer_fails_the_next_read_and_the_next_send() {
    run(async {
        let (mut client, server) = pair(rst_on_drop).await;
        drop(server);
        tokio::time::sleep(Duration::from_millis(50)).await;
        assert!(client.read(&mut [0u8; 8]).await.is_err());
        // The first write is only queued in rustls; the second has to send it.
        assert_eq!(client.write(b"a").await.unwrap(), 1);
        assert!(client.write(b"b").await.is_err());
    });
}

#[test]
fn a_reset_before_the_hello_fails_the_handshake() {
    run(async {
        let (client, server) = sockets().await;
        rst_on_drop(&server);
        drop(server);
        tokio::time::sleep(Duration::from_millis(50)).await;
        assert!(handshake(client, client_session()).await.is_err());
    });
}

#[test]
fn a_full_socket_holds_writes_and_shutdown_pending() {
    run(async {
        // The server never reads, so the socket fills and the writer must wait.
        let (mut client, _server) = pair(|_| {}).await;
        let chunk = vec![0u8; 1 << 16];
        let once = |c: &mut Client, cx: &mut Context<'_>| {
            Poll::Ready(Pin::new(c).poll_write(cx, &chunk).map(Result::unwrap))
        };
        while poll_fn(|cx| once(&mut client, cx)).await.is_ready() {}
        let shut = poll_fn(|cx| Poll::Ready(Pin::new(&mut client).poll_shutdown(cx))).await;
        assert!(shut.is_pending());
    });
}

#[test]
fn the_socket_adapter_writes_and_flushes_like_std() {
    run(async {
        let (client, mut server) = sockets().await;
        let mut sock = Sock(&client);
        sock.flush().unwrap();
        // Readiness is fresh, so one byte goes straight out.
        assert_eq!(sock.write(b"x").unwrap(), 1);
        let mut got = [0u8; 1];
        server.read_exact(&mut got).await.unwrap();
        assert_eq!(&got, b"x");
    });
}
