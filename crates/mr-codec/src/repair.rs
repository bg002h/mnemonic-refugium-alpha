//! The `repair` core (spec §3 "**Error correction**"; plan M2).
//!
//! `mr repair <strings>` is the only verb that corrects; every other verb
//! verifies only ([`crate::codex32::unwrap`]). For each string it refuses a
//! mixed-case string and a data part over 93 symbols before correcting,
//! corrects up to 4 substitutions with md-codec's `decode_regular_errors`,
//! re-verifies the corrected word, and reports every corrected position,
//! numbered **0-indexed from the first symbol after `mr1`** (separators do not
//! count). It is atomic over the set: one string that fails fails the whole
//! call, and no corrected string is returned.
//!
//! [`repair`] is the per-string core (M2): it corrects each string and knows
//! nothing of chunks. **A chunked card** (M8, spec §3: "is atomic over a
//! chunked set") is repaired by [`repair_chunks`]: every string is corrected
//! as [`repair`] does, then the corrected set must pass every framing rule of
//! [`crate::chunked::check_set`] (the chunk-set ids, the counts, more strings
//! than the count, a repeated index, missing indexes, the slices and the
//! content's own chunk-set id), or the whole call fails with no corrected
//! string returned. It does not decode the card: the owner checks it with
//! `mr verify --digest` (spec §3). [`repair_card`] is the verb's entry: one
//! string is a single-string card, two or more are one chunked card, as `md
//! repair` reads its strings (*default*, errata E25).
//!
//! The CLI (M11) maps the result to the spec's exit codes: [`EXIT_CLEAN`] when
//! nothing was corrected, [`EXIT_CORRECTED`] when something was, and
//! [`EXIT_FAILED`] on any error ([`Repair::exit_code`]).

use crate::Error;
use crate::bch::{self, MR_REGULAR_CONST};
use crate::codex32::{self, Parsed};
use md_codec::bch_decode::decode_regular_errors;

/// Substitutions corrected per string at most (spec §3: "corrects up to **4
/// substitutions per string** (the code's t = 4)").
pub const MAX_CORRECTIONS: usize = 4;

/// Exit code when nothing was corrected (spec §3: "exits 0 when nothing was
/// corrected").
pub const EXIT_CLEAN: u8 = 0;
/// Exit code when something was corrected (spec §3: "5 when something was").
pub const EXIT_CORRECTED: u8 = 5;
/// Exit code when the call fails (spec §3: "and 2 when it fails").
pub const EXIT_FAILED: u8 = 2;

/// One corrected character.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Correction {
    /// The string's 0-based index in the caller's list.
    pub string_index: usize,
    /// 0-indexed from the first symbol after `mr1`.
    pub position: usize,
    /// The character as given, in the string's case.
    pub was: char,
    /// The corrected character, in the string's case (the case the corrected
    /// string is printed in).
    pub now: char,
}

/// A successful repair of a whole set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Repair {
    /// Every string, corrected where needed, in the caller's order, with its
    /// separators removed and in the case it was given in (*default*).
    pub strings: Vec<String>,
    /// Every correction, by string then position.
    pub corrections: Vec<Correction>,
}

impl Repair {
    /// Whether anything was corrected.
    pub fn corrected(&self) -> bool {
        !self.corrections.is_empty()
    }

    /// The spec's exit code for this outcome: [`EXIT_CORRECTED`] or
    /// [`EXIT_CLEAN`]. A failed call exits [`EXIT_FAILED`].
    pub fn exit_code(&self) -> u8 {
        if self.corrected() {
            EXIT_CORRECTED
        } else {
            EXIT_CLEAN
        }
    }

    /// The text report (*default*, mirroring `md repair`'s): when anything was
    /// corrected, a `# Repair report` line and one line per corrected string
    /// naming every position with its old and new character; then every
    /// string, one per line.
    pub fn render_text(&self) -> String {
        let mut out = String::new();
        if self.corrected() {
            out.push_str("# Repair report\n");
            for i in 0..self.strings.len() {
                let fixes: Vec<&Correction> = self
                    .corrections
                    .iter()
                    .filter(|c| c.string_index == i)
                    .collect();
                if fixes.is_empty() {
                    continue;
                }
                let n = fixes.len();
                let noun = if n == 1 { "correction" } else { "corrections" };
                let at: Vec<String> = fixes
                    .iter()
                    .map(|c| format!("position {}: '{}' -> '{}'", c.position, c.was, c.now))
                    .collect();
                out.push_str(&format!(
                    "#   mr1 string {i}: {n} {noun} at {}\n",
                    at.join(", ")
                ));
            }
        }
        for s in &self.strings {
            out.push_str(s);
            out.push('\n');
        }
        out
    }
}

