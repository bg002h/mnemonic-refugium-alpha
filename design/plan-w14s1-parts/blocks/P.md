#### Edit P1: `crates/mr-cli/src/create.rs` (replace)

````
    // Spec §5e *Root-made seats: `--root-letters`*: letters B … P, each once
    // (the parser's refusal for any other value); only on a later card (the
    // parser's missing-requirement text, deferred minor r1 M5).
    #[arg(long, value_name = "L,…", requires = "later_card", value_parser = mr_codec::chain_text::parse_root_letters, help = mr_codec::chain_text::ROOT_LETTERS_HELP)]
    pub root_letters: Option<std::collections::BTreeSet<u8>>,
````

````
    // Spec §5e *Root-made seats: `--root-letters`* (W-14 stage 1):
    // repeatable, one value per flag, the bare list or `<n>:<letters>` (the
    // parser's two reasons for any other value); only on a later card (the
    // parser's missing-requirement text, deferred minor r1 M5).
    #[arg(long, value_name = "[N:]L,…", requires = "later_card", value_parser = mr_codec::chain_text::parse_root_letters, help = mr_codec::chain_text::ROOT_LETTERS_HELP)]
    pub root_letters: Vec<(Option<usize>, std::collections::BTreeSet<u8>)>,
    // Spec §5e *`--grown none`* (W-14 stage 1): `none` only (the parser's
    // reason for any other value); only on a later card, as `--root-letters`.
    #[arg(long, value_name = "none", requires = "later_card", value_parser = mr_codec::chain_text::parse_grown, help = mr_codec::chain_text::GROWN_HELP)]
    pub grown: Vec<mr_codec::chain_text::GrownValue>,
````

#### Edit P2: `crates/mr-cli/src/create.rs` (replace)

````
            root_letters,
````

````
            root_letters,
            grown,
````

#### Edit P3: `crates/mr-cli/src/create.rs` (replace)

````
            root_letters: take(root_letters)
                .map(|l| vec![(None, l)])
                .unwrap_or_default(),
            grown: Vec::new(),
````

````
            root_letters: take(root_letters),
            grown: take(grown),
````

#### Edit P4: `crates/mr-cli/src/lost_or_stolen.rs` (replace)

````
    /// The letters this set's roots made, as every line "root … made
    /// letters …" in the kit notes of this set's cards gives them (letters
    /// B to P, comma-separated); needed when `root` is named.
    #[arg(long, value_name = "L,…", value_parser = mr_codec::chain_text::parse_root_letters)]
    pub root_letters: Option<BTreeSet<u8>>,
````

````
    /// `--root-letters` (spec §5f *`--root-letters <value>`*; W-14 stage
    /// 1): repeatable, one value per flag, as `create` takes them; its help
    /// line is `help`'s text.
    #[arg(long, value_name = "[N:]L,…", value_parser = mr_codec::chain_text::parse_root_letters, help = mr_codec::lost_text::ROOT_LETTERS_HELP)]
    pub root_letters: Vec<(Option<usize>, BTreeSet<u8>)>,
    /// `--grown` (spec §5f *`--grown none`*; W-14 stage 1): taken, and it
    /// changes nothing; its help line is `help`'s text.
    #[arg(long, value_name = "none", value_parser = mr_codec::chain_text::parse_grown, help = mr_codec::chain_text::GROWN_HELP)]
    pub grown: Vec<mr_codec::chain_text::GrownValue>,
````

#### Edit P5: `crates/mr-cli/src/lost_or_stolen.rs` (replace)

````
    /// `--root-letters` (letters 1 … 15).
    pub(crate) root_letters: Option<BTreeSet<u8>>,
````

````
    /// `--root-letters`' values, read together (W-14 stage 1; `None` when
    /// not given): every rule of the triage reads their union, part 1b one
    /// value per value.
    pub(crate) root_letters: Option<mr_codec::chain_text::RootLetters>,
````

#### Edit P6: `crates/mr-cli/src/lost_or_stolen.rs` (replace)

````
    root_letters: Option<&BTreeSet<u8>>,
````

````
    root_letters: Option<&mr_codec::chain_text::RootLetters>,
````

#### Edit P7: `crates/mr-cli/src/lost_or_stolen.rs` (replace)

