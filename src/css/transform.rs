//! `text-transform` (`bl-e48d`): the case a run of text is painted in, which
//! is the case Chrome's `innerText` and its accessible names carry. Inherited;
//! the UA sheet resets it to `none` on `<input>`, `<textarea>`, `<select>` and
//! `<button>`. Only rendered text is transformed — never an attribute (`alt`,
//! `title`, `aria-label`, a control's `value`). Measured in Chrome 158 on the
//! `transform` fixture.
//!
//! Capitalization follows Chrome rather than a word-break table: a letter is
//! capitalized unless the character before it *in the line* — across element
//! boundaries, so `x<span>yz</span>` keeps `yz` — is a letter, a digit, an
//! apostrophe, an underscore or a middle dot. `o'neil` is `O'neil`, `x.y` is
//! `X.Y`, `3rd` is `3rd`, and a combining mark continues the word. A block,
//! an atomic inline or a replaced element starts a fresh line context; after
//! an atomic inline the line goes on from its last character
//! (`<span style="display:inline-block">ab</span>cd` is `Abcd`, `bl-f058`).
//! A capitalized letter takes its titlecase form when that is a single
//! character (`ǆ` → `ǅ`, `ᾳ` → `ᾼ`, `ß` stays `ß`).
//!
//! `math-auto` — the UA's value on a `<mi>` (not one with `mathvariant=
//! normal`) — paints a text node of exactly one letter in its mathematical
//! italic form: `<mi>x</mi>` is `𝑥`, `<mi><span>z</span></mi>` `𝑧`, while
//! `<mi>sin</mi>`, `<mi> y </mi>` and `<mi>1</mi>` stay (Chrome 158,
//! `bl-9b22`).
//!
//! `math-auto` — the UA's value on a `<mi>` (not one with `mathvariant=
//! normal`) — paints a text node of exactly one letter in its mathematical
//! italic form: `<mi>x</mi>` is `𝑥`, `<mi><span>z</span></mi>` `𝑧`, while
//! `<mi>sin</mi>`, `<mi> y </mi>` and `<mi>1</mi>` stay (Chrome 158,
//! `bl-9b22`).
//!
//! The `lang` that tailors casing is honoured for Turkish and Azeri
//! (`istanbul` → `İSTANBUL`, `IŞIK` → `ışık`), Greek uppercase ([`greek`])
//! and Lithuanian ([`lithuanian`], `bl-ee1e`); Dutch has no tailoring in
//! Chrome (`ijsland` capitalizes to `Ijsland`). `full-width` and
//! `full-size-kana` are valid and change nothing Chrome reports.

use crate::dom::Element;

mod greek;
mod lithuanian;

/// The languages whose casing Chrome tailors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    Other,
    Turkic,
    Greek,
    Lithuanian,
}

impl Lang {
    /// The tailoring a `lang` attribute names, by its primary subtag.
    fn of(lang: &str) -> Lang {
        let primary = lang.split(['-', '_']).next().unwrap_or_default();
        match primary.to_ascii_lowercase().as_str() {
            "tr" | "az" => Lang::Turkic,
            "el" => Lang::Greek,
            "lt" => Lang::Lithuanian,
            _ => Lang::Other,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Case {
    #[default]
    None,
    Upper,
    Lower,
    Capitalize,
    /// `math-auto`: a text of one letter is painted in its mathematical
    /// italic form ([`italic`]).
    MathAuto,
}

/// The computed `text-transform`, with the one piece of `lang` casing needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TextTransform {
    pub case: Case,
    pub lang: Lang,
}

/// The tags the UA sheet gives `text-transform: none`.
const UA_NONE: &[&str] = &["input", "textarea", "select", "button"];

impl TextTransform {
    /// The element's computed value: `winner` is its declarations' values,
    /// most important first, and the first valid one decides; with none, the
    /// UA's, else the parent's.
    pub fn of<'a>(
        winners: impl Iterator<Item = &'a str>,
        el: &Element,
        parent: TextTransform,
    ) -> TextTransform {
        let normal = || {
            el.attr("mathvariant")
                .is_some_and(|v| v.eq_ignore_ascii_case("normal"))
        };
        let ua = match el.name.as_str() {
            n if UA_NONE.contains(&n) => Case::None,
            "mi" if normal() => Case::None,
            "mi" => Case::MathAuto,
            _ => parent.case,
        };
        let lang = el.attr("lang").map_or(parent.lang, Lang::of);
        let mut winners = winners;
        let case = winners
            .find_map(|v| parse(v, parent.case, ua))
            .unwrap_or(ua);
        TextTransform { case, lang }
    }

    /// A pseudo-element's value: its own declarations, else its element's.
    pub fn pseudo<'a>(self, winners: impl Iterator<Item = &'a str>) -> TextTransform {
        let mut winners = winners;
        let case = winners
            .find_map(|v| parse(v, self.case, self.case))
            .unwrap_or(self.case);
        TextTransform { case, ..self }
    }

    /// `text` as painted, `None` when the transform leaves it alone. `prev` is
    /// the character before it in the line (a space at a line's start); it is
    /// advanced past `text` whatever the case.
    pub fn apply(self, text: &str, prev: &mut char) -> Option<String> {
        let out = match self.case {
            Case::None => None,
            Case::Upper => Some(match self.lang {
                Lang::Greek => greek::upper(text),
                Lang::Lithuanian => lithuanian::upper(text),
                _ => text.chars().map(|c| self.upper(c)).collect(),
            }),
            Case::Lower => Some(self.lower(text)),
            Case::Capitalize => Some(self.capitalize(text, *prev)),
            Case::MathAuto => {
                let mut chars = text.chars();
                match (chars.next().and_then(italic), chars.next()) {
                    (Some(c), None) => Some(c.to_string()),
                    _ => None,
                }
            }
        };
        *prev = text.chars().last().unwrap_or(*prev);
        out
    }

