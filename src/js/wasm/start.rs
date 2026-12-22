//! A module's start function, made an ordinary export (`js.md` §26.3).
//!
//! `wasmi` runs a start function inside instantiation, where a call cannot be
//! paused — so a start function that calls a page function, or outruns a fuel
//! slice, could not be served. Rewriting the binary removes the case: the
//! start section is dropped and its function exported under [`NAME`], which
//! the prelude calls through [`super::Wasm::call`] right after instantiating,
//! as the specification orders. One call path; nothing special about starting.

/// The private export name. It never reaches a page: [`super::reflect`] and
/// [`super::link`] leave it out of the export list of a module rewritten
/// here. A module that has a start function *and* already exports this name
/// is refused as a duplicate export — the one module a browser accepts and
/// frot does not for this reason (§26.6).
pub(super) const NAME: &str = "\u{0}start";

const IMPORT: u8 = 2;
const EXPORT: u8 = 7;
const START: u8 = 8;

/// A section: where its header starts, where its payload starts and ends.
#[derive(Clone, Copy)]
struct Section(usize, usize, usize);

/// `wasm` with its start function exported as [`NAME`] and its start section
/// gone, or `None` when it has no start section. Total over any bytes: a
/// malformed binary is left for the validator to refuse.
pub(super) fn export(wasm: &[u8]) -> Option<Vec<u8>> {
    let (exports, start) = find(wasm, START)?;
    let function = &wasm[start.1..start.2];
    let mut entry = leb(NAME.len());
    entry.extend_from_slice(NAME.as_bytes());
    entry.push(0); // a function export
    entry.extend_from_slice(function);
    let (keep, count, rest) = match exports {
        Some(Section(head, body, end)) => {
            let (count, after) = unleb(wasm, body)?;
            (head, count, &wasm[after.min(end)..end])
        }
        None => (start.0, 0, &wasm[..0]),
    };
    let mut payload = leb(count + 1);
    payload.extend_from_slice(rest);
    payload.extend_from_slice(&entry);
    let mut out = wasm[..keep].to_vec();
    out.push(EXPORT);
    out.extend_from_slice(&leb(payload.len()));
    out.extend_from_slice(&payload);
    // Between the two sections there can only be custom sections; keep them.
    out.extend_from_slice(&wasm[exports.map_or(start.0, |s| s.2)..start.0]);
    out.extend_from_slice(&wasm[start.2..]);
    Some(out)
}

/// One export as a module declares it: its name, and its index in the index
/// space of its kind (a function's is the name a page sees it under).
pub(super) type Exported = (String, u32);

/// What a module exports, in the order it declares them — the order a page
/// enumerates them in, which `wasmi` does not keep. For a binary the
/// validator has accepted.
pub(super) fn exports(wasm: &[u8]) -> Vec<Exported> {
    let Some((_, Section(_, body, _))) = find(wasm, EXPORT) else {
        return Vec::new();
    };
    let read = |at| unleb(wasm, at).expect("a validated module");
    let (count, mut at) = read(body);
    let mut exports = Vec::new();
    for _ in 0..count {
        let (len, name) = read(at);
        let text = String::from_utf8_lossy(&wasm[name..name + len]).into_owned();
        // The kind byte, then the index.
        let (index, after) = read(name + len + 1);
        exports.push((text, index as u32));
        at = after;
    }
    exports
}

/// For each import as `wasmi` lists it — functions, then tables, memories and
/// globals — its place in the order the module declares them, which is the
/// order a page sees and is asked for them in. For a validated binary.
pub(super) fn imports(wasm: &[u8]) -> Vec<usize> {
    let Some((_, Section(_, body, _))) = find(wasm, IMPORT) else {
        return Vec::new();
    };
    let read = |at| unleb(wasm, at).expect("a validated module");
    // Past a number whose value does not matter here, however long.
    let skip = |at: usize| at + 1 + wasm[at..].iter().take_while(|b| **b & 0x80 != 0).count();
    // Past limits: a flags byte, a minimum, and a maximum if bit 0 says so.
    let limits = |at: usize| match wasm[at] & 1 {
        0 => skip(at + 1),
        _ => skip(skip(at + 1)),
    };
    let (count, mut at) = read(body);
    let mut kinds = Vec::new();
    for _ in 0..count {
        for _ in 0..2 {
            let (len, name) = read(at);
            at = name + len;
        }
        kinds.push(wasm[at]);
        // The kind byte, then what it imports: a type index; an element type
        // and limits; limits; a value type and a mutability.
        at = match wasm[at] {
            0 => skip(at + 1),
            1 => limits(at + 2),
            2 => limits(at + 1),
            _ => at + 3,
        };
    }
    // The kind bytes count up in `wasmi`'s order, so a stable sort by kind
    // is its listing.
    let mut order: Vec<usize> = (0..kinds.len()).collect();
    order.sort_by_key(|i| kinds[*i]);
    order
}

/// The first section with id `wanted` and the export section before it, if
/// any — `None` when there is no such section.
fn find(wasm: &[u8], wanted: u8) -> Option<(Option<Section>, Section)> {
    let (mut at, mut exports) = (8, None);
    loop {
        let id = *wasm.get(at)?;
        let (size, body) = unleb(wasm, at + 1)?;
        let section = Section(at, body, body.saturating_add(size));
        if section.2 > wasm.len() {
            return None;
        }
        if id == wanted {
            return Some((exports, section));
        }
        if id == EXPORT {
            exports = Some(section);
        }
        at = section.2;
    }
}

/// The unsigned LEB128 number at `at` — no further than the end of `bytes`,
/// which every caller has checked — and where it ends.
fn unleb(bytes: &[u8], at: usize) -> Option<(usize, usize)> {
    let mut value = 0;
    for (i, byte) in bytes[at..].iter().take(5).enumerate() {
        value |= usize::from(byte & 0x7f) << (7 * i);
        if byte & 0x80 == 0 {
            return Some((value, at + i + 1));
        }
    }
    None
}

/// `value` as unsigned LEB128.
fn leb(mut value: usize) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let byte = (value & 0x7f) as u8;
        value >>= 7;
        if value == 0 {
            out.push(byte);
            return out;
        }
        out.push(byte | 0x80);
    }
}
