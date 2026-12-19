//! The TLS byte stream (`bl-51a6`): a rustls connection (synchronous) driven
//! over tokio's [`TcpStream`], so hyper reads and writes plaintext. frot's
//! connector runs it as the client; the loopback test servers run the same
//! stream as the server, so neither side needs `tokio-rustls`.
//!
//! The socket is used through its readiness API (`poll_*_ready` + `try_*`),
//! which turns rustls's blocking-shaped `read_tls`/`write_tls` into a poll
//! without an adapter holding a `Context`. Three moves make the whole stream:
//! [`TlsStream::poll_send`] drains rustls's queued ciphertext to the socket,
//! [`TlsStream::poll_recv`] feeds one socket read into rustls and processes it,
//! and every plaintext write first drains what an earlier one queued — so a
//! write is accepted only into an empty queue, and `flush` sends it.
//!
//! Error shapes follow what `tokio-rustls` gave before it (the error taxonomy
//! in `super::super::classify` reads them): a rejected record is an
//! `InvalidData` io error carrying the rustls cause, an alert describing it is
//! sent on a last-gasp write, an EOF mid-handshake is `UnexpectedEof`
//! "tls handshake eof", and an EOF without `close_notify` after it surfaces
//! rustls's own `UnexpectedEof` to the reader.

use std::future::poll_fn;
use std::io::{self, ErrorKind, IoSlice, Read, Write};
use std::ops::DerefMut;
use std::pin::Pin;
use std::task::{ready, Context, Poll};

use hyper_util::client::legacy::connect::{Connected, Connection};
use rustls::{ConnectionCommon, SideData};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::net::TcpStream;

/// A TLS session (`C` is rustls's client or server connection) over one TCP
/// connection, after its handshake.
pub(crate) struct TlsStream<C> {
    tcp: TcpStream,
    tls: C,
}

/// Run `tls`'s handshake over the already-dialled `tcp`.
pub(crate) async fn handshake<C, D>(tcp: TcpStream, tls: C) -> io::Result<TlsStream<C>>
where
    C: DerefMut<Target = ConnectionCommon<D>>,
    D: SideData,
{
    let mut s = TlsStream { tcp, tls };
    loop {
        poll_fn(|cx| s.poll_send(cx)).await?;
        if !s.tls.is_handshaking() {
            return Ok(s);
        }
        if poll_fn(|cx| s.poll_recv(cx)).await? == 0 {
            return Err(io::Error::new(
                ErrorKind::UnexpectedEof,
                "tls handshake eof",
            ));
        }
    }
}

impl<C: DerefMut<Target = ConnectionCommon<D>>, D: SideData> TlsStream<C> {
    /// Write rustls's queued ciphertext to the socket until none is left.
    fn poll_send(&mut self, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        while self.tls.wants_write() {
            ready!(poll_io(
                || self.tcp.poll_write_ready(cx),
                || self.tls.write_tls(&mut Sock(&self.tcp))
            ))?;
        }
        Poll::Ready(Ok(()))
    }

    /// One socket read into rustls, processed. `Ok(0)` is the socket's EOF.
    fn poll_recv(&mut self, cx: &mut Context<'_>) -> Poll<io::Result<usize>> {
        let n = ready!(poll_io(
            || self.tcp.poll_read_ready(cx),
            || self.tls.read_tls(&mut Sock(&self.tcp))
        ))?;
        Poll::Ready(match self.tls.process_new_packets() {
            Ok(_) => Ok(n),
            Err(e) => {
                // The alert describing `e` is queued; try to send it, but the
                // error the caller sees is `e`'s.
                let _ = self.poll_send(cx);
                Err(io::Error::new(ErrorKind::InvalidData, e))
            }
        })
    }

    /// The protocol ALPN chose — read by the test servers.
    #[cfg(test)]
    pub(crate) fn alpn(&self) -> Option<Vec<u8>> {
        self.tls.alpn_protocol().map(<[u8]>::to_vec)
    }

    /// Drain earlier ciphertext, then hand `buf` to rustls's plaintext writer.
    fn poll_accept(
        &mut self,
        cx: &mut Context<'_>,
        write: impl FnOnce(&mut rustls::Writer<'_>) -> io::Result<usize>,
    ) -> Poll<io::Result<usize>> {
        ready!(self.poll_send(cx))?;
        Poll::Ready(write(&mut self.tls.writer()))
    }
}

/// Wait for socket readiness, then run `op`; a `WouldBlock` from `op` clears
/// the readiness tokio cached, so the loop goes back to waiting.
fn poll_io<T>(
    mut ready: impl FnMut() -> Poll<io::Result<()>>,
    mut op: impl FnMut() -> io::Result<T>,
) -> Poll<io::Result<T>> {
    loop {
        match ready().map(|r| r.and_then(|()| op())) {
            Poll::Ready(Err(e)) if e.kind() == ErrorKind::WouldBlock => {}
            other => return other,
        }
    }
}

/// The socket as the `std::io` reader and writer rustls moves ciphertext with.
struct Sock<'a>(&'a TcpStream);

impl Read for Sock<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.0.try_read(buf)
    }
}

impl Write for Sock<'_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.try_write(buf)
    }

    /// rustls writes its queued records as one vectored write.
    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> io::Result<usize> {
        self.0.try_write_vectored(bufs)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl<C, D> AsyncRead for TlsStream<C>
where
    C: DerefMut<Target = ConnectionCommon<D>> + Unpin,
    D: SideData,
{
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let this = self.get_mut();
        loop {
            match this.tls.reader().read(buf.initialize_unfilled()) {
                Err(e) if e.kind() == ErrorKind::WouldBlock => {
                    ready!(this.poll_recv(cx))?;
                }
                r => return Poll::Ready(r.map(|n| buf.advance(n))),
            }
        }
    }
}

impl<C, D> AsyncWrite for TlsStream<C>
where
    C: DerefMut<Target = ConnectionCommon<D>> + Unpin,
    D: SideData,
{
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        self.get_mut().poll_accept(cx, |w| w.write(buf))
    }

    fn poll_write_vectored(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        bufs: &[IoSlice<'_>],
    ) -> Poll<io::Result<usize>> {
        self.get_mut().poll_accept(cx, |w| w.write_vectored(bufs))
    }

    /// One call's buffers become one run of records, as `tokio-rustls` did.
    fn is_write_vectored(&self) -> bool {
        true
    }

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        self.get_mut().poll_send(cx)
    }

    /// `close_notify`, then the socket's write half.
    fn poll_shutdown(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        let this = self.get_mut();
        this.tls.send_close_notify();
        let sent = ready!(this.poll_send(cx));
        Pin::new(&mut this.tcp)
            .poll_shutdown(cx)
            .map(|shut| sent.and(shut))
    }
}

/// What hyper learns of the connection: the socket's addresses, plus `h2`
/// when ALPN chose it — the one fact that sends hyper down its HTTP/2 path.
impl<C: DerefMut<Target = ConnectionCommon<D>>, D: SideData> Connection for TlsStream<C> {
    fn connected(&self) -> Connected {
        let connected = self.tcp.connected();
        if self.tls.alpn_protocol() == Some(b"h2") {
            connected.negotiated_h2()
        } else {
            connected
        }
    }
}

#[cfg(test)]
mod tests;