/// One `(position, was, now)` symbol substitution.
type Change = (usize, u8, u8);

/// Corrects one string: the corrected string (symbols after `mr1`, and its
/// case) and the substitutions made.
fn repair_one(s: &str) -> Result<(Parsed, Vec<Change>), Error> {
    // Pre-checks before any correction: separators, case, prefix, alphabet,
    // and the 93-symbol bound (β has order 93, so a longer word could alias
    // to a wrong correction).
    let Parsed { symbols, upper } = codex32::parse(s)?;
    let residue = bch::polymod(&symbols) ^ MR_REGULAR_CONST;
    if residue == 0 {
        return Ok((Parsed { symbols, upper }, Vec::new()));
    }
    // decode_regular_errors indexes into the symbols after the prefix, which
    // is exactly the spec's numbering ("0-indexed from the first symbol after
    // `mr1`"), since separators are already gone.
    let (positions, magnitudes) =
        decode_regular_errors(residue, symbols.len()).ok_or(Error::Uncorrectable)?;
    if positions.len() > MAX_CORRECTIONS {
        return Err(Error::Uncorrectable);
    }
    let mut fixed = symbols.clone();
    let mut changes = Vec::with_capacity(positions.len());
    for (&p, &m) in positions.iter().zip(&magnitudes) {
        let was = *fixed.get(p).ok_or(Error::Uncorrectable)?;
        let now = was ^ m;
        // md-codec's magnitudes are non-zero GF(32) elements, so `now` is a
        // different 5-bit symbol.
        debug_assert!(m != 0 && now <= 0x1f, "magnitude {m} at {p}");
        fixed[p] = now;
        changes.push((p, was, now));
    }
    // Re-verify the corrected word (spec §3: "re-verifies the corrected
    // word").
    if !bch::verify(&fixed) {
        return Err(Error::Uncorrectable);
    }
    Ok((
        Parsed {
            symbols: fixed,
            upper,
        },
        changes,
    ))
}

/// Repairs a set of strings, atomically (module doc).
pub fn repair<S: AsRef<str>>(strings: &[S]) -> Result<Repair, Error> {
    if strings.is_empty() {
        return Err(Error::NoStrings);
    }
    let mut out = Vec::with_capacity(strings.len());
    let mut corrections = Vec::new();
    for (index, s) in strings.iter().enumerate() {
        let (fixed, changes) = repair_one(s.as_ref()).map_err(|error| Error::InString {
            index,
            error: Box::new(error),
        })?;
        corrections.extend(changes.into_iter().map(|(position, was, now)| Correction {
            string_index: index,
            position,
            was: codex32::symbol_char(was, fixed.upper),
            now: codex32::symbol_char(now, fixed.upper),
        }));
        out.push(codex32::render(&fixed.symbols, fixed.upper));
    }
    Ok(Repair {
        strings: out,
        corrections,
    })
}

/// Repairs a chunked card atomically (module doc): [`repair`] on every
/// string, then [`crate::chunked::check_set`] on the corrected strings. Any
/// failure fails the whole call, and no string is returned. Refuses fewer
/// than two strings; names split groups and a single-string card among the
/// chunks (errata E51 "fix-list Minors and Nits").
pub fn repair_chunks<S: AsRef<str>>(strings: &[S]) -> Result<Repair, Error> {
    match strings.len() {
        0 => return Err(Error::NoStrings),
        1 => return Err(Error::ChunkSetTooSmall),
        _ => {}
    }
    crate::chunked::check_not_split(strings)?;
    let r = repair(strings)?;
    crate::chunked::check_set(&r.strings)
        .map_err(|e| crate::chunked::name_single_card(&r.strings, e))?;
    Ok(r)
}

/// `mr repair <strings>` (module doc): one string is repaired as a
/// single-string card ([`repair`]), two or more as one chunked card
/// ([`repair_chunks`]).
pub fn repair_card<S: AsRef<str>>(strings: &[S]) -> Result<Repair, Error> {
    if strings.len() >= 2 {
        repair_chunks(strings)
    } else {
        repair(strings)
    }
}