````
    if let Some(rl) = root_letters {
````

````
    if let Some(rl) = root_letters.map(mr_codec::chain_text::RootLetters::union) {
````

#### Edit P8: `crates/mr-cli/src/lost_or_stolen.rs` (replace)

````
pub fn run(a: &LostOrStolenArgs, network: Network, r: &mut Report) -> Result<u8, Failure> {
````

````
pub fn run(a: &LostOrStolenArgs, network: Network, r: &mut Report) -> Result<u8, Failure> {
    // Between the parser and step 2 (W-14 stage 1, spec §11.1 Build impact
    // (6)): refusals 1 to 4 of the `--root-letters` values read together,
    // then the repeated `--grown` refusal, each usage (§5f step 1; §5e).
    let root_letters = mr_codec::chain_text::root_letters(&a.root_letters).map_err(usage)?;
    if a.grown.len() > 1 {
        return Err(usage(mr_codec::chain_text::GROWN_TWICE));
    }
````

#### Edit P9: `crates/mr-cli/src/lost_or_stolen.rs` (replace)

````
    if root_named && a.root_letters.is_none() {
````

````
    if root_named && root_letters.is_none() {
````

#### Edit P10: `crates/mr-cli/src/lost_or_stolen.rs` (replace)

````
    if let Some(text) = step7(&cards, &chain, &v, &held, a.root_letters.as_ref()) {
````

````
    if let Some(text) = step7(&cards, &chain, &v, &held, root_letters.as_ref()) {
````

#### Edit P11: `crates/mr-cli/src/lost_or_stolen.rs` (replace)

````
        root_letters: a.root_letters.as_ref(),
````

````
        root_letters: root_letters.as_ref(),
````

#### Edit P12: `crates/mr-cli/src/lost_or_stolen.rs` (replace)

````
        root_letters: a.root_letters.clone(),
````

````
        root_letters,
````

#### Edit P13: `crates/mr-cli/src/lost_or_stolen/succ.rs` (replace)

````
    // first copy), in the order given; part 1b the run's `--root-letters`.
````

````
    // first copy), in the order given; part 1b the run's `--root-letters`
    // values, one per value (W-14 stage 1).
````

#### Edit P14: `crates/mr-cli/src/lost_or_stolen/succ.rs` (replace)

````
        root_letters: run
            .root_letters
            .as_ref()
            .map(|l| l.iter().copied().collect()),
````

````
        root_letters: run.root_letters.clone(),
````

#### Edit P15: `crates/mr-cli/src/lost_or_stolen/succ.rs` (replace)

````
        let rl: Vec<u8> = run
            .root_letters
            .as_ref()
            .map(|l| l.iter().copied().collect())
            .unwrap_or_default();
        let hot_parent = p_seat.filter(|p| list.contains(p)).and(p_new);
        out.push(chain_text::at47_root_line(
            &list, &letters, &map, &rl, hot_parent,
````

````
        let hot_parent = p_seat.filter(|p| list.contains(p)).and(p_new);
        out.push(chain_text::at47_root_line(
            &list, &letters, &map, hot_parent,
````

#### Edit P16: `crates/mr-cli/src/upgrade.rs` (replace)

````
            root_letters: None,
````

````
            root_letters: Vec::new(),
            grown: Vec::new(),
````

#### Edit P17: `crates/mr-codec/src/app/create.rs` (replace)

````
    rootrun::step1(a, network, r)?;
    let chain = chainrun::prelude(a, network, r)?;
````

````
    let root_letters = rootrun::step1(a, network, r)?;
    let chain = chainrun::prelude(a, network, r, root_letters)?;
````

#### Edit P18: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
    pub root_made: RootMade,
````

````
    pub root_made: RootMade,
    /// The run's `--root-letters` values, as `rootrun::step1` read them
    /// together (W-14 stage 1; `None` without `--root-letters`): what
    /// AT28, the successor's root rehearsal line, G31 and the later-card
    /// line read per root ([`RootMade::letters`] is their union).
    pub root_letters: Option<chain_text::RootLetters>,
````

#### Edit P19: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
    /// `--root-letters`, each letter once (1 … 15, B … P); `None` when the
    /// run was not given it.
````

````
    /// `--root-letters`, the union of its values, each letter once (1 … 15,
    /// B … P); `None` when the run was not given it.
````

#### Edit P20: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
/// when the run gives neither `--addendum-to` nor `--supersedes`.
````

````
/// when the run gives neither `--addendum-to` nor `--supersedes`.
/// `root_letters` the run's `--root-letters` values (`rootrun::step1`).
````

#### Edit P21: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
    r: &mut Report,
) -> Result<Option<ChainRun>, Failure> {
````

````
    r: &mut Report,
    root_letters: Option<chain_text::RootLetters>,
) -> Result<Option<ChainRun>, Failure> {
````

#### Edit P22: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
    let union: Option<BTreeSet<u8>> = (!a.root_letters.is_empty()).then(|| {
        a.root_letters
            .iter()
            .flat_map(|(_, l)| l.iter().copied())
            .collect()
    });
    let root_made = root_made(union.as_ref(), &all, &chain)?;
    if let (Some(ls), true) = (
        &root_made.letters,
        flag == "--supersedes" && !a.root.is_empty(),
    ) {
        r.line(chain_text::at26b(
            &chain_text::RootLetters::One(ls.clone()),
````

````
    let union = root_letters.as_ref().map(chain_text::RootLetters::union);
    let root_made = root_made(union.as_ref(), &all, &chain)?;
    if let (Some(values), true) = (&root_letters, flag == "--supersedes" && !a.root.is_empty()) {
        r.line(chain_text::at26b(
            values,
````

#### Edit P23: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
        return successor(a, network, r, cards, all, chain, given, root_made);
    }
    addendum(a, network, r, cards, all, chain, given, root_made)
````

````
        return successor(
            a,
            network,
            r,
            cards,
            all,
            chain,
            given,
            root_made,
            root_letters,
        );
    }
    addendum(
        a,
        network,
        r,
        cards,
        all,
        chain,
        given,
        root_made,
        root_letters,
    )
````

#### Edit P24: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
    given: Vec<Given>,
    root_made: RootMade,
) -> Result<Option<ChainRun>, Failure> {
    let base = &all[0];
````

````
    given: Vec<Given>,
    root_made: RootMade,
    root_letters: Option<chain_text::RootLetters>,
) -> Result<Option<ChainRun>, Failure> {
    let base = &all[0];
````

#### Edit P25: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
            return Err(Failure::fail(s7.at21(&root_made, no_room)));
        }
        if let Some(first) = no_room {
            return Err(Failure::fail(s7.at18(first, &root_made)));
````

````
            return Err(Failure::fail(s7.at21(
                &root_made,
                root_letters.as_ref(),
                no_room,
            )));
        }
        if let Some(first) = no_room {
            return Err(Failure::fail(s7.at18(
                first,
                &root_made,
                root_letters.as_ref(),
            )));
````

#### Edit P26: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
        hot: None,
        root_made,
    }))
````

````
        hot: None,
        root_made,
        root_letters,
    }))
````

#### Edit P27: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
    root_made: RootMade,
) -> Result<Option<ChainRun>, Failure> {
````

````
    root_made: RootMade,
    root_letters: Option<chain_text::RootLetters>,
) -> Result<Option<ChainRun>, Failure> {
````

#### Edit P28: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
        root_made,
    }))
````

````
        root_made,
        root_letters,
    }))
````

#### Edit P29: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
    /// The command head with part 1b: the run's `--root-letters`, when
    /// given (spec §5e *The new-root form*, part 1b).
    fn head(&self, root_made: &RootMade) -> chain_text::ChainCmdHead {
        let mut head = self.head.clone();
        head.root_letters = root_made
            .letters
            .as_ref()
            .map(|l| l.iter().copied().collect());
````

````
    /// The command head with part 1b: the run's `--root-letters` values,
    /// when given (spec §5e *The new-root form*, part 1b; W-14 stage 1).
    fn head(&self, root_letters: Option<&chain_text::RootLetters>) -> chain_text::ChainCmdHead {
        let mut head = self.head.clone();
        head.root_letters = root_letters.cloned();
````

#### Edit P30: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
    fn at21(&self, root_made: &RootMade, no_room: Option<chain_text::At18First>) -> String {
````

````
    fn at21(
        &self,
        root_made: &RootMade,
        root_letters: Option<&chain_text::RootLetters>,
        no_room: Option<chain_text::At18First>,
    ) -> String {
````

#### Edit P31: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
                return self.at18(first, root_made);
````

````
                return self.at18(first, root_made, root_letters);
````

#### Edit P32: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
            head: self.head(root_made),
            free: self.fresh.clone(),
````

````
            head: self.head(root_letters),
            free: self.fresh.clone(),
````

#### Edit P33: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
    fn at18(&self, first: chain_text::At18First, root_made: &RootMade) -> String {
````

````
    fn at18(
        &self,
        first: chain_text::At18First,
        root_made: &RootMade,
        root_letters: Option<&chain_text::RootLetters>,
    ) -> String {
````

#### Edit P34: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
            head: self.head(root_made),
````

````
            head: self.head(root_letters),
````

#### Edit P35: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
/// AT28's `<kept root letters>` (spec §5e *The move check T21 on a later
/// card*), or empty when AT28 does not print: the run was given
/// `--root-letters` and the new card `card` keeps a root-made seat other
/// than `@<h>` (on an addendum every root-made seat on the card; on a
/// successor each that AT22's `<kept seats>` counts, [`kept_root_seats`]).
/// The letters are every letter of `--root-letters` that a seat of `card`
/// has ([`kept_root_letters`]), ascending. `@<h>` is the hot seat of the
/// `--addendum-to` or `--supersedes` card.
pub(crate) fn t21_letters(a: &CreateRequest, run: &ChainRun, card: &Card) -> Vec<u8> {
    let Some(letters) = run.root_made.letters.as_ref() else {
````

````
/// AT28's named roots and \<root n's letters\> (spec §5e *The move check
/// T21 on a later card*; W-14 stage 1: one command per root plate), or
/// empty when AT28 does not print: the run was given `--root-letters` and
/// the new card `card` keeps a root-made seat other than `@<h>` (on an
/// addendum every root-made seat on the card; on a successor each that
/// AT22's `<kept seats>` counts, [`kept_root_seats`]). Each root of the
/// run's values ([`chain_text::RootLetters::roots`], the bare list root 1),
/// ascending, with every letter of its value that a seat of `card` has
/// ([`kept_root_letters`]), ascending; a root with none is left out.
/// `@<h>` is the hot seat of the `--addendum-to` or `--supersedes` card.
pub(crate) fn t21_letters(
    a: &CreateRequest,
    run: &ChainRun,
    card: &Card,
) -> Vec<chain_text::RootCardLetters> {
    let Some(values) = run.root_letters.as_ref() else {
````

#### Edit P36: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
    kept_root_letters(letters, &card.seat_letters)
        .into_iter()
        .collect()
}

/// The successor's root rehearsal line's `<kept root letters>` (spec §5e
/// *The successor's root rehearsal line*): [`t21_letters`] on a
/// `--supersedes` run without `--root -` (`root_mode` false); empty on an
/// addendum, on a new-root successor (which prints today's first-card line
/// for its new root instead) and when AT28 does not print.
````

````
    values
        .roots()
        .into_iter()
        .map(|(n, letters)| {
            let on_card: Vec<u8> = kept_root_letters(&letters, &card.seat_letters)
                .into_iter()
                .collect();
            (n, on_card)
        })
        .filter(|(_, l)| !l.is_empty())
        .collect()
}

/// The successor's root rehearsal line's roots (spec §5e *The successor's
/// root rehearsal line*; W-14 stage 1): [`t21_letters`] on a `--supersedes`
/// run without `--root -` (`root_mode` false); empty on an addendum, on a
/// new-root successor (which prints today's first-card line for its new
/// root instead) and when AT28 does not print.
````

#### Edit P37: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
) -> Vec<u8> {
````

````
) -> Vec<chain_text::RootCardLetters> {
````

#### Edit P38: `crates/mr-codec/src/app/create/rootrun.rs` (replace)

````
/// `--root` (every run); without `--addendum-to`, T16; the `--root-letters`
/// refusal (`--supersedes` and `--root` without `--root-letters`); without
/// `--addendum-to`, T2; then, in a `--root` run without `--addendum-to`, the
/// report's first line. An `--addendum-to` run given `--root` fires none of
/// T25, T16 and T2 (spec §5e *Roots on a later card*: AT21 refuses it at
/// step 7). `upgrade` has no `--root` and does not call this.
````

````
/// `--root` (every run); without `--addendum-to`, T16 and the required
/// `--root-letters` refusal (`--supersedes` and `--root` without
/// `--root-letters`); then, on every run, refusals 1 to 4 of the
/// `--root-letters` values read together ([`chain_text::root_letters`]) and
/// the repeated `--grown` refusal (W-14 stage 1, spec §11.1 Build impact
/// (6)); without `--addendum-to`, T2; then, in a `--root` run without
/// `--addendum-to`, the report's first line. An `--addendum-to` run given
/// `--root` fires none of T25, T16 and T2 (spec §5e *Roots on a later card*:
/// AT21 refuses it at step 7). Returns the run's `--root-letters` values for
/// its readers. `upgrade` has no `--root` and does not call this.
///
/// [`chain_text::root_letters`]: mr_codec::chain_text::root_letters
````

#### Edit P39: `crates/mr-codec/src/app/create/rootrun.rs` (replace)

````
) -> Result<(), Failure> {
    let first = a.addendum_to.is_none() && !a.root.is_empty();
````

````
) -> Result<Option<mr_codec::chain_text::RootLetters>, Failure> {
    let first = a.addendum_to.is_none() && !a.root.is_empty();
````

#### Edit P40: `crates/mr-codec/src/app/create/rootrun.rs` (replace)

````
    if !first {
        return Ok(());
    }
    if a.seat_map.is_none() {
````

````
    if first && a.seat_map.is_none() {
````

#### Edit P41: `crates/mr-codec/src/app/create/rootrun.rs` (replace)

````
    if a.supersedes.is_some() && a.root_letters.is_empty() {
        return Err(Failure::usage(mr_codec::chain_text::ROOT_LETTERS_NEEDED));
````

````
    if first && a.supersedes.is_some() && a.root_letters.is_empty() {
        return Err(Failure::usage(mr_codec::chain_text::ROOT_LETTERS_NEEDED));
    }
    // Refusals 1 to 4 of the values read together, then the `--grown`
    // repeat, on every run (spec §5e *Root-made seats*, *`--grown none`*).
    let root_letters = match mr_codec::chain_text::root_letters(&a.root_letters) {
        Ok(v) => v,
        Err(text) => return Err(Failure::usage(text)),
    };
    if a.grown.len() > 1 {
        return Err(Failure::usage(mr_codec::chain_text::GROWN_TWICE));
    }
    if !first {
        return Ok(root_letters);
````

#### Edit P42: `crates/mr-codec/src/app/create/rootrun.rs` (replace)

````
    r.line(text::ROOT_MODE_FIRST_LINE);
    Ok(())
}
````

````
    r.line(text::ROOT_MODE_FIRST_LINE);
    Ok(root_letters)
}
````

#### Edit P43: `crates/mr-codec/src/chain_text.rs` (replace)

````
/// "letter \<L\>" for one letter, else "any of letters \<list\>" (spec §5e
/// *The move check T21 on a later card*: "with one letter, "any of letters
/// \<L\>" reads "letter \<L\>"").
fn any_of_letters(letters: &[u8]) -> String {
    let mut v: Vec<u8> = letters.to_vec();
    v.sort_unstable();
    v.dedup();
    if v.len() == 1 {
        format!("letter {}", letter_char(v[0]))
    } else {
        format!("any of letters {}", letters_list(&v))
    }
}

````

````
````

#### Edit P44: `crates/mr-codec/src/chain_text.rs` (replace)

````
    /// Part 1b: the run's `--root-letters`, when given (any order; printed
    /// by [`letters_csv`]).
    pub root_letters: Option<Vec<u8>>,
````

````
    /// Part 1b: the run's `--root-letters` values, when given (one "
    /// --root-letters \<value\>" per value, [`RootLetters::values`]; W-14
    /// stage 1).
    pub root_letters: Option<RootLetters>,
````

#### Edit P45: `crates/mr-codec/src/chain_text.rs` (replace)

````
    /// \<list\>]", after the verb's flag.
````

````
    /// \<value\> …]", after the verb's flag.
````

#### Edit P46: `crates/mr-codec/src/chain_text.rs` (replace)

````
        if let Some(ls) = &self.root_letters {
            v.push(format!("--root-letters {}", letters_csv(ls)));
````

````
        if let Some(rl) = &self.root_letters {
            v.push(rl.flags());
````

#### Edit P47: `crates/mr-codec/src/chain_text.rs` (replace)

````
/// <net>][ --root-letters <list>] …`", in one backtick pair.
````

````
/// <net>][ --root-letters <value> …] …`", in one backtick pair.
````

#### Edit P48: `crates/mr-codec/src/chain_text.rs` (replace)

````
            "{open}a room successor (a full move) that replaces every seat root 1 made with a new root's children, gives every other seat a new round, and sweeps every shape: run this command again with `--root-letters <L>,<L>…`, the letters from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), and it prints that successor's command"
````

````
            "{open}a room successor (a full move) that replaces every seat root 1 made with a new root's children, gives every other seat a new round, and sweeps every shape: run this command again with the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed, and it prints that successor's command"
````

#### Edit P49: `crates/mr-codec/src/chain_text.rs` (replace)

````
/// **AT87c** (spec §5e *Root-made seats*): `letter` the lowest letter of
/// `--root-letters` that no seat of the chain cards given has; `card_letters`
/// every letter a seat of those cards has.
pub fn at87c(letter: u8, card_letters: &[u8]) -> String {
    let l = letter_char(letter);
    format!(
        "`--root-letters`: letter {l} fills no seat of the cards given (their letters: {}). Copy the letters again from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`): if {l} is not in those lines, give their letters exactly; if it is, a successor replaced its seat, so give the retired card that has it with `--card`, or leave {l} out",
````

````
/// **AT87c** (spec §5e *Root-made seats*; W-14 stage 1): `letter` the
/// lowest letter of `--root-letters` (the union of its values) that no seat
/// of the chain cards given has; `card_letters` every letter a seat of those
/// cards has.
pub fn at87c(letter: u8, card_letters: &[u8]) -> String {
    let l = letter_char(letter);
    format!(
        "`--root-letters`: letter {l} fills no seat of the cards given (their letters: {}). Copy the values again: the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed (one value per root, or the bare list when the set has one root). If {l} is not in that line, give its values exactly; if it is, a successor replaced its seat, so give the retired card that has it with `--card`, or leave {l} out",
````

#### Edit P50: `crates/mr-codec/src/chain_text.rs` (replace)

````
/// **AT26b** (spec §5e *Root-made seats*, "Printed back"): `values` the
/// run's `--root-letters` values (their union printed as part 1b prints
/// it), `seats` every root-made seat, ascending ("none" when empty).
pub fn at26b(values: &RootLetters, seats: &[u8]) -> String {
    let list = letters_csv(&values.union().into_iter().collect::<Vec<u8>>());
````

````
/// **AT26b** (spec §5e *Root-made seats*, "Printed back"; W-14 stage 1):
/// `values` the run's `--root-letters` values (printed as part 1b prints
/// them, joined by " --root-letters "), `seats` every root-made seat,
/// ascending ("none" when empty).
pub fn at26b(values: &RootLetters, seats: &[u8]) -> String {
````

#### Edit P51: `crates/mr-codec/src/chain_text.rs` (replace)

````
        "`--root-letters {list}`: root-made seats {s}; every other seat is an ordinary seed to this run. If any line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) names a letter not in {list}, stop and run `create` again with every letter of those lines: a letter left out keeps that seat's old-root seed on this card"
    )
````

````
        "`{}`: root-made seats {s}; every other seat is an ordinary seed to this run. If the line \"later cards …\" in the kit notes of this set's newest card names a letter that is not in its root's value here, or a root that has no value here, stop and run `create` again with its `--root-letters` values as printed: a letter left out keeps that seat's old-root seed on this card",
        values.flags()
    )
}

/// **G31**'s root clause (spec §5e *Root-made seats*, "Printed back on every
/// later card"; W-14 stage 1): every `create --addendum-to` or `create
/// --supersedes` run's line, `values` the run's `--root-letters` values
/// (`None` without them). Information: it refuses nothing.
pub fn g31_root_values(values: Option<&RootLetters>) -> String {
    match values {
        Some(v) => {
            let n = v.roots().len();
            let word = if n == 1 { "root" } else { "roots" };
            format!(
                "root values given: `{}`; this set has {n} {word}. If the line \"later cards …\" in the kit notes of this set's newest card gives a root value that is not here, or other letters, stop and run `create` again with its values as printed: a value left out is lost from this card's notes and from every later kit's",
                v.flags()
            )
        }
        None => "root values given: none: this run reads this set as made without a root. If the kit notes of this set's newest card have a line \"later cards …\", stop and run `create` again with its flags as printed: a value left out is lost from this card's notes and from every later kit's".to_owned(),
    }
````

#### Edit P52: `crates/mr-codec/src/chain_text.rs` (replace)

````
/// **AT28** (spec §5e *The move check T21 on a later card*): `kept` \<kept
/// root letters\> (non-empty), `new_card` the new card's strings (printed
/// bare), `chain` \<chain cards\>' cards ([`chain_cards`]), `network`
/// printed even when it is main.
pub fn at28(kept: &[u8], network: Network, new_card: &[String], chain: &[Vec<String>]) -> String {
    format!(
        "before you engrave this card or deposit anything: with each root plate of this set that made {} out in turn (the lines \"root … made letters …\" in the kit notes of the first card and of each successor made with `--root -` say which root made which), run `mr child --check --network {network} {} {}` once per such plate, typing that plate at its prompt; each run must pass. If a run fails, a key was exported with a passphrase or from another seed: export it again with none and run `create` again. Then put each root plate back",
        any_of_letters(kept),
        new_card.join(" "),
        chain_cards(chain)
    )
}

/// The successor's root rehearsal line (spec §5e): `kept` \<kept root
/// letters\> (non-empty), `network` printed even when it is main. Its
/// quoted "letter \<L\>: replaced on this card" prints as written (C-Q2).
pub fn successor_rehearsal_line(network: Network, kept: &[u8]) -> String {
    format!(
        "rehearse yearly, on the offline computer: `mr child --check --network {network} MR1_CARD`, typing in turn each root plate of this set that made {} (the lines \"root … made letters …\" in the kit notes of the first card and of each successor made with `--root -` say which root made which; one run per plate, each its ms1 string at the prompt and that root's passphrase from memory, none if it has none), each run must exit 0 (it prints no words); a letter this card replaced prints \"letter <L>: replaced on this card\". If a run fails, or you cannot recall a passphrase: keep every signer, wipe none of them and deposit nothing more to this card's shapes; {}. Then wipe the offline computer: {}",
        any_of_letters(kept),
````

````
/// One root's \<root n's letters\> (spec §5e *The move check T21 on a later
/// card*; W-14 stage 1): `(n, letters)`, the letters of root `n`'s
/// `--root-letters` value that a seat of the new card has, non-empty.
pub type RootCardLetters = (usize, Vec<u8>);

/// "with root \<n\>'s plate, `mr child --check --network \<net\> --letters
/// \<root n's letters\> \<tail\>`" for each root, ascending, joined by "; "
/// (AT28's and the successor's rehearsal line's \<root commands\>).
fn root_commands(roots: &[RootCardLetters], network: Network, tail: &str) -> String {
    let mut rs: Vec<&RootCardLetters> = roots.iter().collect();
    rs.sort_by_key(|(n, _)| *n);
    rs.iter()
        .map(|(n, ls)| {
            format!(
                "with root {n}'s plate, `mr child --check --network {network} --letters {} {tail}`",
                letters_csv(ls)
            )
        })
        .collect::<Vec<_>>()
        .join("; ")
}

/// **AT28** (spec §5e *The move check T21 on a later card*; W-14 stage 1:
/// one command per root plate): `roots` each named root and its letters on
/// the new card (non-empty), `new_card` the new card's strings (printed
/// bare), `chain` \<chain cards\>' cards ([`chain_cards`]), `network`
/// printed even when it is main.
pub fn at28(
    roots: &[RootCardLetters],
    network: Network,
    new_card: &[String],
    chain: &[Vec<String>],
) -> String {
    let tail = format!("{} {}", new_card.join(" "), chain_cards(chain));
    format!(
        "before you engrave this card or deposit anything: take out each root plate below in turn and run its command, typing that plate at its prompt: {}; each run must pass. If a run fails, a key was exported with a passphrase or from another seed: export it again with none and run `create` again. Then put each root plate back",
        root_commands(roots, network, &tail)
    )
}

/// The successor's root rehearsal line (spec §5e; W-14 stage 1: one command
/// per root plate): `roots` as [`at28`]'s, `network` printed even when it is
/// main.
pub fn successor_rehearsal_line(network: Network, roots: &[RootCardLetters]) -> String {
    format!(
        "rehearse yearly, on the offline computer, each root plate named here in turn, its ms1 string at the prompt and that root's passphrase from memory (none if it has none): {}; each run must exit 0 (it prints no words). If a run fails, or you cannot recall a passphrase: keep every signer, wipe none of them and deposit nothing more to this card's shapes; {}. Then wipe the offline computer: {}",
        root_commands(roots, network, "MR1_CARD"),
````

#### Edit P53: `crates/mr-codec/src/chain_text.rs` (replace)

````
/// `--root-letters`*), its `\"` read as `"`.
pub const ROOT_LETTERS_HELP: &str = "The letters your set's roots made, as every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) gives them, on a later card of a set made with `--root`: `create` then prints the root's move check (T21), and a new root (`--root -`) must replace every seat they fill";

/// The usage refusal of `--supersedes` with `--root -` and no
/// `--root-letters`, exit 2 (spec §5e *Root-made seats: `--root-letters`*,
/// "Required with `--supersedes` and `--root -`").
pub const ROOT_LETTERS_NEEDED: &str = "`--root` on `--supersedes` needs `--root-letters`, the letters your old roots made (every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`)): a new root must replace every seat they fill";

/// `--root-letters`' value: letters B … P, comma-separated, either case, a
/// letter given twice counted once (spec §5e *Root-made seats:
/// `--root-letters`*); each letter 1 … 15 (B … P). Any other value is the
/// parser's refusal (usage, exit 2), its reason [`ROOT_LETTERS_VALUE`].
pub fn parse_root_letters(text: &str) -> Result<std::collections::BTreeSet<u8>, String> {
    let mut out = std::collections::BTreeSet::new();
    for item in text.split(',') {
````

````
/// `--root-letters`*; W-14 stage 1), its `\"` read as `"`.
pub const ROOT_LETTERS_HELP: &str = "The letters your set's roots made, on a later card of a set made with `--root`: the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed (one value `<n>:<letters>` per root, or the bare list when the set has one root): `create` then prints each root's move check (T21), and a new root (`--root -`) must replace every seat they fill";

/// The usage refusal of `--supersedes` with `--root -` and no
/// `--root-letters`, exit 2 (spec §5e *Root-made seats: `--root-letters`*,
/// "Required with `--supersedes` and `--root -`"; W-14 stage 1).
pub const ROOT_LETTERS_NEEDED: &str = "`--root` on `--supersedes` needs `--root-letters`, the letters your old roots made (the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed (one value per root, or the bare list when the set has one root)): a new root must replace every seat they fill";

/// One `--root-letters` value (spec §5e *Root-made seats: `--root-letters`*;
/// W-14 stage 1): the bare list `<L>,<L>…` (`None`) or `<n>:<L>,<L>…`
/// (`Some(n)`), `n` 1 … 15 in decimal digits with no sign, no space and no
/// leading zero; the letters B … P, comma-separated, either case, each item
/// trimmed of spaces, a letter given twice counted once (1 … 15). Any other
/// value is the parser's refusal (usage, exit 2): its reason
/// [`ROOT_LETTERS_NONE`] when the letters part (the whole value, or what
/// follows its first `:`) is `none` in any case, spaces around it ignored,
/// else [`ROOT_LETTERS_VALUE`].
pub fn parse_root_letters(
    text: &str,
) -> Result<(Option<usize>, std::collections::BTreeSet<u8>), String> {
    let (n, list) = match text.split_once(':') {
        Some((n, list)) => (Some(n), list),
        None => (None, text),
    };
    if list.trim().eq_ignore_ascii_case("none") {
        return Err(ROOT_LETTERS_NONE.to_owned());
    }
    let n = match n {
        None => None,
        Some(n) => {
            let digits = !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit());
            match n.parse::<usize>() {
                Ok(v) if digits && !n.starts_with('0') && (1..=15).contains(&v) => Some(v),
                _ => return Err(ROOT_LETTERS_VALUE.to_owned()),
            }
        }
    };
    let mut out = std::collections::BTreeSet::new();
    for item in list.split(',') {
````

#### Edit P54: `crates/mr-codec/src/chain_text.rs` (replace)

````
    Ok(out)
}

/// The reason `mr` prints after "invalid value for '--root-letters `<L,…>`'
/// at position `<k>` (not echoed): " (a new wording, plan step F "New
/// wordings").
pub const ROOT_LETTERS_VALUE: &str = "give root letters B to P, comma-separated";
````

````
    Ok((n, out))
}

/// The reason `mr` prints after "invalid value for '--root-letters
/// `<[N:]L,…>`' at position `<p>` (not echoed): " for any value but `none`
/// (spec §5e *Root-made seats: `--root-letters`*; W-14 stage 1).
pub const ROOT_LETTERS_VALUE: &str = "give root letters B to P, comma-separated; with two or more roots, one `--root-letters <n>:<letters>` per root, <n> from 1";

/// The parser's reason for a value whose letters part is `none` (spec §5e
/// *Root-made seats: `--root-letters`*: a root that made no seat, cut from
/// W-14, RF L233 (2)).
pub const ROOT_LETTERS_NONE: &str = "a root that made no seat is not taken: every root makes at least one seat on its first card, and its value lists its letters, as the line \"later cards …\" in the kit notes of this set's newest card prints them";

/// Refusal 1 of the `--root-letters` values read together (spec §5e
/// *Root-made seats*): a bare list given twice, or beside an `<n>:` value.
pub const ROOT_LETTERS_BARE_AND_PER_ROOT: &str = "`--root-letters`: give one bare list (a set with one root) or one `<n>:<letters>` per root, not both";

/// Refusal 2 (spec §5e *Root-made seats*): `n` the lowest root number given
/// twice.
pub fn root_letters_root_twice(n: usize) -> String {
    format!("`--root-letters`: root {n} is given twice: give one value per root")
}

/// Refusal 3 (spec §5e *Root-made seats*): `letter` the lowest letter in the
/// values of two roots, `n` < `m` the two lowest root numbers whose values
/// hold it.
pub fn root_letters_letter_in_two(letter: u8, n: usize, m: usize) -> String {
    format!(
        "`--root-letters`: letter {} is in the lists of roots {n} and {m}: one letter is one seed",
        letter_char(letter)
    )
}

/// Refusal 4 (spec §5e *Root-made seats*): `n` the lowest root number with
/// no value, `top` the highest number given.
pub fn root_letters_root_missing(n: usize, top: usize) -> String {
    format!("`--root-letters`: root {n} has no value: give one value per root, 1 … {top}")
}
````

#### Edit P55: `crates/mr-codec/src/chain_text.rs` (replace)

````

/// `--grown`'s value (spec §5e *`--grown none`*; W-14 stage 1): the one
````

````

/// Refusals 1 to 4 of the `--root-letters` values read together (spec §5e
/// *Root-made seats: `--root-letters`*; W-14 stage 1), in that order, the
/// first that applies as `Err` (its text without "mr: "); else `None` for
/// no value, [`RootLetters::One`] for a single bare value and
/// [`RootLetters::PerRoot`] otherwise. `values` in command-line order.
pub fn root_letters(
    values: &[(Option<usize>, std::collections::BTreeSet<u8>)],
) -> Result<Option<RootLetters>, String> {
    use std::collections::{BTreeMap, BTreeSet};
    let bare = values.iter().filter(|(n, _)| n.is_none()).count();
    if bare > 1 || (bare == 1 && values.len() > 1) {
        return Err(ROOT_LETTERS_BARE_AND_PER_ROOT.to_owned());
    }
    if let [(None, l)] = values {
        return Ok(Some(RootLetters::One(l.clone())));
    }
    let mut seen: BTreeSet<usize> = BTreeSet::new();
    let mut twice: BTreeSet<usize> = BTreeSet::new();
    for (n, _) in values {
        let n = n.expect("no bare value beside an <n>: value");
        if !seen.insert(n) {
            twice.insert(n);
        }
    }
    if let Some(n) = twice.first() {
        return Err(root_letters_root_twice(*n));
    }
    let by_root: BTreeMap<usize, BTreeSet<u8>> = values
        .iter()
        .map(|(n, l)| (n.expect("an <n>: value"), l.clone()))
        .collect();
    for letter in 1..=15u8 {
        let holders: Vec<usize> = by_root
            .iter()
            .filter(|(_, l)| l.contains(&letter))
            .map(|(n, _)| *n)
            .collect();
        if let [n, m, ..] = holders[..] {
            return Err(root_letters_letter_in_two(letter, n, m));
        }
    }
    if let Some(&top) = by_root.keys().last() {
        if let Some(n) = (1..top).find(|n| !by_root.contains_key(n)) {
            return Err(root_letters_root_missing(n, top));
        }
    }
    Ok((!by_root.is_empty()).then_some(RootLetters::PerRoot(by_root)))
}

/// `--grown`'s value (spec §5e *`--grown none`*; W-14 stage 1): the one
````

#### Edit P56: `crates/mr-codec/src/chain_text.rs` (replace)

````
    None,
}

````

````
    None,
}

/// `--grown`'s value parser (spec §5e *`--grown none`*): `none` in any
/// case, spaces around it ignored; any other value is the parser's refusal
/// (usage, exit 2), its reason [`GROWN_VALUE`].
pub fn parse_grown(text: &str) -> Result<GrownValue, String> {
    if text.trim().eq_ignore_ascii_case("none") {
        Ok(GrownValue::None)
    } else {
        Err(GROWN_VALUE.to_owned())
    }
}

/// The reason `mr` prints after "invalid value for '--grown \<none\>' at
/// position `<p>` (not echoed): " (spec §5e *`--grown none`*).
pub const GROWN_VALUE: &str = "give `none`, as the line \"later cards …\" in the kit notes of this set's newest card prints it";

/// `--grown` given twice or more (spec §5e *`--grown none`*), usage, after
/// the `--root-letters` refusals.
pub const GROWN_TWICE: &str = "`--grown none` names no seed: give it alone";

/// `--grown`'s help, `create --help` and `mr lost-or-stolen --help`, both
/// forms (spec §5e *`--grown none`*), its `\"` read as `"`.
pub const GROWN_HELP: &str = "The seeds of this set grown from another seat's seed, as the line \"later cards …\" in the kit notes of this set's newest card prints them: `none`";

````

#### Edit P57: `crates/mr-codec/src/chain_text.rs` (replace)

````
/// r8 N-2): `seats` \<list\> (ascending), `letters` the letters the step
/// gave them (in seat order), `map` §5e's part 3 \<map\> (`None` for
/// `hot`), `root_letters` part 1b's \<rl\> (any order), `hot_parent`
/// `Some(<P'>)` when `@<p>` is in \<list\>.
````

````
/// r8 N-2; W-14 stage 1: its flags go after the command's last
/// `--root-letters` value): `seats` \<list\> (ascending), `letters` the
/// letters the step gave them (in seat order), `map` §5e's part 3 \<map\>
/// (`None` for `hot`), `hot_parent` `Some(<P'>)` when `@<p>` is in
/// \<list\>.
````

#### Edit P58: `crates/mr-codec/src/chain_text.rs` (replace)

````
    root_letters: &[u8],
````

````
````

#### Edit P59: `crates/mr-codec/src/chain_text.rs` (replace)

````
        "Or, to give seats {list} a new root's children instead of ordinary seeds (one new root plate; see `mr procedure the-root-plate-is-stolen`): make the new root with letters {}, and run the same command with `--root - --root-first-card --seat-map {}` added after `--root-letters {}` (and after `--room 16` when the command has it), KEY and WORD1 of seats {list} then from the new root's children{tail}",
        crate::seeds::and_list(&ls),
        items.join(","),
        letters_csv(root_letters)
````

````
        "Or, to give seats {list} a new root's children instead of ordinary seeds (one new root plate; see `mr procedure the-root-plate-is-stolen`): make the new root with letters {}, and run the same command with `--root - --root-first-card --seat-map {}` added after the command's last `--root-letters` value (and after `--room 16` when the command has it), KEY and WORD1 of seats {list} then from the new root's children{tail}",
        crate::seeds::and_list(&ls),
        items.join(",")
````

#### Edit P60: `crates/mr-codec/src/kits.rs` (replace)

````
    /// The successor's root rehearsal line's `<kept root letters>` (spec
    /// §5e *The successor's root rehearsal line*; fold J slice J2): when not
    /// empty, the line is the last of the notes of each kit whose role is
    /// `creator`. `create` fills it on a `--supersedes` run without `--root
    /// -` given `--root-letters` whose card keeps a root-made seat other than
    /// `@<h>`; empty by default: no line.
    pub successor_rehearsal: Vec<u8>,
````

````
    /// The successor's root rehearsal line's roots, each with \<root n's
    /// letters\> (spec §5e *The successor's root rehearsal line*; fold J
    /// slice J2; W-14 stage 1: one command per root): when not empty, the
    /// line is the last of the notes of each kit whose role is `creator`.
    /// `create` fills it on a `--supersedes` run without `--root -` given
    /// `--root-letters` whose card keeps a root-made seat other than `@<h>`;
    /// empty by default: no line.
    pub successor_rehearsal: Vec<crate::chain_text::RootCardLetters>,
````

#### Edit P61: `crates/mr-codec/src/lost.rs` (replace)

````
    /// `--root-letters` (letters 1 … 15), `None` when not given.
    pub root_letters: Option<&'a BTreeSet<u8>>,
````

````
    /// `--root-letters`' values, read together (W-14 stage 1; `None` when
    /// not given): every rule here reads their union.
    pub root_letters: Option<&'a crate::chain_text::RootLetters>,
````

#### Edit P62: `crates/mr-codec/src/lost.rs` (replace)

````
    let in_rl = |l: u8| input.root_letters.is_some_and(|r| r.contains(&l));
````

````
    let union: Option<BTreeSet<u8>> = input.root_letters.map(|r| r.union());
    let in_rl = |l: u8| union.as_ref().is_some_and(|r| r.contains(&l));
````

#### Edit P63: `crates/mr-codec/src/lost_text.rs` (replace)

````
/// §5f step 5, AT34: `root` named without `--root-letters`.
pub const AT34: &str = "`root` needs `--root-letters`: copy the letters from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), or from the journal's setup page, as `--root-letters B,C,D`; without them `mr` cannot tell which seats the root made";
````

````
/// §5f step 5, AT34: `root` named without `--root-letters` (W-14 stage 1).
pub const AT34: &str = "`root` needs `--root-letters`: give the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed (one value per root, as `--root-letters B,C,D` for one root), or copy them from the journal's setup page; without them `mr` cannot tell which seats the root made";

/// `mr lost-or-stolen --root-letters`' help, both forms (spec §5f
/// *`--root-letters <value>`*; W-14 stage 1), its `\"` read as `"`.
pub const ROOT_LETTERS_HELP: &str = "The letters this set's roots made: the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed (one value `<n>:<letters>` per root, or the bare list when the set has one root; letters B to P, comma-separated); needed when `root` is named";
````

#### Edit P64: `crates/mr-codec/src/lost_text.rs` (replace)

````
        "`--root-letters`: letter {letter} fills no seat of the cards given (their letters: {letters}); copy the letters again from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), or from the journal's setup page; if {letter} is in them, give every card of this set with `--card`, retired cards included"
````

````
        "`--root-letters`: letter {letter} fills no seat of the cards given (their letters: {letters}); copy the values again (the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed), or from the journal's setup page; if {letter} is in them, give every card of this set with `--card`, retired cards included"
````

#### Edit P65: `crates/mr-codec/src/lost_text.rs` (replace)

````
        "; if a root made {letter}, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards"
````

````
        "; if a root made {letter}, its root plate still carries it: run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed"
````

#### Edit P66: `crates/mr-codec/src/lost_text.rs` (replace)

````
pub const AT47_ROOT_LETTERS_HINT: &str = "if a root made any seed of this set, add `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) after `--no-other-addenda` or the last `--card`: `create` then prints the root's move check, which runs before the card is engraved";
````

````
pub const AT47_ROOT_LETTERS_HINT: &str = "if a root made any seed of this set, add the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed, after `--no-other-addenda` or the last `--card`: `create` then prints each root's move check, which runs before the card is engraved";
````

#### Edit P67: `scripts/api-stub-check.sh` (replace)

````
# B1-1's crate-root line, and the stub's module.
printf '\nextern crate self as mr_codec;\n#[doc(hidden)]\n#[allow(missing_docs)]\npub mod api_stub;\n' >> "$wt/crates/mr-codec/src/lib.rs"
````

````
# The stub's module (B1-1's crate-root line `extern crate self as
# mr_codec;` is in lib.rs since 32ecf6bd; FOLLOWUPS
# `api-stub-check-extern-crate-dup`).
printf '\n#[doc(hidden)]\n#[allow(missing_docs)]\npub mod api_stub;\n' >> "$wt/crates/mr-codec/src/lib.rs"
````

#### Edit P68: `scripts/api-stub/cli_stub.rs` (replace)

````
        let crate::create::CreateArgs { template, template_preset, shapes, room, addendum_to, supersedes, replace, card, no_other_addenda, no_other_retired_cards, shape_flag_order, root, root_label_set_id, root_first_card, root_letters, epochs, delta_blocks, delta_seconds, height, time, keys, round, sibling, sibling_keys, no_other_cards_on_these_paths, min_lead, accept_deadline, small_delta, accept_stub_mismatch, accept_tip, slots, preset, anchor_height, anchor_time, seat_map, word1, accept_typed_letter, same_seed, lockup_slot, lockup_no_window, reorder_slot, far_slot, open_slot, accept_set_end, accept_anchor, own_wallet, check_all_epochs, role, heir_card, seeds, passphrase, accept_12_word, no_fingerprints, horizon, min_deposit, bundle_card, bundle_account, hot_child, hot, hot_on, hot_record, hot_key, hot_parent_passphrase, hot_parent_fp, retire_child, first_hot_child, compromised, hot_cold_seed, heir_holds_hot_path, card_order, key_owner } = self;
````

````
        let crate::create::CreateArgs { template, template_preset, shapes, room, addendum_to, supersedes, replace, card, no_other_addenda, no_other_retired_cards, shape_flag_order, root, root_label_set_id, root_first_card, root_letters, grown, epochs, delta_blocks, delta_seconds, height, time, keys, round, sibling, sibling_keys, no_other_cards_on_these_paths, min_lead, accept_deadline, small_delta, accept_stub_mismatch, accept_tip, slots, preset, anchor_height, anchor_time, seat_map, word1, accept_typed_letter, same_seed, lockup_slot, lockup_no_window, reorder_slot, far_slot, open_slot, accept_set_end, accept_anchor, own_wallet, check_all_epochs, role, heir_card, seeds, passphrase, accept_12_word, no_fingerprints, horizon, min_deposit, bundle_card, bundle_account, hot_child, hot, hot_on, hot_record, hot_key, hot_parent_passphrase, hot_parent_fp, retire_child, first_hot_child, compromised, hot_cold_seed, heir_holds_hot_path, card_order, key_owner } = self;
````

#### Edit P69: `scripts/api-stub/cli_stub.rs` (replace)

````
            root_letters: take(root_letters),
````

````
            root_letters: take(root_letters),
            grown: take(grown),
````

#### Edit P70: `scripts/api-stub/lib_stub.rs` (replace)

````
            /// The letters of the root-made seats on a later card (`--root-letters`): letters B … P, each once.
            pub root_letters: Option<std::collections::BTreeSet<u8>>,
````

````
            /// The values of `--root-letters` on a later card, as parsed, one entry
            /// per value in command-line order: `None` for the bare list, `Some(n)`
            /// for `<n>:`, with its letters B … P (1 … 15), each once; empty when
            /// not given (spec §5e *Root-made seats: `--root-letters`*; W-14 stage
            /// 1).
            pub root_letters: Vec<(Option<usize>, std::collections::BTreeSet<u8>)>,
            /// The values of `--grown` on a later card, one entry per value; empty
            /// when not given (spec §5e *`--grown none`*; W-14 stage 1).
            pub grown: Vec<mr_codec::chain_text::GrownValue>,
````

#### Edit P71: `scripts/api-stub/lib_stub.rs` (replace)

````
                    root_letters: Default::default(),
````

````
                    root_letters: Default::default(),
                    grown: Default::default(),
````

