//! The one pinned persona — the §4.1 table, and nothing else.
//!
//! Split out of `profile.rs` so §4.2's claim is literally true of the tree: a
//! re-pin is an edit to **this file**, and the shapes, derivations and oracles
//! that read it live elsewhere. Nothing here is computed; everything here is a
//! measured fact of Mozilla Firefox 153.0esr.

use super::{BrowserProfile, CivilDate, EchGrease, H2Profile, TlsProfile};

/// The pinned persona: Mozilla Firefox 153.0esr, linux-x86_64 en-US
/// (identity.md §2). Captured 2026-08-11 via Marionette from Gecko's own
/// necko/NSS stack — the re-pin off 140esr, whose line Mozilla ends 2026-09-29.
pub const FIREFOX_153_ESR: BrowserProfile = BrowserProfile {
    name: "Firefox",
    version: "153.0esr",
    major: 153,
    product_sub: "20100101",
    platform: "Linux x86_64",
    window_system: "X11",
    language: "en-US",
    build_id: "20181001000000",
    hardware_concurrency: 8,
    color_depth: 24,
    // A common desktop screen taller than the window (Mark, `bl-ca20`), as the
    // §3.19 rig reports it: headless at 1920×1080, `avail*` == the screen and
    // the window at its top-left corner (identity.md §8).
    screen: [1920, 1080],
    // Measured, not chosen: a fresh profile's tab strip + navigation toolbar.
    // At the persona's own viewport (inner 1280×720) 153.0esr's window is
    // 1280×806; at 1366×768 it is 1366×682 inside (identity.md §3.12, §8).
    chrome_height: 86,
    canvas_seed: 0x_f00d_c0de, // opaque fixed seed; mixed with draws, never raw.
    timer_precision_us: 1_000, // 1 ms — Firefox's reduceTimerPrecision default
    // ESR 153 branched 2026-07-21 and is the current line (`FIREFOX_ESR`
    // `153.7.0esr`, `FIREFOX_ESR_NEXT` empty). Mozilla still publishes **no**
    // EOL for 153, so this is the last 153.x release on its train calendar:
    // 153.27, 2027-09-07, after which the ESR column reads 175.x alone (ESR 175
    // is scheduled to start 2027-06-29). Read 2026-11-17 (`bl-d8f1`) from
    // https://whattrainisitnow.com/api/firefox/calendar/future/ — the horizon
    // of what is published, never an extrapolation (§2). Was 153.11,
    // 2027-01-26. Past it the calendar must be re-read, which is what I8 forces.
    eol: CivilDate {
        year: 2027,
        month: 9,
        day: 7,
    },
    alpn: &["h2", "http/1.1"],
    tls: TlsProfile {
        // 4588=X25519MLKEM768, 29=x25519, 23=secp256r1, 24=secp384r1,
        // 25=secp521r1, 256=ffdhe2048, 257=ffdhe3072.
        groups: &[4588, 29, 23, 24, 25, 256, 257],
        key_share_groups: &[4588, 29, 23],
        // ecdsa_secp256r1_sha256, ecdsa_secp384r1_sha384, ecdsa_secp521r1_sha512,
        // rsa_pss_rsae_sha256/384/512, rsa_pkcs1_sha256/384/512,
        // ecdsa_sha1, rsa_pkcs1_sha1.
        sig_algs: &[
            0x0403, 0x0503, 0x0603, 0x0804, 0x0805, 0x0806, 0x0401, 0x0501, 0x0601, 0x0203, 0x0201,
        ],
        // 16 suites, wire order — the TLS 1.3 trio, then ECDHE AEAD, then the
        // legacy CBC/RSA tail (§4.1). 140esr's `0xc009`
        // (ECDHE_ECDSA_AES_128_CBC_SHA) is **gone** as of this line; §12 pins its
        // absence, which is the whole of the ClientHello delta 140esr → 153esr.
        ciphers: &[
            0x1301, 0x1303, 0x1302, 0xc02b, 0xc02f, 0xcca9, 0xcca8, 0xc02c, 0xc030, 0xc00a, 0xc013,
            0xc014, 0x009c, 0x009d, 0x002f, 0x0035,
        ],
        // 17 extension types, wire order, ECH (65037) last (§4.1).
        extensions: &[
            0, 23, 65281, 10, 11, 35, 16, 5, 34, 18, 51, 43, 13, 45, 28, 27, 65037,
        ],
        // NSS's fixed positions, which also place the two extensions only a
        // later hello carries: early_data (42) after 51, cookie (44) after 13.
        // pre_shared_key (41) is last by RFC 8446 and needs no entry.
        extension_order: &[
            0, 23, 65281, 10, 11, 35, 16, 5, 34, 18, 51, 42, 43, 13, 44, 45, 28, 27, 65037,
        ],
        record_size_limit: 16_385,
        cert_compression: &[1, 2, 3], // zlib, brotli, zstd
        // The rest of §16.1's first-hello table, read off the wire 2026-12-01.
        delegated_credentials: &[0x0403, 0x0503, 0x0603, 0x0203],
        point_formats: &[0], // uncompressed
        psk_modes: &[1],     // psk_dhe_ke
        versions: &[0x0304, 0x0303],
        // HKDF-SHA256; AES-128-GCM or ChaCha20-Poly1305; 32-byte key; 239 bytes.
        ech_grease: EchGrease {
            kdf: 1,
            aeads: &[1, 3],
            enc_len: 32,
            payload_len: 239,
        },
    },
    h2: H2Profile {
        header_table_size: 65_536,
        enable_push: false,
        initial_window_size: 131_072,
        max_frame_size: 16_384,
        connection_window_increment: 12_517_377,
        initial_stream_id: 3,
        pseudo_order: "m,p,a,s",
        priority_weight: 42,
    },
    accept_document: "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8",
    accept_style: "text/css,*/*;q=0.1",
    accept_default: "*/*",
    accept_image: "image/avif,image/webp,image/png,image/svg+xml,image/*;q=0.8,*/*;q=0.5",
};
