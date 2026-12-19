//! Each decompressor against a stream made by the matching encoder, and
//! against the four ways a stream can be wrong. [`Compress`] is the server
//! half the handshake tests (`../handshake_tests.rs`) compress a certificate
//! with.

use std::io::Write;

use rustls::compress::{CertCompressor, CompressionFailed, CompressionLevel};

use super::*;
use crate::fetch::profile::FIREFOX_153_ESR;

/// A test server's compressor for one algorithm; `corrupt` flips a byte in
/// the middle of what it produces.
#[derive(Debug)]
pub(in crate::fetch::firefox_tls) struct Compress {
    pub(in crate::fetch::firefox_tls) algorithm: Algorithm,
    pub(in crate::fetch::firefox_tls) corrupt: bool,
}

fn compressed(algorithm: Algorithm, input: &[u8]) -> Vec<u8> {
    match algorithm {
        Algorithm::Zlib => {
            let mut zlib = flate2::write::ZlibEncoder::new(Vec::new(), Default::default());
            zlib.write_all(input).unwrap();
            zlib.finish().unwrap()
        }
        Algorithm::Brotli => {
            let mut out = Vec::new();
            brotli::CompressorWriter::new(&mut out, 4096, 5, 22)
                .write_all(input)
                .unwrap();
            out
        }
        _ => ruzstd::encoding::compress_to_vec(input, ruzstd::encoding::CompressionLevel::Fastest),
    }
}

impl CertCompressor for Compress {
    fn compress(
        &self,
        input: Vec<u8>,
        _level: CompressionLevel,
    ) -> Result<Vec<u8>, CompressionFailed> {
        let mut out = compressed(self.algorithm, &input);
        if self.corrupt {
            let middle = out.len() / 2;
            out[middle] ^= 0xff;
            out.truncate(middle + 1);
        }
        Ok(out)
    }

    fn algorithm(&self) -> Algorithm {
        self.algorithm
    }
}

#[test]
fn the_decompressors_are_the_personas_algorithms_in_its_order() {
    let ids: Vec<u16> = FIREFOX.iter().map(|d| u16::from(d.algorithm())).collect();
    assert_eq!(ids, FIREFOX_153_ESR.tls.cert_compression);
}

#[test]
fn each_algorithm_inflates_its_own_stream_to_exactly_the_declared_length() {
    // Long and varied enough that every encoder really compresses it.
    let cert: Vec<u8> = (0..3000u32).map(|i| (i * i % 251) as u8).collect();
    for decompressor in FIREFOX {
        let stream = compressed(decompressor.algorithm(), &cert);
        assert!(stream.len() < cert.len());
        let inflate = |stream: &[u8], declared: usize| {
            let mut out = vec![0; declared];
            decompressor.decompress(stream, &mut out).map(|()| out)
        };
        assert_eq!(inflate(&stream, cert.len()).unwrap(), cert);
        // Declared one short: the stream has a byte left over. One long: it ends early.
        assert!(inflate(&stream, cert.len() - 1).is_err());
        assert!(inflate(&stream, cert.len() + 1).is_err());
        // Cut in half, and not a stream at all.
        assert!(inflate(&stream[..stream.len() / 2], cert.len()).is_err());
        assert!(inflate(&[0xff; 64], cert.len()).is_err());
    }
}
