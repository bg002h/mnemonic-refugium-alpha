//! `mr repair <mr1 strings>` (spec §3 string layer, §7): corrects up to 4
//! substitutions per string, atomically over a chunk set, printing every
//! corrected position; exits 0, 5 or 2 (spec §3).
//!
//! After a repair it reads the strings as `decode` would (errata E51 item
//! 12): a card gets its set id and digest and the next step, `mr verify
//! --digest` (spec §3 L4028-4029); strings that pass the checksum but are
//! no card are said to be so, and a lone chunk is named with the chunks
//! missing. The exit code stays the checksum's (spec §3 L4026-4027: its
//! vector corrects to a string that is no card and exits 5).

use mr_codec::Network;

use crate::common::{Failure, Report};
use crate::exit_codes;

/// Runs `repair`.
pub fn run(strings: &[String], network: Network, r: &mut Report) -> Result<u8, Failure> {
    // A chunked card given in one quoted value is split into its strings,
    // as every other verb reads it (errata E54 R4-7 (b); journey J2 F3).
    let strings = crate::common::card_strings(strings);
    let strings = strings.as_slice();
    if let Some(f) = crate::common::lone_mr1(strings) {
        return Err(Failure {
            code: exit_codes::REPAIR_FAILED,
            ..f
        });
    }
    let rep = mr_codec::repair::repair_card(strings).map_err(|e| {
        let mut text = own_text(&e);
        // The length a character left out or added is counted against (spec
        // §3 `repair`, journeys round 6 fix-list items, item 3).
        if let Some(n) = crate::common::refused_length(strings, &e, |e| {
            matches!(e, mr_codec::Error::Uncorrectable)
        }) {
            text.push_str(&format!(
                "; the string has {n} characters, `mr1` included: compare them with {}",
                crate::common::KIT_LENGTH_POINTER
            ));
        }
        // The string layer's length refusals gain the tails every reader's
        // do (spec §3 *Card length*, item 5 (a)).
        if let Some(tail) = crate::common::length_tail(strings, &e) {
            text.push_str(&tail);
        }
        text.push_str(&crate::common::chunk_tail(strings, &e));
        Failure {
            code: exit_codes::REPAIR_FAILED,
            ..Failure::fail(text)
        }
    })?;
    crate::out::Sink::stdout().text(format_args!("{}", rep.render_text()));
    let given = crate::common::network_given();
    // Where 0 is (spec §3: positions are 0-indexed after `mr1`; errata E52
    // R2-S7). The report on stdout is the pinned vector text, so the note is
    // on stderr.
    if rep.corrected() {
        r.trailer.push(
            "note: string numbers and positions count from 0; a position is a character after the `mr1`"
                .to_owned(),
        );
    }
    r.trailer.extend(card_check(&rep, network, given));
    Ok(if rep.corrected() {
        exit_codes::REPAIR_CORRECTED
    } else {
        exit_codes::REPAIR_CLEAN
    })
}

/// What the repaired strings are, as stderr lines (errata E51 item 12): a
/// card (its set id, digest and next step), one chunk of a chunked card, or
/// no card. The card is read without the network check, which `repair` has
/// no use for; the command printed carries `--network` as typed, else a
/// placeholder.
fn card_check(rep: &mr_codec::repair::Repair, network: Network, given: bool) -> Vec<String> {
    let fixed = rep.corrected();
    match mr_codec::chunked::decode_strings(&rep.strings, network) {
        Ok(card) => {
            // Placeholders in capitals, never `<…>`: pasted unedited, `<`
            // is a redirection in every shell (errata E51, the wallet
            // placeholder).
            let (net, say) = if given {
                (network.to_string(), "")
            } else {
                (
                    "NETWORK".to_owned(),
                    "NETWORK the card's network (as `--network` takes it), ",
                )
            };
            vec![
                format!(
                    "the {}card decodes: set id {}, card digest {}",
                    if fixed { "repaired " } else { "" },
                    card.set_id().to_hex(),
                    card.digest().to_hex()
                ),
                format!(
                    "next: check it against the digest recorded for this card{}: `mr verify {} --network {net} --digest DIGEST`, {say}DIGEST the card digest recorded for it",
                    if fixed {
                        ", then engrave the corrected characters"
                    } else {
                        ""
                    },
                    rep.strings.join(" ")
                ),
            ]
        }
        Err(mr_codec::Error::LoneChunk { index, count }) => {
            let missing: Vec<u8> = (0..count).filter(|i| *i != index).collect();
            let (noun, verb) = if missing.len() == 1 {
                ("chunk", "is")
            } else {
                ("chunks", "are")
            };
            vec![format!(
                "warning: this string is chunk {index} of a {count}-chunk card (chunks are numbered from 0), not a card on its own: {noun} {} {verb} missing; give all {count} chunks to one `mr repair` call",
                runs(&missing)
            )]
        }
        Err(e) => {
            let one = rep.strings.len() == 1;
            let what = match (one, fixed) {
                (true, true) => "the corrected string passes",
                (true, false) => "the string passes",
                (false, true) => "the corrected strings pass",
                (false, false) => "the strings pass",
            };
            // A card whose purpose field does not read as 270028 is a
            // pre-release card or a damaged one, never an engraving to
            // check: the refusal says to re-mint it (errata E55 R5-3).
            // A header that ends inside the purpose number field is the third
            // form of it (errata E56 "Nits batch B"; journey J7 N-6).
            let truncated = matches!(
                e,
                mr_codec::Error::HeaderTruncated(mr_codec::header::PURPOSE_FIELD)
            );
            let pre_release = truncated
                || matches!(
                    e,
                    mr_codec::Error::PurposeNumber(_)
                        | mr_codec::Error::NonMinimalVarint(mr_codec::header::PURPOSE_FIELD)
                );
            // The caveat stays when characters were changed: more than 4
            // errors can be corrected to another valid string (review r1 M2).
            let caveat = "`mr repair` corrects up to 4 substitutions per string, and a string with more errors can be corrected to another valid string";
            let check = if pre_release && fixed {
                format!(": {caveat}")
            } else if pre_release {
                String::new()
            } else {
                format!(
                    ": check {} character by character against the engraving: {caveat}",
                    if one { "it" } else { "them" },
                )
            };
            vec![format!(
                "warning: {what} the checksum but {} not a card ({}){check}",
                if one { "is" } else { "are" },
                own_text(&e),
            )]
        }
    }
}

/// A refusal's public text, said inside `mr repair`: the numbering note
/// does not point at the verb it is in (errata E56 "Nits batch B"; journey
/// J7 N-1).
fn own_text(e: &mr_codec::Error) -> String {
    crate::common::public_text(e).replace(", as in `mr repair`)", ")")
}

/// Sorted numbers as runs: "1", "1-8", "0, 2-5".
fn runs(v: &[u8]) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < v.len() {
        let mut j = i;
        while j + 1 < v.len() && v[j + 1] == v[j] + 1 {
            j += 1;
        }
        out.push(if j == i {
            v[i].to_string()
        } else {
            format!("{}-{}", v[i], v[j])
        });
        i = j + 1;
    }
    out.join(", ")
}
