//! Uppercasing under `lang=el` (`bl-ee1e`): ICU's Greek uppercasing, which
//! Chrome 158 applies — `<p lang=el style=text-transform:uppercase>άέήίόύώ
//! ΐ</p>` is `ΑΕΗΪΟΫΩ Ϊ`. Accents and breathings go; a dialytika stays, and is
//! added to an `ι`/`υ` whose accent kept it apart from the accented vowel
//! before it; an iota subscript becomes a capital `Ι`; a lone accented `ή`
//! keeps its tonos (`Ή`, "or"). In the order it happens, per letter: look it
//! up ([`LETTERS`]: its base capital and what it carries), absorb the Greek
//! combining marks after it, then write the capital and what survives.

/// Every precomposed Greek letter whose uppercase differs from its plain
/// capital, sorted: `char << 12 | (capital - 0x380) << 5 | flags`. Generated
/// from the Unicode decompositions.
#[rustfmt::skip]
const LETTERS: &[u32] = &[
    0x386225, 0x3882a5, 0x3892e5, 0x38a325, 0x38c3e5, 0x38e4a5, 0x38f525, 0x39032d,
    0x391221, 0x3952a1, 0x3972e1, 0x399321, 0x39f3e1, 0x3a54a1, 0x3a9521, 0x3aa329,
    0x3ab4a9, 0x3ac225, 0x3ad2a5, 0x3ae2e5, 0x3af325, 0x3b04ad, 0x3b1221, 0x3b2240,
    0x3b3260, 0x3b4280, 0x3b52a1, 0x3b62c0, 0x3b72e1, 0x3b8300, 0x3b9321, 0x3ba340,
    0x3bb360, 0x3bc380, 0x3bd3a0, 0x3be3c0, 0x3bf3e1, 0x3c0400, 0x3c1420, 0x3c2460,
    0x3c3460, 0x3c4480, 0x3c54a1, 0x3c64c0, 0x3c74e0, 0x3c8500, 0x3c9521, 0x3ca329,
    0x3cb4a9, 0x3cc3e5, 0x3cd4a5, 0x3ce525, 0x3d0240, 0x3d1300, 0x3d54c0, 0x3d6400,
    0x3f0340, 0x3f1420, 0x3f52a1, 0x1f00231, 0x1f01231, 0x1f02235, 0x1f03235, 0x1f04235,
    0x1f05235, 0x1f06235, 0x1f07235, 0x1f08231, 0x1f09231, 0x1f0a235, 0x1f0b235, 0x1f0c235,
    0x1f0d235, 0x1f0e235, 0x1f0f235, 0x1f102b1, 0x1f112b1, 0x1f122b5, 0x1f132b5, 0x1f142b5,
    0x1f152b5, 0x1f182b1, 0x1f192b1, 0x1f1a2b5, 0x1f1b2b5, 0x1f1c2b5, 0x1f1d2b5, 0x1f202f1,
    0x1f212f1, 0x1f222f5, 0x1f232f5, 0x1f242f5, 0x1f252f5, 0x1f262f5, 0x1f272f5, 0x1f282f1,
    0x1f292f1, 0x1f2a2f5, 0x1f2b2f5, 0x1f2c2f5, 0x1f2d2f5, 0x1f2e2f5, 0x1f2f2f5, 0x1f30331,
    0x1f31331, 0x1f32335, 0x1f33335, 0x1f34335, 0x1f35335, 0x1f36335, 0x1f37335, 0x1f38331,
    0x1f39331, 0x1f3a335, 0x1f3b335, 0x1f3c335, 0x1f3d335, 0x1f3e335, 0x1f3f335, 0x1f403f1,
    0x1f413f1, 0x1f423f5, 0x1f433f5, 0x1f443f5, 0x1f453f5, 0x1f483f1, 0x1f493f1, 0x1f4a3f5,
    0x1f4b3f5, 0x1f4c3f5, 0x1f4d3f5, 0x1f504b1, 0x1f514b1, 0x1f524b5, 0x1f534b5, 0x1f544b5,
    0x1f554b5, 0x1f564b5, 0x1f574b5, 0x1f594b1, 0x1f5b4b5, 0x1f5d4b5, 0x1f5f4b5, 0x1f60531,
    0x1f61531, 0x1f62535, 0x1f63535, 0x1f64535, 0x1f65535, 0x1f66535, 0x1f67535, 0x1f68531,
    0x1f69531, 0x1f6a535, 0x1f6b535, 0x1f6c535, 0x1f6d535, 0x1f6e535, 0x1f6f535, 0x1f70225,
    0x1f71225, 0x1f722a5, 0x1f732a5, 0x1f742e5, 0x1f752e5, 0x1f76325, 0x1f77325, 0x1f783e5,
    0x1f793e5, 0x1f7a4a5, 0x1f7b4a5, 0x1f7c525, 0x1f7d525, 0x1f80233, 0x1f81233, 0x1f82237,
    0x1f83237, 0x1f84237, 0x1f85237, 0x1f86237, 0x1f87237, 0x1f88233, 0x1f89233, 0x1f8a237,
    0x1f8b237, 0x1f8c237, 0x1f8d237, 0x1f8e237, 0x1f8f237, 0x1f902f3, 0x1f912f3, 0x1f922f7,
    0x1f932f7, 0x1f942f7, 0x1f952f7, 0x1f962f7, 0x1f972f7, 0x1f982f3, 0x1f992f3, 0x1f9a2f7,
    0x1f9b2f7, 0x1f9c2f7, 0x1f9d2f7, 0x1f9e2f7, 0x1f9f2f7, 0x1fa0533, 0x1fa1533, 0x1fa2537,
    0x1fa3537, 0x1fa4537, 0x1fa5537, 0x1fa6537, 0x1fa7537, 0x1fa8533, 0x1fa9533, 0x1faa537,
    0x1fab537, 0x1fac537, 0x1fad537, 0x1fae537, 0x1faf537, 0x1fb0231, 0x1fb1231, 0x1fb2227,
    0x1fb3223, 0x1fb4227, 0x1fb6225, 0x1fb7227, 0x1fb8231, 0x1fb9231, 0x1fba225, 0x1fbb225,
    0x1fbc223, 0x1fbe321, 0x1fc22e7, 0x1fc32e3, 0x1fc42e7, 0x1fc62e5, 0x1fc72e7, 0x1fc82a5,
    0x1fc92a5, 0x1fca2e5, 0x1fcb2e5, 0x1fcc2e3, 0x1fd0331, 0x1fd1331, 0x1fd232d, 0x1fd332d,
    0x1fd6325, 0x1fd732d, 0x1fd8331, 0x1fd9331, 0x1fda325, 0x1fdb325, 0x1fe04b1, 0x1fe14b1,
    0x1fe24ad, 0x1fe34ad, 0x1fe4430, 0x1fe5430, 0x1fe64a5, 0x1fe74ad, 0x1fe84b1, 0x1fe94b1,
    0x1fea4a5, 0x1feb4a5, 0x1fec430, 0x1ff2527, 0x1ff3523, 0x1ff4527, 0x1ff6525, 0x1ff7527,
    0x1ff83e5, 0x1ff93e5, 0x1ffa525, 0x1ffb525, 0x1ffc523, 0x2126521,
];

