//! Certificate decompression (RFC 8879) for the three algorithms Firefox
//! offers, in its order: zlib, brotli, zstd (`bl-beec`, identity.md §16.2).
//! Offering them puts extension 27 on the wire; a server that takes one up
//! (all five Meta sites of the §16 survey answer with zstd) sends its
//! certificate compressed, and these inflate it. The decoders are the ones the
//! body decoder already links, plus `ruzstd` (Mark, 2026-12-18, `bl-97c8`).

use std::io::Read;

use rustls::compress::{CertDecompressor, DecompressionFailed};
use rustls::CertificateCompressionAlgorithm as Algorithm;

/// The decompressors in the order the persona lists their algorithms
/// (`profile::pin`: `cert_compression`; `tests.rs` holds the two equal).
pub(super) static FIREFOX: [&dyn CertDecompressor; 3] = [&Zlib, &Brotli, &Zstd];

#[derive(Debug)]
struct Zlib;

#[derive(Debug)]
struct Brotli;

#[derive(Debug)]
struct Zstd;

impl CertDecompressor for Zlib {
    fn decompress(&self, input: &[u8], output: &mut [u8]) -> Result<(), DecompressionFailed> {
        exactly(flate2::read::ZlibDecoder::new(input), output)
    }

    fn algorithm(&self) -> Algorithm {
        Algorithm::Zlib
    }
}

impl CertDecompressor for Brotli {
    fn decompress(&self, input: &[u8], output: &mut [u8]) -> Result<(), DecompressionFailed> {
        exactly(brotli::Decompressor::new(input, 4096), output)
    }

    fn algorithm(&self) -> Algorithm {
        Algorithm::Brotli
    }
}

impl CertDecompressor for Zstd {
    fn decompress(&self, input: &[u8], output: &mut [u8]) -> Result<(), DecompressionFailed> {
        let frame =
            ruzstd::decoding::StreamingDecoder::new(input).map_err(|_| DecompressionFailed)?;
        exactly(frame, output)
    }

    fn algorithm(&self) -> Algorithm {
        Algorithm::Zstd
    }
}

/// Fill `output` from `stream`, which must then be at its end: rustls sized
/// `output` to the length the server declared, and a stream that yields fewer
/// or more bytes than that is a failure (RFC 8879 §4).
fn exactly(mut stream: impl Read, output: &mut [u8]) -> Result<(), DecompressionFailed> {
    stream.read_exact(output).map_err(|_| DecompressionFailed)?;
    match stream.read(&mut [0]) {
        Ok(0) => Ok(()),
        _ => Err(DecompressionFailed),
    }
}

#[cfg(test)]
pub(super) mod tests;
