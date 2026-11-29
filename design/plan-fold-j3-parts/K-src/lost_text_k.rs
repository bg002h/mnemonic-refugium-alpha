
// ---- step K: the kit lines AT72, AT52 and AT73 ----

/// §5f *Kit notes*, AT72: in each kit whose role is `creator`, on a card
/// whose kit notes print AT53.
pub const AT72: &str = "Yearly: run `mr export` with every card of this set, retired ones included, run its scans, and move any late deposit to the live card";

/// §5f *Kit notes*, AT52: in each kit whose role is `cosigner`; `creator`
/// the first `creator` role's name, `heirs` each `heir` role's name in
/// `--role` order (none: the second sentence is left out).
pub fn at52(creator: &str, heirs: &[&str]) -> String {
    let first = format!(
        "If any plate or signer of yours is lost or stolen, tell {creator} the same day, even if you rarely sign."
    );
    match k_or_list(heirs) {
        None => first,
        Some(h) => format!("{first} If you cannot reach {creator}, tell {h}"),
    }
}

/// §5f *Kit notes*, AT73: in every kit; `creator` as in [`at52`].
pub fn at73(creator: &str) -> String {
    format!(
        "{creator}'s journal is kept with {creator}'s kit notes and a card copy. If something is lost or stolen, read its first page"
    )
}

/// §5f *Kit notes*, AT52's <heir>: the names joined as a list (§5d) with
/// "or" in place of "and" ("Bob or Carol", "Bob, Carol or Dan"); `None`
/// when there is none.
fn k_or_list(names: &[&str]) -> Option<String> {
    match names {
        [] => None,
        [one] => Some((*one).to_owned()),
        [init @ .., last] => Some(format!("{} or {last}", init.join(", "))),
    }
}
