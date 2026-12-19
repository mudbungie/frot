//! frot's HTTPS connector (`bl-51a6`, identity.md §16.4): dial with hyper-util's
//! `HttpConnector`, run the TLS handshake with the persona `ClientConfig`, and
//! tell hyper whether ALPN chose `h2`. It replaces `hyper-rustls` and
//! `tokio-rustls`, which depend on the crate *named* `rustls` and so could not
//! follow frot onto a renamed fork; this module names rustls only through
//! `rustls::`, which a `package =` rename redirects.
//!
//! Behaviour is the `hyper-rustls` builder frot used (`https_or_http`, all
//! versions): `http://` is a plain socket, `https://` is TLS with the SNI and
//! certificate name taken from the URI host (an IPv6 literal unbracketed), any
//! other scheme is refused before dialling, and the ALPN offer is the one on
//! the config (`h2, http/1.1`, from the profile).

use std::error::Error as StdError;
use std::future::Future;
use std::io::{self, ErrorKind};
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};

use hyper::Uri;
use hyper_util::client::legacy::connect::{Connected, Connection, HttpConnector};
use hyper_util::rt::TokioIo;
use rustls::pki_types::{InvalidDnsNameError, ServerName};
use rustls::{ClientConfig, ClientConnection};
use tokio::io::{AsyncRead, AsyncWrite};
use tower_service::Service;

mod stream;

use stream::handshake;

type BoxError = Box<dyn StdError + Send + Sync>;

/// What a dial yields: the plain socket or the TLS session over it.
pub(super) trait Io: AsyncRead + AsyncWrite + Connection + Send + Unpin {}
impl<T: AsyncRead + AsyncWrite + Connection + Send + Unpin> Io for T {}

impl Connection for Box<dyn Io> {
    fn connected(&self) -> Connected {
        (**self).connected()
    }
}

/// The connector hyper-util's pooled `Client` dials through.
#[derive(Clone)]
pub(super) struct Connector {
    http: HttpConnector,
    tls: Arc<ClientConfig>,
}

impl Connector {
    pub(super) fn new(tls: ClientConfig) -> Self {
        let mut http = HttpConnector::new();
        // The scheme is decided here, not by the dialler.
        http.enforce_http(false);
        Self {
            http,
            tls: Arc::new(tls),
        }
    }
}

impl Service<Uri> for Connector {
    type Response = TokioIo<Box<dyn Io>>;
    type Error = BoxError;
    type Future = Pin<Box<dyn Future<Output = Result<Self::Response, BoxError>> + Send>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), BoxError>> {
        self.http.poll_ready(cx).map_err(Into::into)
    }

    fn call(&mut self, dst: Uri) -> Self::Future {
        let tls = match dst.scheme_str() {
            Some("http") => None,
            Some("https") => match server_name(&dst) {
                Ok(name) => Some((self.tls.clone(), name)),
                Err(e) => return Box::pin(async move { Err(e.into()) }),
            },
            other => {
                let msg = format!("unsupported scheme {}", other.unwrap_or_default());
                return Box::pin(async move { Err(io::Error::other(msg).into()) });
            }
        };
        let dial = self.http.call(dst);
        Box::pin(async move {
            let tcp = dial.await?.into_inner();
            let io: Box<dyn Io> = match tls {
                None => Box::new(tcp),
                Some((config, name)) => {
                    // Errors take `hyper-rustls`'s shape: `tokio-rustls`'s io
                    // error, wrapped once more as `Other`.
                    let tls = ClientConnection::new(config, name)
                        .map_err(|e| io::Error::other(io::Error::new(ErrorKind::InvalidData, e)))?;
                    Box::new(handshake(tcp, tls).await.map_err(io::Error::other)?)
                }
            };
            Ok(TokioIo::new(io))
        })
    }
}

/// The TLS server name for `dst`: its host, an IPv6 literal without brackets.
fn server_name(dst: &Uri) -> Result<ServerName<'static>, InvalidDnsNameError> {
    let host = dst.host().unwrap_or_default();
    let host = host
        .strip_prefix('[')
        .and_then(|h| h.strip_suffix(']'))
        .unwrap_or(host);
    ServerName::try_from(host.to_string())
}

/// The loopback test servers' end: the same stream, run as the server.
#[cfg(test)]
pub(crate) async fn accept(
    tcp: tokio::net::TcpStream,
    config: Arc<rustls::ServerConfig>,
) -> io::Result<stream::TlsStream<rustls::ServerConnection>> {
    handshake(tcp, rustls::ServerConnection::new(config).unwrap()).await
}

#[cfg(test)]
mod tests;
