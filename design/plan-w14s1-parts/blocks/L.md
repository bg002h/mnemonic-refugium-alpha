#### Edit L1: `crates/mr-codec/src/app/create.rs` (replace)

````
        kc.successor_rehearsal = chainrun::rehearsal_letters(a, ch, &c, root_mode);
````

````
        kc.successor_rehearsal = chainrun::rehearsal_letters(a, ch, &c, root_mode);
        // Spec §5e *The later-card line on every card* (W-14 stage 1): a
        // later card given `--root-letters` without `--root -`.
        if !root_mode {
            if let Some(v) = ch.root_letters.as_ref() {
                kc.later_card_roots = v
                    .roots()
                    .into_iter()
                    .map(|(n, l)| (n, l.into_iter().collect()))
                    .collect();
            }
        }
````

#### Edit L2: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
    }
    if flag == "--supersedes" {
````

````
    }
    // G31's root clause (spec §5e *Root-made seats*, "Printed back on every
    // later card"; W-14 stage 1): every later-card run, after AT26b.
    r.line(chain_text::g31_root_values(root_letters.as_ref()));
    if flag == "--supersedes" {
````

#### Edit L3: `crates/mr-codec/src/error.rs` (replace)

````
/// The later-card line (spec §7 `create` *Root mode: kits*, as fold J
/// slice J2 rewords it, §5e *T12*): `letters` every mask letter of every
/// root of the run, as `chain_text::letters_csv` prints them ("B,D").
pub fn later_card_line(letters: &str) -> String {
    format!(
        "later cards are addenda or successors, with ordinary seeds; root-made seeds stay ordinary seeds given by their words (`mr child` on the offline computer prints them from the root plate: {}) or their keys; give `create` `--root-letters {letters}` on every later card of this set",
        procedure_pointer(Procedure::RestoringFromTheRootPlate)
````

````
/// The later-card line (spec §5e *The later-card line on every card*; §7
/// `create` *Root mode: kits*; W-14 stage 1): `roots` each root's number
/// and its letters (in a `--root` run the roots given, each with its mask
/// letters; in a run without `--root -` the run's `--root-letters` values,
/// one root per value), non-empty. \<root values\> is, with one root,
/// "--root-letters \<list\>", and with two or more one "--root-letters
/// \<n\>:\<list\>" per root, ascending \<n\>, joined by spaces; each
/// \<list\> as `chain_text::letters_csv` prints it ("B,D").
pub fn later_card_line(roots: &[(usize, Vec<u8>)]) -> String {
    let mut rs: Vec<&(usize, Vec<u8>)> = roots.iter().collect();
    rs.sort_by_key(|(n, _)| *n);
    let values: Vec<String> = if rs.len() == 1 {
        vec![format!(
            "--root-letters {}",
            crate::chain_text::letters_csv(&rs[0].1)
        )]
    } else {
        rs.iter()
            .map(|(n, l)| format!("--root-letters {n}:{}", crate::chain_text::letters_csv(l)))
            .collect()
    };
    let word = if rs.len() == 1 { "root" } else { "roots" };
    format!(
        "later cards are addenda or successors, with ordinary seeds; root-made seeds stay ordinary seeds given by their words (`mr child` on the offline computer prints them from the root plate: {}) or their keys; this set has {} {word}: give `create` on every later card of this set these flags, as printed: `{} --grown none`, and `mr lost-or-stolen` on this set the same flags",
        procedure_pointer(Procedure::RestoringFromTheRootPlate),
        rs.len(),
        values.join(" ")
````

#### Edit L4: `crates/mr-codec/src/kits.rs` (replace)

````
    pub successor_rehearsal: Vec<crate::chain_text::RootCardLetters>,
````

````
    pub successor_rehearsal: Vec<crate::chain_text::RootCardLetters>,
    /// The later-card line's roots on a later card (spec §5e *The
    /// later-card line on every card*; W-14 stage 1): in an
    /// `--addendum-to` or `--supersedes` run without `--root -` given
    /// `--root-letters`, each root of its values with its letters (the bare
    /// list, or a lone `1:` value, one root); the line then prints in each
    /// creator kit's notes right after the block table. Empty by default: no
    /// such line (a `--root` run prints its own, [`KitCard::roots`]).
    pub later_card_roots: Vec<crate::chain_text::RootCardLetters>,
````

#### Edit L5: `crates/mr-codec/src/kits.rs` (replace)

````
            successor_rehearsal: Vec::new(),
````

````
            successor_rehearsal: Vec::new(),
            later_card_roots: Vec::new(),
````

#### Edit L6: `crates/mr-codec/src/kits.rs` (replace)

````
    notes.extend(seeds::block_table());
````

````
    notes.extend(seeds::block_table());
    // Spec §5e *The later-card line on every card* (W-14 stage 1): on a
    // later card given `--root-letters` without `--root -`, right after the
    // block table, before the successor's root rehearsal line.
    if r.role == Role::Creator && !card.later_card_roots.is_empty() {
        notes.push(crate::error::later_card_line(&card.later_card_roots));
    }
````

#### Edit L7: `crates/mr-codec/src/kits.rs` (replace)

````
    // The later-card line (spec §7 `create` *Root mode: kits*, fold J
    // slice J2): every mask letter of every root of the run, ascending,
    // comma-separated; then AT31 (spec §5e *T12*).
    let masks: Vec<u8> = card
        .roots
        .iter()
        .flat_map(|x| x.letters.iter().map(|(l, _)| *l))
        .collect();
    out.push(error::later_card_line(&crate::chain_text::letters_csv(
        &masks,
    )));
````

````
    // The later-card line (spec §5e *The later-card line on every card*,
    // W-14 stage 1): each root given, with its mask letters; then AT31
    // (spec §5e *T12*).
    let roots: Vec<(usize, Vec<u8>)> = card
        .roots
        .iter()
        .map(|x| (x.n, x.letters.iter().map(|(l, _)| *l).collect()))
        .collect();
    out.push(error::later_card_line(&roots));
````