const VOWEL: u8 = 1;
const YPOGEGRAMMENI: u8 = 2;
const ACCENT: u8 = 4;
const DIALYTIKA: u8 = 8;
const OTHER: u8 = 16;

/// `c`'s capital and flags, if it is a Greek letter of [`LETTERS`].
fn letter(c: char) -> Option<(char, u8)> {
    let i = LETTERS
        .binary_search_by_key(&(c as u32), |v| v >> 12)
        .ok()?;
    let v = LETTERS[i];
    char::from_u32(0x380 + ((v >> 5) & 0x7f)).map(|up| (up, (v & 0x1f) as u8))
}

/// What a combining mark after a Greek letter adds to it; 0 for any other.
fn diacritic(c: char) -> u8 {
    match c {
        '\u{300}' | '\u{301}' | '\u{342}' => ACCENT,
        '\u{302}' | '\u{303}' | '\u{304}' | '\u{306}' | '\u{313}' | '\u{314}' | '\u{343}' => OTHER,
        '\u{308}' => DIALYTIKA,
        '\u{344}' => DIALYTIKA | ACCENT,
        '\u{345}' => YPOGEGRAMMENI,
        _ => 0,
    }
}

/// Whether casing looks through `c` (a mark, an apostrophe, a stop).
fn ignorable(c: char) -> bool {
    diacritic(c) != 0
        || matches!(
            c,
            '\u{300}'..='\u{36f}' | '\'' | '\u{2019}' | '.' | ':' | '\u{b7}' | '\u{ad}'
        )
}

fn cased(c: char) -> bool {
    c.is_lowercase() || c.is_uppercase()
}

/// `text` uppercased as Greek. A kept tonos is the precomposed `Ή` (U+0389),
/// as Chrome writes it.
pub fn upper(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let (mut after_cased, mut after_accented) = (false, false);
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        i += 1;
        let Some((mut up, mut flags)) = letter(c) else {
            out.extend(c.to_uppercase());
            after_cased = if ignorable(c) { after_cased } else { cased(c) };
            after_accented = false;
            continue;
        };
        if flags & VOWEL != 0 && after_accented && matches!(up, '\u{399}' | '\u{3a5}') {
            flags |= DIALYTIKA;
        }
        let mut subscripts = usize::from(flags & YPOGEGRAMMENI != 0);
        while let Some(d) = chars.get(i).map(|&m| diacritic(m)).filter(|&d| d != 0) {
            flags |= d;
            subscripts += usize::from(d == YPOGEGRAMMENI);
            i += 1;
        }
        let rest = chars[i..].iter().find(|&&n| !ignorable(n));
        let tonos = up == '\u{397}'
            && flags & ACCENT != 0
            && subscripts == 0
            && !after_cased
            && !rest.is_some_and(|&n| cased(n));
        after_accented = flags & (VOWEL | ACCENT | DIALYTIKA) == VOWEL | ACCENT;
        after_cased = true;
        let dialytika = flags & DIALYTIKA != 0;
        up = match up {
            '\u{399}' if dialytika => '\u{3aa}',
            '\u{3a5}' if dialytika => '\u{3ab}',
            _ if tonos => '\u{389}',
            _ => up,
        };
        out.push(up);
        if dialytika && !matches!(up, '\u{3aa}' | '\u{3ab}') {
            out.push('\u{308}');
        }
        out.extend(std::iter::repeat_n('\u{399}', subscripts));
    }
    out
}
