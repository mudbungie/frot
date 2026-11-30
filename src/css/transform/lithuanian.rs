//! Casing under `lang=lt` (`bl-ee1e`): Unicode's SpecialCasing for
//! Lithuanian, which Chrome 158 applies. A soft-dotted `i`/`j`/`į` keeps its
//! dot under an accent by spelling it (U+0307): lowercase `Ì`, `Í`, `Ĩ` are
//! `i̇̀`, `i̇́`, `i̇̃`, and `I`, `J`, `Į` gain the dot before another mark above;
//! uppercase drops a U+0307 that follows a soft-dotted letter (`i̇ j̇` is
//! `I J`).

const DOT: char = '\u{307}';

/// Whether `c` is a combining mark above: the combining diacritics block
/// less its marks below (U+0316–U+0333), close enough to canonical class
/// 230 for the letters this tailoring touches.
fn above(c: char) -> bool {
    let c = c as u32;
    (0x300..=0x36f).contains(&c) && !(0x316..=0x333).contains(&c)
}

fn soft_dotted(c: char) -> bool {
    matches!(
        c,
        'i' | 'j' | '\u{12f}' | '\u{268}' | '\u{29d}' | '\u{456}' | '\u{458}'
    )
}

pub fn upper(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut prev = ' ';
    for c in text.chars() {
        // A mark below sits between the letter and its dot without parting them.
        if c != DOT || !soft_dotted(prev) {
            out.extend(c.to_uppercase());
        }
        if !matches!(c, '\u{316}'..='\u{333}') {
            prev = c;
        }
    }
    out
}

pub fn lower(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    for (k, &c) in chars.iter().enumerate() {
        let dotted = chars.get(k + 1).is_some_and(|&n| above(n));
        match c {
            'I' | 'J' | '\u{12e}' if dotted => {
                out.extend([c.to_lowercase().next().unwrap_or(c), DOT])
            }
            '\u{cc}' => out.push_str("i\u{307}\u{300}"),
            '\u{cd}' => out.push_str("i\u{307}\u{301}"),
            '\u{128}' => out.push_str("i\u{307}\u{303}"),
            c => out.extend(c.to_lowercase()),
        }
    }
    out
}