    fn upper(self, c: char) -> String {
        match c {
            'i' if self.lang == Lang::Turkic => "\u{130}".into(),
            c => c.to_uppercase().collect(),
        }
    }

    fn lower(self, text: &str) -> String {
        match self.lang {
            Lang::Turkic => text
                .replace('I', "\u{131}")
                .replace('\u{130}', "i")
                .to_lowercase(),
            Lang::Lithuanian => lithuanian::lower(text),
            _ => text.to_lowercase(),
        }
    }

    fn capitalize(self, text: &str, mut prev: char) -> String {
        let mut out = String::with_capacity(text.len());
        for c in text.chars() {
            match in_word(prev) {
                true => out.push(c),
                false => out.push(self.title(c)),
            }
            prev = c;
        }
        out
    }

    /// The titlecase of `c`: the four Latin digraphs have a form of their
    /// own; otherwise the uppercase, when it is one character.
    fn title(self, c: char) -> char {
        match c {
            '\u{1c4}'..='\u{1c6}' => '\u{1c5}',
            '\u{1c7}'..='\u{1c9}' => '\u{1c8}',
            '\u{1ca}'..='\u{1cc}' => '\u{1cb}',
            '\u{1f1}'..='\u{1f3}' => '\u{1f2}',
            // Greek with ypogegrammeni: the titlecase is the prosgegrammeni
            // form, one character, where the uppercase is two (`bl-f058`).
            '\u{1f80}'..='\u{1f87}' | '\u{1f90}'..='\u{1f97}' | '\u{1fa0}'..='\u{1fa7}' => {
                char::from_u32(c as u32 + 8).unwrap_or(c)
            }
            '\u{1fb3}' => '\u{1fbc}',
            '\u{1fc3}' => '\u{1fcc}',
            '\u{1ff3}' => '\u{1ffc}',
            c => {
                let up = self.upper(c);
                let mut chars = up.chars();
                match (chars.next(), chars.next()) {
                    (Some(u), None) => u,
                    _ => c,
                }
            }
        }
    }
}

/// The Mathematical Italic form of a letter (Unicode's Mathematical
/// Alphanumeric Symbols block), as Chrome 158 paints a one-letter `<mi>`:
/// Latin and Greek letters, dotless `ı` and `ȷ`, and the Greek symbol
/// variants; the italic `h` is the older U+210E. Anything else has none.
fn italic(c: char) -> Option<char> {
    let at = |base: u32, from: char| char::from_u32(base + (c as u32 - from as u32));
    match c {
        'h' => Some('\u{210e}'),
        'A'..='Z' => at(0x1d434, 'A'),
        'a'..='z' => at(0x1d44e, 'a'),
        '\u{131}' => Some('\u{1d6a4}'),
        '\u{237}' => Some('\u{1d6a5}'),
        '\u{391}'..='\u{3a9}' if c != '\u{3a2}' => at(0x1d6e2, '\u{391}'),
        '\u{3f4}' => Some('\u{1d6f3}'),
        '\u{2207}' => Some('\u{1d6fb}'),
        '\u{3b1}'..='\u{3c9}' => at(0x1d6fc, '\u{3b1}'),
        _ => "\u{2202}\u{3f5}\u{3d1}\u{3f0}\u{3d5}\u{3f1}\u{3d6}"
            .chars()
            .position(|v| v == c)
            .and_then(|i| char::from_u32(0x1d715 + i as u32)),
    }
}

/// Whether a letter after `c` continues `c`'s word (module docs).
/// A combining mark continues its letter's word: capitalize `e\u{301}b` is
/// `E\u{301}b` (`bl-f058`).
fn in_word(c: char) -> bool {
    c.is_alphanumeric()
        || matches!(c, '\'' | '\u{2019}' | '_' | '\u{b7}' | '\u{2027}')
        || matches!(c, '\u{300}'..='\u{36f}' | '\u{1ab0}'..='\u{1aff}' | '\u{1dc0}'..='\u{1dff}')
        || matches!(c, '\u{20d0}'..='\u{20ff}' | '\u{fe20}'..='\u{fe2f}')
}

/// One `text-transform` value: `None` when Chrome would drop the declaration.
/// `inherit` and `unset` take the parent's case, `revert` the UA's.
fn parse(value: &str, parent: Case, ua: Case) -> Option<Case> {
    let value = value.trim().to_ascii_lowercase();
    match value.as_str() {
        "inherit" | "unset" => return Some(parent),
        "revert" | "revert-layer" => return Some(ua),
        "initial" => return Some(Case::None),
        _ => {}
    }
    let (mut case, mut seen) = (None, false);
    for token in value.split_ascii_whitespace() {
        seen = true;
        let next = match token {
            "none" => Case::None,
            "uppercase" => Case::Upper,
            "lowercase" => Case::Lower,
            "capitalize" => Case::Capitalize,
            "math-auto" => Case::MathAuto,
            "full-width" | "full-size-kana" => continue,
            _ => return None,
        };
        if case.replace(next).is_some() {
            return None;
        }
    }
    seen.then(|| case.unwrap_or_default())
}

#[cfg(test)]
mod tests;

#[cfg(test)]
#[path = "transform/greek_tests.rs"]
mod greek_tests;
