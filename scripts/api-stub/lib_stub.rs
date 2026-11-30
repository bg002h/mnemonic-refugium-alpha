//! Signature stub of `design/SPEC_mr_codec_api.md` (machine check, section 11).
//!
//! `scripts/api-stub-check.sh` mounts this file as `mr_codec::api_stub` in a
//! scratch worktree and runs `cargo check --locked`. It holds every NEW type and
//! function signature the spec adds to `mr-codec`, at the path it will have once
//! the build is done, with `stub::` standing for `crate::` (so `stub::app::io`
//! is the real `mr_codec::app::io`). Bodies are the spec's own text where the
//! spec gives one (`ScriptedIo`, `Report::printed`, `Outcome`, the `api`
//! functions, `ask_root_passphrase`); `todo!()` where the body is moved code.
//! What it does NOT check: the moved code itself (it compiles in `mr-cli`
//! today), that the `todo!()` bodies match, and the CLI side (`cli_stub.rs`,
//! which the check no longer compiles since W-14 stage 2's spec PR: FOLLOWUPS
//! `api-stub-check-cli-stub-duplicates`).
#![allow(dead_code, unused_variables)]

use super::api_stub as stub;

/// Stand-ins for moved code: the real items move from `mr-cli` unchanged.
pub mod app {
    /// `app/common.rs`: `Failure` and `Report` as they are in `mr-cli` (fields
    /// verbatim), plus B4's `Stream`, `Printed` and `Report::printed` (new).
    pub mod common {
        use zeroize::Zeroizing;

        /// Verbatim fields of `mr-cli`'s `Failure`.
        #[derive(Debug)]
        pub struct Failure {
            /// The exit code.
            pub code: u8,
            /// The message, printed as `mr: <message>`.
            pub message: String,
            /// The `--word1` refusal's kept text.
            pub keep: Option<String>,
        }

        impl Failure {
            /// Stand-in for the moved `Failure::fail`.
            pub fn fail(message: impl Into<String>) -> Failure {
                Failure { code: super::exit_codes::FAILURE, message: message.into(), keep: None }
            }
        }

        impl From<mr_codec::Error> for Failure {
            fn from(e: mr_codec::Error) -> Self {
                Failure::fail(e.to_string())
            }
        }

        /// Verbatim fields of `mr-cli`'s `Report`.
        #[derive(Default)]
        pub struct Report {
            /// Lines for stdout.
            pub out: Vec<String>,
            /// Warnings for stderr (printed `warning: …`).
            pub warnings: Vec<String>,
            seed_prints: Zeroizing<Vec<String>>,
            /// Notes for stderr, printed as they are.
            pub notes: Vec<String>,
            /// Lines for stderr printed after everything else.
            pub trailer: Vec<String>,
            usage_quiet: Vec<String>,
        }

        impl std::fmt::Debug for Report {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                // Stand-in for the moved impl: the seed prints by count only.
                f.debug_struct("Report")
                    .field("out", &self.out)
                    .field("warnings", &self.warnings)
                    .field("seed_prints", &format_args!("[{} lines]", self.seed_prints.len()))
                    .field("notes", &self.notes)
                    .field("trailer", &self.trailer)
                    .finish()
            }
        }

        impl Report {
            /// Stand-in for the moved `Report::drop_usage_quiet`.
            pub fn drop_usage_quiet(&mut self) {
                let quiet = std::mem::take(&mut self.usage_quiet);
                self.trailer.retain(|t| !quiet.contains(t));
            }
        }

        /// B4: which stream a printed line goes to.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Stream {
            /// Standard output.
            Stdout,
            /// Standard error.
            Stderr,
        }

        /// B4: one line `mr` prints for a report, in print order.
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub struct Printed<'a> {
            /// Its stream.
            pub stream: Stream,
            /// Whether it is a line of the seed-print channel (secret).
            pub seed_print: bool,
            /// Its text, without the line end (a warning with its `warning: `).
            pub text: std::borrow::Cow<'a, str>,
        }

        impl Report {
            /// B4: every line `Report::write` prints, in its fixed order whatever
            /// order they were added in: the seed prints (so the "seed n read as"
            /// lines always come first, review M11 r2 N-n-2), the notes, the
            /// warnings (each `warning: …`), the stdout lines, the trailer.
            pub fn printed(&self) -> Vec<Printed<'_>> {
                use std::borrow::Cow;
                let mut v = Vec::new();
                for p in self.seed_prints.iter() {
                    v.push(Printed { stream: Stream::Stderr, seed_print: true, text: Cow::Borrowed(p.as_str()) });
                }
                for n in &self.notes {
                    v.push(Printed { stream: Stream::Stderr, seed_print: false, text: Cow::Borrowed(n.as_str()) });
                }
                for w in &self.warnings {
                    v.push(Printed { stream: Stream::Stderr, seed_print: false, text: Cow::Owned(format!("warning: {w}")) });
                }
                for l in &self.out {
                    v.push(Printed { stream: Stream::Stdout, seed_print: false, text: Cow::Borrowed(l.as_str()) });
                }
                for t in &self.trailer {
                    v.push(Printed { stream: Stream::Stderr, seed_print: false, text: Cow::Borrowed(t.as_str()) });
                }
                v
            }
        }
    }

    /// `app/exit_codes.rs` (moved constants).
    pub mod exit_codes {
        /// Moved.
        pub const SUCCESS: u8 = 0;
        /// Moved.
        pub const FAILURE: u8 = 1;
        /// Moved.
        pub const USAGE: u8 = 2;
    }

    /// `app/export.rs`: the moved `ChildArg` (verbatim) and `run`'s new signature.
    pub mod export {
        use super::common::{Failure, Report};
        use super::io::Io;
        use super::request::ExportRequest;
        use mr_codec::header::ChildLength;
        use mr_codec::Network;

        /// `--child <n>=<letter>/<len>/<i>` (moved verbatim).
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct ChildArg {
            /// The given seed's input position.
            pub n: usize,
            /// The parent's letter.
            pub parent: u8,
            /// The child's length.
            pub length: ChildLength,
            /// The child's index.
            pub index: u32,
        }

        /// B2: `export::run` with `io` last.
        pub fn run(a: &ExportRequest, network: Network, r: &mut Report, io: &mut dyn Io) -> Result<u8, Failure> {
            todo!("moved code")
        }
    }

    /// `app/create.rs`: `run`'s and `run_upgrade`'s new signatures.
    pub mod create {
        use super::common::{Failure, Report};
        use super::io::Io;
        use super::request::CreateRequest;
        use mr_codec::Network;

        /// B2: `create::run` with `io` last.
        pub fn run(a: &CreateRequest, network: Network, r: &mut Report, io: &mut dyn Io) -> Result<u8, Failure> {
            todo!("moved code")
        }
    }

    /// `app/verify.rs`: `run`'s new signature.
    pub mod verify {
        use super::common::{Failure, Report};
        use super::io::Io;
        use super::request::VerifyRequest;
        use mr_codec::Network;

        /// B2: `verify::run` with `io` last.
        pub fn run(a: &VerifyRequest, network: Network, r: &mut Report, io: &mut dyn Io) -> Result<u8, Failure> {
            todo!("moved code")
        }
    }

    /// `app/address.rs`: `run`'s new signature.
    pub mod address {
        use super::common::{Failure, Report};
        use super::io::Io;
        use super::request::{AddressRequest, FirstReceivableEpochRequest};
        use mr_codec::Network;

        /// B2: `address::run` with `io` last.
        pub fn run(a: &AddressRequest, network: Network, r: &mut Report, io: &mut dyn Io) -> Result<u8, Failure> {
            todo!("moved code")
        }

        /// API §3.10: the body of `api::first_receivable_epoch`.
        pub fn first_receivable_epoch(a: &FirstReceivableEpochRequest, network: Network, r: &mut Report) -> Result<Option<u64>, Failure> {
            todo!("section 3.10's steps")
        }
    }

    /// `app/seat.rs`: the moved `impl SeedArgs` block, renamed `impl SeedView<'_>`
    /// (B1-4); signatures as at the base.
    pub mod seat {
        use super::common::{Failure, Report};
        use super::request::SeedView;
        use mr_codec::seeds::{SeedOptions, SeedSet};

        impl SeedView<'_> {
            /// Moved (`SeedArgs::count`).
            pub fn count(&self) -> usize {
                todo!("moved code")
            }
            /// Moved (`SeedArgs::read`).
            pub fn read(&self, r: &mut Report) -> Result<Option<SeedSet>, Failure> {
                todo!("moved code")
            }
            /// Moved (`SeedArgs::read_mapped`).
            pub fn read_mapped(&self, r: &mut Report, map: impl Fn(mr_codec::Error) -> Failure) -> Result<Option<SeedSet>, Failure> {
                todo!("moved code")
            }
            /// Moved (`SeedArgs::read_with`).
            pub fn read_with(&self, r: &mut Report, base: SeedOptions, map: impl Fn(mr_codec::Error) -> Failure) -> Result<Option<SeedSet>, Failure> {
                todo!("moved code")
            }
        }
    }

    /// `app/request.rs` (B1, new): the request types.
    pub mod request {
        use super::common::{Failure, Report};
        use super::export::ChildArg;
        use mr_codec::seeds::{SeedOptions, SeedSet};

        /// `mr create`'s inputs (spec §7 `create`), one field per flag of `CreateArgs`, same
        /// names and types. **Secret**: `passphrase`, `word1` and `hot_record` carry seed
        /// material, so this has no `Clone` and no `Debug`, and they are scrubbed on drop
        /// (the seeds by `SeedRequest`).
        pub struct CreateRequest {
            /// The template (BIP 388 form, `@j` placeholders in any order).
            pub template: Option<String>,
            /// A template preset instead of a template: owner-heir, 2of3-heir,
            /// 3of5-2heirs, or any of them with `-tr` (taproot under
            /// `UNSPENDABLE(liana)`).
            pub template_preset: Option<String>,
            /// The card's shapes, one block per shape (`template` in card seats or
            /// `preset`, `slots`, `epochs`, `delta-*`, `anchor-*`, `own-wallet`;
            /// blocks separated by an empty line), in place of the template and
            /// its table flags.
            pub shapes: Option<std::path::PathBuf>,
            /// The slots kept for later shapes (`--room`).
            pub room: Option<u16>,
            /// Make an addendum of the live base card given, its shapes from
            /// `--shapes` (required; spec §5d).
            pub addendum_to: Option<String>,
            /// Make a successor of the live base card given: a carry-over
            /// successor without `--room`, a room successor with it (spec §5d).
            pub supersedes: Option<String>,
            /// A seat the successor replaces, in card seats (repeatable; only with
            /// `--supersedes`).
            pub replace: Vec<String>,
            /// Another card of the chain: each addendum of the live base card and
            /// any retired card (repeatable; one card per value, a chunked card's
            /// strings in one value separated by spaces).
            pub card: Vec<String>,
            /// Attest that the live base card has no addendum (required when no
            /// `--card` is an addendum of it).
            pub no_other_addenda: bool,
            /// Attest that every retired card of the chain is given with `--card`
            /// (required when the live base card is a successor).
            pub no_other_retired_cards: bool,
            /// The flags a carry-over successor refuses, in command-line order
            /// (spec §5d *The shapes a room successor takes*: "the first such flag
            /// on the command line"), recorded by `CreateArgs::record_order`.
            pub shape_flag_order: Vec<String>,
            /// A root, typed at its prompt (fold I, spec §7 `create`): give `-` once
            /// per root; its words or ms1 string go on stdin, never an argument.
            pub root: Vec<String>,
            /// Put the card's set id on every root plate's label (T24; only with
            /// `--root -`).
            pub root_label_set_id: bool,
            /// Confirm that no card was ever made from the roots given (`--root-first-card`).
            pub root_first_card: bool,
            /// The values of `--root-letters` on a later card, as parsed, one entry
            /// per value in command-line order: `None` for the bare list, `Some(n)`
            /// for `<n>:`, with its letters B … P (1 … 15), each once; empty when
            /// not given (spec §5e *Root-made seats: `--root-letters`*; W-14 stage
            /// 1).
            pub root_letters: Vec<(Option<usize>, std::collections::BTreeSet<u8>)>,
            /// The values of `--grown` on a later card, one entry per value; empty
            /// when not given (spec §5e *`--grown none`*; W-14 stage 1).
            pub grown: Vec<mr_codec::chain_text::GrownValue>,
            /// Admit a delta that no slot uses (anchor-only epochs).
            pub epochs: bool,
            /// The height delta Δ in blocks (a preset's default: 65,536).
            pub delta_blocks: Option<u32>,
            /// The time delta Δ in seconds.
            pub delta_seconds: Option<u32>,
            /// The tip's block height (`blocks` in your node's `bitcoin-cli getblockchaininfo`).
            pub height: Option<u32>,
            /// The tip's median time past, unix seconds (any u32) (`mediantime` in your node's `bitcoin-cli getblockchaininfo`).
            pub time: Option<u32>,
            /// The keys (`--keys`, `--keys-file`).
            pub keys: KeyRequest,
            /// Every seat's key round (`<r>`), or one seat's (`@j=<r>`, typed
            /// numbering); default 0.
            pub round: Vec<String>,
            /// An existing card of the owner's on these origin paths, or a hot-child
            /// history card (a chunked card's strings in one value, separated by
            /// spaces); repeat for each card.
            pub sibling: Vec<String>,
            /// The keys of the `--sibling` or `--bundle-card` before it (mk1 plates
            /// or records), for the collision test.
            pub sibling_keys: Vec<String>,
            /// Attest that no other card of yours is on these origin paths.
            pub no_other_cards_on_these_paths: bool,
            /// The minimum lead, in days (default 30; 0 admitted).
            pub min_lead: u32,
            /// Accept a deadline already past or closer than --min-lead.
            pub accept_deadline: bool,
            /// Accept a delta below 16,384 blocks or 9,830,400 s.
            pub small_delta: bool,
            /// Take a plate whose policy-id stub is not this card's.
            pub accept_stub_mismatch: bool,
            /// Accept a tip whose height and time disagree with this release's
            /// anchor by more than 180 days.
            pub accept_tip: bool,
            /// The slot table as a rows file: one row per line, one operation per
            /// unit in `mr units` order.
            pub slots: Option<std::path::PathBuf>,
            /// The slot table as a preset: none or classic.
            pub preset: Option<String>,
            /// The height anchor (a height delta with no template height after()).
            pub anchor_height: Option<u32>,
            /// The time anchor (a time delta with no template time after()).
            pub anchor_time: Option<u32>,
            /// One seed letter per stored seat, comma-separated (e.g. A,C,F).
            pub seat_map: Option<String>,
            /// One seat's letter from its seed's first word (`@j=<word>`, typed
            /// numbering).
            pub word1: Vec<String>,
            /// Admit a typed letter nothing confirms on a card without fingerprints
            /// (`@j`, typed numbering).
            pub accept_typed_letter: Vec<String>,
            /// Accept two seats of the template filled by one seed.
            pub same_seed: bool,
            /// Accept a lock-up slot (no path spends without a lock).
            pub lockup_slot: bool,
            /// Accept a lock-up window shorter than --min-lead.
            pub lockup_no_window: bool,
            /// Accept a row whose paths open in another order than at slot 0.
            pub reorder_slot: bool,
            /// Accept a row whose path opens 5 years or more after slot 0's.
            pub far_slot: bool,
            /// Accept an open own-wallet row (sets its open-consent bit).
            pub open_slot: bool,
            /// Accept a slot or time delta that ends before the tip plus the
            /// horizon.
            pub accept_set_end: bool,
            /// Accept an anchor before the tip or beyond the tip plus the horizon.
            pub accept_anchor: bool,
            /// Mark rows as their own wallets (slots, comma-separated).
            pub own_wallet: Vec<usize>,
            /// Run the reorder and lock-up window tests to each row's last valid
            /// epoch, not two horizons past the tip.
            pub check_all_epochs: bool,
            /// A participant: `<name>=creator|heir|cosigner:<seeds>` or
            /// `<name>=helper`; one per participant.
            pub role: Vec<String>,
            /// An heir role's card mode: `<name>=sealed|executor:<helper>|open`
            /// (default `sealed`: the card and the kit's mk1 plates in a
            /// tamper-evident bag in the kit).
            pub heir_card: Vec<String>,
            /// The seeds and their per-seed flags (`--seeds`, `--seed-language`, `--accept-seed-language`).
            pub seeds: SeedRequest,
            /// A seed's BIP-39 passphrase, by input position (`<n>=…`) or by a letter
            /// one given seed has.
            pub passphrase: Vec<String>,
            /// Accept 12-word seed n.
            pub accept_12_word: Vec<usize>,
            /// Leave out the Fingerprints TLV.
            pub no_fingerprints: bool,
            /// The heir's default scan horizon in years (11 … 63; 10 is the default,
            /// written by omitting the field).
            pub horizon: Option<u32>,
            /// The minimum sensible deposit to print, in sat.
            pub min_deposit: Option<u64>,
            /// A bundle card (mr1 or md1): the list names it, and it is a sibling
            /// too; repeat for each.
            pub bundle_card: Vec<String>,
            /// A bundle account `<seed>:<purpose>:<n>` (a letter or `held`).
            pub bundle_account: Vec<String>,
            /// Derive the hot child from the seed with this letter: `<letter>:<12|24>`.
            pub hot_child: Option<String>,
            /// The hot seat (`@j`, typed numbering): the hot child fills it.
            pub hot: Option<String>,
            /// Share the hot device with a given card (its set id or 32-bit
            /// prefix); without `--hot`, name that card's cheap hot wallet on this
            /// card (the sharing form).
            pub hot_on: Vec<String>,
            /// The hot child's public record in place of its parent seed:
            /// `<letter>/<12|24>/<i>=<word>`, the child's word 1 (repeat for each
            /// child tried and not used; the highest index at `--hot-child`'s
            /// length is the hot child).
            pub hot_record: Vec<String>,
            /// The hot child's `[fingerprint/path]xpub` records, one per path: its
            /// BIP 86, 84, 49 and 44 accounts and the hot seat's path.
            pub hot_key: Vec<String>,
            /// Whether seed L had a passphrase when the hot child was made.
            pub hot_parent_passphrase: Option<String>,
            /// Seed L's master fingerprint, with the passphrase the child was made
            /// with, as its signer shows it (eight hex digits).
            pub hot_parent_fp: Option<String>,
            /// A retired child of the parent: `<letter>/<12|24>/<i>`.
            pub retire_child: Vec<String>,
            /// Attest that this is the parent's first hot child.
            pub first_hot_child: Vec<String>,
            /// Declare a given card compromised (its set id or 32-bit prefix).
            pub compromised: Vec<String>,
            /// Accept a seed on a short single-key path and in a quorum of one
            /// template.
            pub hot_cold_seed: bool,
            /// Admit an heir role listing `hot` whose slot-0 spend-today test fires
            /// only with the hot seat.
            pub heir_holds_hot_path: bool,
            /// Accept paths opening in 2046 or later (`--accept-late-unlock`);
            /// does not override the post-2140 refusal.
            pub accept_late_unlock: bool,
            /// The given cards in command-line order: (`--bundle-card`?, index in
            /// its flag's list). Filled by `CreateArgs::record_order`.
            pub card_order: Vec<(bool, usize)>,
            /// For each `--sibling-keys` value, the index in `card_order` of the
            /// card flag before it (`None`: before any card flag).
            pub key_owner: Vec<Option<usize>>,
        }

        impl Default for CreateRequest {
            fn default() -> Self {
                CreateRequest {
                    template: Default::default(),
                    template_preset: Default::default(),
                    shapes: Default::default(),
                    room: Default::default(),
                    addendum_to: Default::default(),
                    supersedes: Default::default(),
                    replace: Default::default(),
                    card: Default::default(),
                    no_other_addenda: Default::default(),
                    no_other_retired_cards: Default::default(),
                    shape_flag_order: Default::default(),
                    root: Default::default(),
                    root_label_set_id: Default::default(),
                    root_first_card: Default::default(),
                    root_letters: Default::default(),
                    grown: Default::default(),
                    epochs: Default::default(),
                    delta_blocks: Default::default(),
                    delta_seconds: Default::default(),
                    height: Default::default(),
                    time: Default::default(),
                    keys: Default::default(),
                    round: Default::default(),
                    sibling: Default::default(),
                    sibling_keys: Default::default(),
                    no_other_cards_on_these_paths: Default::default(),
                    min_lead: 30,
                    accept_deadline: Default::default(),
                    small_delta: Default::default(),
                    accept_stub_mismatch: Default::default(),
                    accept_tip: Default::default(),
                    slots: Default::default(),
                    preset: Default::default(),
                    anchor_height: Default::default(),
                    anchor_time: Default::default(),
                    seat_map: Default::default(),
                    word1: Default::default(),
                    accept_typed_letter: Default::default(),
                    same_seed: Default::default(),
                    lockup_slot: Default::default(),
                    lockup_no_window: Default::default(),
                    reorder_slot: Default::default(),
                    far_slot: Default::default(),
                    open_slot: Default::default(),
                    accept_set_end: Default::default(),
                    accept_anchor: Default::default(),
                    own_wallet: Default::default(),
                    check_all_epochs: Default::default(),
                    role: Default::default(),
                    heir_card: Default::default(),
                    seeds: Default::default(),
                    passphrase: Default::default(),
                    accept_12_word: Default::default(),
                    no_fingerprints: Default::default(),
                    horizon: Default::default(),
                    min_deposit: Default::default(),
                    bundle_card: Default::default(),
                    bundle_account: Default::default(),
                    hot_child: Default::default(),
                    hot: Default::default(),
                    hot_on: Default::default(),
                    hot_record: Default::default(),
                    hot_key: Default::default(),
                    hot_parent_passphrase: Default::default(),
                    hot_parent_fp: Default::default(),
                    retire_child: Default::default(),
                    first_hot_child: Default::default(),
                    compromised: Default::default(),
                    hot_cold_seed: Default::default(),
                    heir_holds_hot_path: Default::default(),
                    accept_late_unlock: Default::default(),
                    card_order: Default::default(),
                    key_owner: Default::default(),
                }
            }
        }

        impl Drop for CreateRequest {
            fn drop(&mut self) {
                use zeroize::Zeroize;
                self.passphrase.zeroize();
                self.word1.zeroize();
                self.hot_record.zeroize();
            }
        }

        /// `mr verify`'s inputs, one field per flag of `VerifyArgs`. **Secret**: `hot_record`
        /// may carry the child's word 1 and `passphrase` is seed L's, so this has no `Clone`
        /// and no `Debug`, and both are scrubbed on drop.
        #[derive(Default)]
        pub struct VerifyRequest {
            /// The card's strings (one, or each chunk of a chunked card).
            pub card: Vec<String>,
            /// Check `--seeds` against the seat-key lines of a sealed or
            /// executor-mode heir's kit, reading no card: a file, or the text
            /// itself; only lines that begin "seat key:" are read.
            pub seat_lines: Option<String>,
            /// Fails unless the card's set id is ID (16 hex digits).
            pub set_id: Option<String>,
            /// Fails unless the card digest is D (16 hex digits, not `export`'s
            /// 8-digit `[card …]` prefix): proves this engraving.
            pub digest: Option<String>,
            /// Checks that member (0, 0) matches this md1 card (its strings in one
            /// value, separated by spaces).
            pub against: Option<String>,
            /// The keys (`--keys`, `--keys-file`).
            pub keys: KeyRequest,
            /// The seeds and their per-seed flags (`--seeds`, `--seed-language`, `--accept-seed-language`).
            pub seeds: SeedRequest,
            /// The `--seat-check` values.
            pub seat_checks: SeatCheckRequest,
            /// The other cards of the chain (`--card`).
            pub chain: ChainRequest,
            /// The parentage form: the hot child's public record this card was
            /// minted from, `<letter>/<12|24>/<i>[=<word>]` (its word 1 optional).
            pub hot_record: Option<String>,
            /// The hot child's `[fingerprint/path]xpub` records, as the mint was
            /// given them.
            pub hot_key: Vec<String>,
            /// Whether seed L had a passphrase when the hot child was made.
            pub hot_parent_passphrase: Option<String>,
            /// Seed L's BIP-39 passphrase, by its input position (`<n>=…`) or its
            /// letter, in place of the prompt (the parentage form only; it stays in
            /// the shell's history).
            pub passphrase: Vec<zeroize::Zeroizing<String>>,
            /// The flag that gave `passphrase` entry k (`"--passphrase-stdin"` or
            /// `"--passphrase-file"`); an entry with no flag at its index is
            /// `--passphrase`'s.
            pub passphrase_flag: Vec<&'static str>,
            /// Seed L's master fingerprint, as the mint was given it.
            pub hot_parent_fp: Option<String>,
            /// A history card the mint was given with `--sibling` (a chunked
            /// card's strings in one value, separated by spaces).
            pub sibling: Vec<String>,
            /// The keys of the `--sibling` or `--bundle-card` before it.
            pub sibling_keys: Vec<String>,
            /// A history card the mint was given with `--bundle-card`.
            pub bundle_card: Vec<String>,
            /// A retired child of the parent, as the mint was given it.
            pub retire_child: Vec<String>,
            /// A given card declared compromised, as the mint was given it.
            pub compromised: Vec<String>,
            /// `--first-hot-child`, as the mint was given it.
            pub first_hot_child: Vec<String>,
            /// `--hot-on`, as the mint was given it.
            pub hot_on: Vec<String>,
            /// The given cards in command-line order (`create`'s
            /// `crate::create::CreateArgs::card_order`).
            pub card_order: Vec<(bool, usize)>,
            /// For each `--sibling-keys` value, the card flag before it.
            pub key_owner: Vec<Option<usize>>,
        }

        impl Drop for VerifyRequest {
            fn drop(&mut self) {
                use zeroize::Zeroize;
                self.hot_record.zeroize();
                self.passphrase.zeroize();
            }
        }

        /// `mr export`'s inputs, one field per flag of `ExportArgs`. Holds a `SeedRequest`,
        /// so no `Clone` and no `Debug`.
        #[derive(Default)]
        pub struct ExportRequest {
            /// The card's strings (one, or each chunk of a chunked card).
            pub card: Vec<String>,
            /// Another card of the bundle or of this set's chain, scanned with the
            /// same keys or seeds (a chunked card's strings in one value, separated
            /// by spaces); repeat for each card.
            pub more: Vec<String>,
            /// The keys (`--keys`, `--keys-file`).
            pub keys: KeyRequest,
            /// The seeds and their per-seed flags (`--seeds`, `--seed-language`, `--accept-seed-language`).
            pub seeds: SeedRequest,
            /// A seed's BIP-39 passphrase, each entry `<n>=<passphrase>` (n the
            /// seed's input position or a letter one given seed has), read and
            /// checked by the caller (spec §18 item 8).
            pub passphrase: Vec<zeroize::Zeroizing<String>>,
            /// The flag that gave `passphrase` entry k (`"--passphrase-stdin"` or
            /// `"--passphrase-file"`), which the refusals of that entry name; an
            /// entry with no flag at its index is `--passphrase`'s.
            pub passphrase_flag: Vec<&'static str>,
            /// The tip's block height (with --time; `blocks` in your node's
            /// `bitcoin-cli getblockchaininfo`): the default scan, epochs 0 … e_hi.
            pub height: Option<u32>,
            /// The tip's median time past, unix seconds (with --height; `mediantime`
            /// in your node's `bitcoin-cli getblockchaininfo`).
            pub time: Option<u32>,
            /// The horizon in years (default: the card's horizon field, else 10).
            pub horizon: Option<u32>,
            /// Scan epochs a … b (inclusive) instead of the default range.
            pub epochs: Option<(u64, u64)>,
            /// Scan every valid epoch.
            pub exhaustive: bool,
            /// Emit window k of the run (k ≥ 1, or 0 with a target; at most
            /// 2,147,482), optionally narrowed to targets, repeated with one k:
            /// `[<digest prefix>:]<e>/<s>`, or a bundle entry (`held:84:0`,
            /// `C:84:0`, `A/24/0:86:0`). SAME_ARGUMENTS, in a command `export`
            /// prints, is this run's arguments less its --next, --heir-file and
            /// --history values.
            pub next: Vec<mr_codec::export::Next>,
            /// Check history, spent or not: the gap-20 address-index output and the
            /// Core rescan, instead of the quick scan.
            pub history: bool,
            /// Declare given seed n to be the child `<letter>/<len>/<i>` a bundle
            /// entry names (e.g. `2=A/24/0`), as a `hot` kit's child plate reads.
            pub child: Vec<ChildArg>,
            /// Export every seating of the undecided seats, up to K! of them
            /// (default K = 4, i.e. 24).
            pub try_seatings: Option<u32>,
            /// Also write window 0's calls, headed by the set id, card digest, tip,
            /// horizon and epoch range, to this file: a pre-exported fallback whose
            /// scan calls need no `mr` and whose spend lines run `mr member` (it
            /// holds every descriptor, so every address).
            pub heir_file: Option<std::path::PathBuf>,
            /// Leave out the child discovery scan (account 0 of each given seed's
            /// BIP-85 children 0 … 15, both lengths, four purposes).
            pub no_child_discovery: bool,
            /// Use seeds nothing on the card confirms.
            pub accept_unconfirmed_seeds: bool,
            /// The `--seat-check` values.
            pub seat_checks: SeatCheckRequest,
        }

        /// `mr address`'s inputs, one field per flag of `AddressArgs`. Holds a `SeedRequest`,
        /// so no `Clone` and no `Debug`.
        #[derive(Default)]
        pub struct AddressRequest {
            /// The card's strings (one, or each chunk of a chunked card).
            pub card: Vec<String>,
            /// The epoch E.
            pub epoch: u64,
            /// The slot S.
            pub slot: usize,
            /// The shape k of a card with two or more shapes (0 … K − 1; default
            /// 0).
            pub shape: Option<usize>,
            /// The address index I (unhardened: 0 … 2,147,483,647).
            pub index: u32,
            /// The keys (`--keys`, `--keys-file`).
            pub keys: KeyRequest,
            /// The seeds and their per-seed flags (`--seeds`, `--seed-language`, `--accept-seed-language`).
            pub seeds: SeedRequest,
            /// A seed's BIP-39 passphrase, each entry `<n>=<passphrase>` (n the
            /// seed's input position or a letter one given seed has), read and
            /// checked by the caller (spec §18 item 8).
            pub passphrase: Vec<zeroize::Zeroizing<String>>,
            /// The flag that gave `passphrase` entry k (`"--passphrase-stdin"` or
            /// `"--passphrase-file"`), which the refusals of that entry name; an
            /// entry with no flag at its index is `--passphrase`'s.
            pub passphrase_flag: Vec<&'static str>,
            /// The tip (`--height`, `--time`, `--accept-tip`).
            pub tip: TipRequest,
            /// The change chain (/c+1/*) instead of the receive chain.
            pub change: bool,
            /// The guardrail consents and `--min-lead`.
            pub guards: GuardRequest,
            /// Seat a plate whose policy-id stub is not this card's.
            pub accept_stub_mismatch: bool,
            /// Use seeds nothing on the card confirms.
            pub accept_unconfirmed_seeds: bool,
            /// The `--seat-check` values.
            pub seat_checks: SeatCheckRequest,
            /// The minimum sensible deposit to print, in sat (replaces the
            /// reference figure).
            pub min_deposit: Option<u64>,
            /// Declare this card's hot device lost or stolen (§7a): refuses at every
            /// row.
            pub compromised: bool,
            /// The other cards of the chain (`--card`).
            pub chain: ChainRequest,
            /// The card's digest (16 hex digits), given only once every holder has
            /// told you that `mr verify --digest` passed at their kit: an address of
            /// an addendum or a successor needs it.
            pub kits_updated: Option<String>,
        }

        /// `--keys` and `--keys-file` (`KeyArgs`).
        #[derive(Debug, Default, Clone)]
        pub struct KeyRequest {
            /// Keys: mk1 plates (in groups or not, as `mk encode` prints them; a
            /// chunked plate's strings in one value, separated by spaces, or as
            /// values one after another) or `[fingerprint/path]xpub` records, each
            /// optionally `@i=`-bound.
            pub keys: Vec<String>,
            /// A file of keys: one key per line (a plate or a record, with its
            /// `@i=` binding where it has one), a chunked plate's strings as
            /// consecutive lines.
            pub keys_file: Option<std::path::PathBuf>,
        }

        /// `--seeds` and its per-seed flags (`SeedArgs`). **Secret**: the seeds are ms1
        /// strings or BIP-39 words, so this has no `Clone`, its `Debug` shows only how many
        /// seeds were given, and the strings are scrubbed on drop.
        #[derive(Default)]
        pub struct SeedRequest {
            /// Seeds, seed 1 first: each an ms1 plate or BIP-39 words; a seed's
            /// words separated by spaces, seeds separated by commas.
            pub seeds: Vec<String>,
            /// The wordlist of seed n: `<n>=<lang>` (english, japanese, korean,
            /// spanish, chinese-simplified, chinese-traditional, french, italian,
            /// czech, portuguese).
            pub seed_language: Vec<(usize, mr_codec::seeds::SeedLanguage)>,
            /// Consent to use seed n in a language other than English.
            pub accept_seed_language: Vec<usize>,
        }

        impl std::fmt::Debug for SeedRequest {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.debug_struct("SeedRequest")
                    .field("seeds", &format_args!("[{} seeds]", self.seeds.len()))
                    .field("seed_language", &self.seed_language)
                    .field("accept_seed_language", &self.accept_seed_language)
                    .finish()
            }
        }

        impl Drop for SeedRequest {
            fn drop(&mut self) {
                use zeroize::Zeroize;
                self.seeds.zeroize();
            }
        }

        /// The seeds of a `SeedArgs` or a `SeedRequest`, borrowed: `seat.rs`'s seed reading
        /// (the moved `impl SeedArgs` block, rule B1-4) runs on it, so neither twin copies
        /// a seed.
        #[derive(Clone, Copy)]
        pub struct SeedView<'a> {
            /// The `--seeds` values, as given.
            pub seeds: &'a [String],
            /// The `--seed-language` values.
            pub seed_language: &'a [(usize, mr_codec::seeds::SeedLanguage)],
            /// The `--accept-seed-language` values.
            pub accept_seed_language: &'a [usize],
        }

        impl std::fmt::Debug for SeedView<'_> {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.debug_struct("SeedView")
                    .field("seeds", &format_args!("[{} seeds]", self.seeds.len()))
                    .field("seed_language", &self.seed_language)
                    .field("accept_seed_language", &self.accept_seed_language)
                    .finish()
            }
        }

        impl SeedRequest {
            /// The seeds, borrowed.
            pub fn view(&self) -> SeedView<'_> {
                SeedView {
                    seeds: &self.seeds,
                    seed_language: &self.seed_language,
                    accept_seed_language: &self.accept_seed_language,
                }
            }

            /// `SeedView::read`.
            pub fn read(&self, r: &mut Report) -> Result<Option<SeedSet>, Failure> {
                self.view().read(r)
            }

            /// `SeedView::read_mapped`.
            pub fn read_mapped(
                &self,
                r: &mut Report,
                map: impl Fn(mr_codec::Error) -> Failure,
            ) -> Result<Option<SeedSet>, Failure> {
                self.view().read_mapped(r, map)
            }

            /// `SeedView::read_with`.
            pub fn read_with(
                &self,
                r: &mut Report,
                base: SeedOptions,
                map: impl Fn(mr_codec::Error) -> Failure,
            ) -> Result<Option<SeedSet>, Failure> {
                self.view().read_with(r, base, map)
            }
        }

        /// `--seat-check` (`SeatCheckArgs`).
        #[derive(Debug, Default, Clone)]
        pub struct SeatCheckRequest {
            /// A seat's seat check as its holder compared it, as the kit notes give
            /// it: the card's set id (or its 8-hex-digit prefix) and a colon
            /// (optional on a run of one card), then `@i=sc:` and the 32 hex
            /// digits; ties a seat nothing on the card ties, and refuses a
            /// different key. Repeatable.
            pub seat_check: Vec<mr_codec::seatcheck::SeatCheckArg>,
        }

        /// `--card` on `verify` and `address`: the other cards of the chain (`ChainArgs`).
        #[derive(Debug, Default, Clone)]
        pub struct ChainRequest {
            /// Another card of this set's chain, one card per value (a chunked
            /// card's strings in one value, separated by spaces); repeat for each
            /// card.
            pub card: Vec<String>,
        }

        /// `--height H --time T [--accept-tip]` (`TipArgs`).
        #[derive(Debug, Default, Clone, Copy)]
        pub struct TipRequest {
            /// The tip's block height (`blocks` in your node's `bitcoin-cli getblockchaininfo`).
            pub height: u32,
            /// The tip's median time past, unix seconds (any u32) (`mediantime` in your node's `bitcoin-cli getblockchaininfo`).
            pub time: u32,
            /// Accept a tip whose height and time disagree with this release's
            /// anchor by more than 180 days.
            pub accept_tip: bool,
        }

        /// The guardrail consents and `--min-lead` (`GuardArgs`).
        #[derive(Debug, Clone)]
        pub struct GuardRequest {
            /// Hand out an open member (some key spends sooner than the template
            /// allows).
            pub open_slot: bool,
            /// Accept a lock clamped at its minimum by a shift, to-deadline or
            /// add-deadline (prints "spendable immediately by").
            pub accept_clamped: bool,
            /// Accept a member whose paths open in another order than at slot 0.
            pub reorder_slot: bool,
            /// Hand out a lock-up slot (no path spends without a lock).
            pub lockup_slot: bool,
            /// Accept a lock-up window shorter than --min-lead.
            pub lockup_no_window: bool,
            /// Accept a deadline already past or closer than --min-lead.
            pub accept_deadline: bool,
            /// Hand out a member beyond the heir's default scan.
            pub beyond_horizon: bool,
            /// The minimum lead, in days (default 30).
            pub min_lead: u32,
        }

        impl Default for GuardRequest {
            fn default() -> Self {
                GuardRequest {
                    open_slot: Default::default(),
                    accept_clamped: Default::default(),
                    reorder_slot: Default::default(),
                    lockup_slot: Default::default(),
                    lockup_no_window: Default::default(),
                    accept_deadline: Default::default(),
                    beyond_horizon: Default::default(),
                    min_lead: 30,
                }
            }
        }

        /// API §3.10: `api::first_receivable_epoch`'s inputs.
        #[derive(Debug, Clone)]
        pub struct FirstReceivableEpochRequest {
            /// The card's strings (one, or each chunk of a chunked card).
            pub card: Vec<String>,
            /// The other cards of the chain (`--card`).
            pub chain: ChainRequest,
            /// The shape k of a card with two or more shapes (0 … K − 1; default
            /// 0).
            pub shape: Option<usize>,
            /// The tip (`--height`, `--time`, `--accept-tip`).
            pub tip: TipRequest,
            /// The minimum lead, in days (default 30).
            pub min_lead: u32,
        }

        impl Default for FirstReceivableEpochRequest {
            fn default() -> Self {
                FirstReceivableEpochRequest {
                    card: Default::default(),
                    chain: Default::default(),
                    shape: Default::default(),
                    tip: Default::default(),
                    min_lead: 30,
                }
            }
        }

    }

    /// `app/io.rs` (B2 and P5, new).
    pub mod io {
        use super::common::Failure;
        use zeroize::Zeroizing;

        /// What a run asks of the program around it: answers to its questions, lines it
        /// prints at once (before its report), whether stdout is a terminal, the
        /// `--heir-file` path, and the values the API returns. `mr`'s implementation is
        /// `TerminalIo` (mr-cli); the library's is `ScriptedIo`.
        pub trait Io {
            /// One question, one answer line (`common::ask`); `None` at the end of input.
            fn ask(&mut self, question: &str) -> Result<Option<Zeroizing<String>>, Failure>;
            /// One question, lines up to the first empty line or the end of input
            /// (`common::ask_until_empty`); `None` at the end of input before any line.
            fn ask_until_empty(&mut self, question: &str) -> Result<Option<Zeroizing<String>>, Failure>;
            /// `ask` for a passphrase (`common::ask_secret`): never echoed.
            fn ask_secret(&mut self, question: &str) -> Result<Option<Zeroizing<String>>, Failure>;
            /// A stderr line printed at once, not through the report.
            fn stderr_line(&mut self, line: &str);
            /// Whether stdout is a terminal (`out::stdout_is_terminal`).
            fn stdout_is_terminal(&self) -> bool;
            /// `export --heir-file`: checks the path before anything is printed.
            fn heir_file_check(&mut self, path: &std::path::Path) -> Result<(), Failure>;
            /// `export --heir-file`: writes the file; `Ok(true)` when it replaced a
            /// regular file that was there.
            fn heir_file_write(&mut self, path: &std::path::Path, bytes: &[u8]) -> Result<bool, Failure>;
            /// `create` minted `card` (called once, after its strings are decoded back).
            fn record_minted(&mut self, card: &MintedCard) {
                let _ = card;
            }
            /// `export` listed these descriptors under its `descriptors:` line.
            fn record_descriptors(&mut self, descriptors: &[WatchDescriptor]) {
                let _ = descriptors;
            }
            /// `address` derived this address (its line's last token).
            fn record_address(&mut self, address: &str) {
                let _ = address;
            }
            /// W-14 stage 2 (`design/SPEC_mr_codec_api.md` §3.7): `create` built
            /// these kits (called once, with every complete kit, after the role
            /// checks and fallible report preparation passed, immediately before
            /// the report's epoch-axis block). Earlier template/numbering lines
            /// may already be in the report. No call on an earlier refusal.
            fn record_kits(&mut self, kits: &[super::super::api::typed::KitView]) {
                let _ = kits;
            }
            /// W-14 stage 2 (§3.7): `create` is about to refuse with this kind of
            /// failure (called once, just before the refusal's `Err`).
            fn record_failure(&mut self, kind: &super::super::api::typed::FailureKind) {
                let _ = kind;
            }
            /// W-14 stage 2 (§3.7): `create` printed its closing checklist,
            /// these item lines (called once, when it prints them).
            fn record_closing_checklist(&mut self, lines: &[String]) {
                let _ = lines;
            }
            /// W-14 stage 2 (§3.7): `create` printed these plate lines, which no
            /// kit's `plate_lines` holds (called once, when it prints them).
            fn record_other_plate_lines(&mut self, lines: &[String]) {
                let _ = lines;
            }
        }

        /// The card a `create` run minted.
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub struct MintedCard {
            /// The card's strings, as `mr` prints them under `card:`.
            pub strings: Vec<String>,
            /// The set id, 16 hex digits.
            pub set_id: String,
            /// The card digest, 16 hex digits.
            pub digest: String,
        }

        /// One descriptor an `export` run listed: what a watch-only wallet imports.
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub struct WatchDescriptor {
            /// The label line printed before it (empty when none).
            pub label: String,
            /// The descriptor, with its checksum, as printed.
            pub descriptor: String,
            /// The change chain (else the receive chain).
            pub change: bool,
            /// A child discovery account.
            pub discovery: bool,
        }

        /// The refusal `ScriptedIo` gives an `export` run with `heir_file` set.
        pub const NO_HEIR_FILE: &str =
            "`--heir-file` is not available through the library: leave `heir_file` unset";

        /// The library's `Io`: answers come from a text that stands for a stdin that is
        /// not a terminal, read line by line exactly as `mr` reads a pipe, and every
        /// byte `mr` would print at once on stderr (questions, their line ends, lines
        /// printed at once) is kept, in order, in `stderr()`.
        pub struct ScriptedIo {
            stdin: Zeroizing<String>,
            at: usize,
            said: String,
            /// What `stdout_is_terminal` answers (`false`, as under a pipe).
            pub terminal_out: bool,
        }

        impl ScriptedIo {
            /// An `Io` whose stdin holds `stdin` (each answer a line ending `\n`).
            pub fn new(stdin: &str) -> ScriptedIo {
                ScriptedIo {
                    stdin: Zeroizing::new(stdin.to_owned()),
                    at: 0,
                    said: String::new(),
                    terminal_out: false,
                }
            }

            /// Every byte printed at once on stderr so far.
            pub fn stderr(&self) -> &str {
                &self.said
            }

            /// `BufRead::read_line` on the stdin text: up to and including the next
            /// `\n`, or the rest; the number of bytes read (0 at the end).
            fn read_line(&mut self, buf: &mut String) -> usize {
                let rest = &self.stdin[self.at..];
                let n = rest.find('\n').map_or(rest.len(), |i| i + 1);
                buf.push_str(&rest[..n]);
                self.at += n;
                n
            }
        }

        impl Io for ScriptedIo {
            fn ask(&mut self, question: &str) -> Result<Option<Zeroizing<String>>, Failure> {
                self.said.push_str(question);
                self.said.push(' ');
                let mut line = Zeroizing::new(String::new());
                if self.read_line(&mut line) == 0 {
                    return Ok(None);
                }
                self.said.push('\n');
                let t = line.trim_end_matches(['\n', '\r']).to_owned();
                Ok(Some(Zeroizing::new(t)))
            }

            fn ask_until_empty(&mut self, question: &str) -> Result<Option<Zeroizing<String>>, Failure> {
                self.said.push_str(question);
                self.said.push(' ');
                let mut text = Zeroizing::new(String::new());
                let mut any = false;
                loop {
                    let mut line = Zeroizing::new(String::new());
                    if self.read_line(&mut line) == 0 {
                        break;
                    }
                    any = true;
                    let t = line.trim_end_matches(['\n', '\r']);
                    if t.trim().is_empty() {
                        break;
                    }
                    text.push_str(t);
                    text.push('\n');
                }
                self.said.push('\n');
                Ok(any.then_some(text))
            }

            fn ask_secret(&mut self, question: &str) -> Result<Option<Zeroizing<String>>, Failure> {
                // `common::ask_secret` on a stdin that is not a terminal: no warning,
                // no echo change, no extra line end.
                self.ask(question)
            }

            fn stderr_line(&mut self, line: &str) {
                self.said.push_str(line);
                self.said.push('\n');
            }

            fn stdout_is_terminal(&self) -> bool {
                self.terminal_out
            }

            fn heir_file_check(&mut self, path: &std::path::Path) -> Result<(), Failure> {
                let _ = path;
                Err(Failure::fail(NO_HEIR_FILE))
            }

            fn heir_file_write(&mut self, path: &std::path::Path, bytes: &[u8]) -> Result<bool, Failure> {
                let _ = (path, bytes);
                Err(Failure::fail(NO_HEIR_FILE))
            }
        }

    }

    /// `app/root.rs`: the moved `ask_root_passphrase`, with B2-3's `io`.
    pub mod root {
        use super::common::Failure;
        use super::io::Io;
        use mr_codec::error::T22_ROOT_FORM;
        use zeroize::Zeroizing;

        /// Asks for root `root`'s passphrase twice (spec §5e T7), through `io`.
        pub fn ask_root_passphrase(
            io: &mut dyn Io,
            root: usize,
            first: &str,
            again: &str,
        ) -> Result<Zeroizing<String>, Failure> {
            let empty = || Zeroizing::new(String::new());
            let p = io.ask_secret(first)?.unwrap_or_else(empty);
            let q = io.ask_secret(again)?.unwrap_or_else(empty);
            if *p != *q {
                return Err(mr_codec::Error::RootPassphraseRepeat(root).into());
            }
            if !p.is_empty() {
                io.stderr_line(T22_ROOT_FORM);
            }
            Ok(p)
        }
    }
}

// `src/api.rs` (P5, new): the documented surface.
pub mod api {
    //! The library API for creating a wallet and restoring it from its backup
    //! (`design/SPEC_mr_codec_api.md`): `create`, `verify`, `export` and
    //! `address`, each `mr`'s verb of that name. Each takes the verb's inputs as a
    //! request (by value), a network (required: there is no network-less call) and an `Io`,
    //! and returns what `mr` prints with its result. **Stack**: call each on a
    //! thread with at least `mr_codec::par::STACK_BYTES` of stack, as `mr` does.
    //!
    //! A call names its network; this compiles:
    //!
    //! ```no_run
    //! use mr_codec::api::{self, CreateRequest, Network, ScriptedIo};
    //! let req = CreateRequest::default();
    //! let mut io = ScriptedIo::new("");
    //! let _ = api::create(req, Network::Signet, &mut io);
    //! ```
    //!
    //! and the same call without it does not (there is no network-less call):
    //!
    //! ```compile_fail
    //! use mr_codec::api::{self, CreateRequest, Network, ScriptedIo};
    //! let req = CreateRequest::default();
    //! let mut io = ScriptedIo::new("");
    //! let _ = api::create(req, &mut io);
    //! ```

    pub use stub::app::common::{Failure, Printed, Report, Stream};
    pub use stub::app::export::ChildArg;
    pub use stub::app::io::{Io, MintedCard, NO_HEIR_FILE, ScriptedIo, WatchDescriptor};
    pub use stub::app::request::{
        AddressRequest, ChainRequest, CreateRequest, ExportRequest, FirstReceivableEpochRequest,
        GuardRequest, KeyRequest, SeatCheckRequest, SeedRequest, SeedView, TipRequest, VerifyRequest,
    };
    pub use mr_codec::Network;

    /// Public-plan signature contract; separate from admitted typed results.
    pub mod plan {
        include!("api_plan_stub.rs");
    }

    /// Computes conditional public facts without create, keys, Io or mint output.
    /// This signature stub does not implement or validate the analysis algorithm.
    pub fn analyze_create_plan(req: &plan::PlanRequest, network: Network) -> plan::PlanAnalysis {
        todo!()
    }

    use super::stub;
    use zeroize::Zeroizing;

    /// What a call returns: the report `mr` prints, and its result.
    #[derive(Debug)]
    pub struct Outcome<T> {
        /// The lines `mr` prints at the end of the run (`Report::printed`).
        pub report: Report,
        /// `Ok((exit code, value))`, or the failure `mr` prints as `mr: <message>`.
        pub result: Result<(u8, T), Failure>,
    }

    impl<T> Outcome<T> {
        /// The exit code `mr` exits with.
        pub fn code(&self) -> u8 {
            match &self.result {
                Ok((c, _)) => *c,
                Err(f) => f.code,
            }
        }

        /// Every byte `mr` prints on stdout.
        pub fn stdout(&self) -> String {
            let mut s = String::new();
            for p in self.report.printed() {
                if p.stream == Stream::Stdout {
                    s.push_str(&p.text);
                    s.push('\n');
                }
            }
            s
        }

        /// Every byte `mr` prints on stderr after the lines its `Io` printed at
        /// once: the report's stderr lines, then `mr: <message>` on a failure.
        /// Holds the seed-print channel's lines (secret): `Zeroizing`.
        pub fn stderr(&self) -> Zeroizing<String> {
            let mut s = Zeroizing::new(String::new());
            for p in self.report.printed() {
                if p.stream == Stream::Stderr {
                    s.push_str(&p.text);
                    s.push('\n');
                }
            }
            if let Err(f) = &self.result {
                s.push_str("mr: ");
                s.push_str(&f.message);
                s.push('\n');
            }
            s
        }
    }

    /// The `Io` each call passes down: `inner`'s answers and prints, and the values
    /// the call returns.
    struct Capture<'a> {
        inner: &'a mut dyn Io,
        minted: Option<MintedCard>,
        descriptors: Vec<WatchDescriptor>,
        address: Option<String>,
        kits: Vec<typed::KitView>,
        failure: Option<typed::FailureKind>,
        closing_checklist: Vec<String>,
        other_plate_lines: Vec<String>,
    }

    impl Io for Capture<'_> {
        fn ask(&mut self, question: &str) -> Result<Option<Zeroizing<String>>, Failure> {
            self.inner.ask(question)
        }
        fn ask_until_empty(&mut self, question: &str) -> Result<Option<Zeroizing<String>>, Failure> {
            self.inner.ask_until_empty(question)
        }
        fn ask_secret(&mut self, question: &str) -> Result<Option<Zeroizing<String>>, Failure> {
            self.inner.ask_secret(question)
        }
        fn stderr_line(&mut self, line: &str) {
            self.inner.stderr_line(line);
        }
        fn stdout_is_terminal(&self) -> bool {
            self.inner.stdout_is_terminal()
        }
        fn heir_file_check(&mut self, path: &std::path::Path) -> Result<(), Failure> {
            self.inner.heir_file_check(path)
        }
        fn heir_file_write(&mut self, path: &std::path::Path, bytes: &[u8]) -> Result<bool, Failure> {
            self.inner.heir_file_write(path, bytes)
        }
        fn record_minted(&mut self, card: &MintedCard) {
            self.minted = Some(card.clone());
            self.inner.record_minted(card);
        }
        fn record_descriptors(&mut self, descriptors: &[WatchDescriptor]) {
            self.descriptors = descriptors.to_vec();
            self.inner.record_descriptors(descriptors);
        }
        fn record_address(&mut self, address: &str) {
            self.address = Some(address.to_owned());
            self.inner.record_address(address);
        }
        fn record_kits(&mut self, kits: &[typed::KitView]) {
            self.kits = kits.to_vec();
            self.inner.record_kits(kits);
        }
        fn record_failure(&mut self, kind: &typed::FailureKind) {
            self.failure = Some(kind.clone());
            self.inner.record_failure(kind);
        }
        fn record_closing_checklist(&mut self, lines: &[String]) {
            self.closing_checklist = lines.to_vec();
            self.inner.record_closing_checklist(lines);
        }
        fn record_other_plate_lines(&mut self, lines: &[String]) {
            self.other_plate_lines = lines.to_vec();
            self.inner.record_other_plate_lines(lines);
        }
    }

    fn capture(io: &mut dyn Io) -> Capture<'_> {
        Capture {
            inner: io,
            minted: None,
            descriptors: Vec::new(),
            address: None,
            kits: Vec::new(),
            failure: None,
            closing_checklist: Vec::new(),
            other_plate_lines: Vec::new(),
        }
    }

    /// MD-13: a hex value in the lower case `mr`'s parsers give it.
    fn lower(v: &mut Option<String>) {
        if let Some(s) = v.as_mut() {
            s.make_ascii_lowercase();
        }
    }

    /// As `mr`'s `main`: a usage failure drops the usage-quiet trailer lines.
    fn finish<T>(mut report: Report, result: Result<u8, Failure>, value: T) -> Outcome<T> {
        if matches!(&result, Err(f) if f.code == stub::app::exit_codes::USAGE) {
            report.drop_usage_quiet();
        }
        Outcome { report, result: result.map(|c| (c, value)) }
    }

    /// `mr create`: the card a run mints (`None` when it fails before the mint).
    pub fn create(req: CreateRequest, network: Network, io: &mut dyn Io) -> Outcome<Option<MintedCard>> {
        let mut cap = capture(io);
        let mut report = Report::default();
        let result = stub::app::create::run(&req, network, &mut report, &mut cap);
        let minted = cap.minted.take();
        finish(report, result, minted)
    }

    /// `mr verify`: exit code 0 when every check passed, 1 when one failed.
    /// `set_id` and `digest` are lower-cased first, as `mr`'s parser does (MD-13).
    pub fn verify(mut req: VerifyRequest, network: Network, io: &mut dyn Io) -> Outcome<()> {
        lower(&mut req.set_id);
        lower(&mut req.digest);
        let mut cap = capture(io);
        let mut report = Report::default();
        let result = stub::app::verify::run(&req, network, &mut report, &mut cap);
        finish(report, result, ())
    }

    /// `mr export`: the descriptors it listed (empty when it listed none).
    pub fn export(req: ExportRequest, network: Network, io: &mut dyn Io) -> Outcome<Vec<WatchDescriptor>> {
        let mut cap = capture(io);
        let mut report = Report::default();
        let result = stub::app::export::run(&req, network, &mut report, &mut cap);
        let descriptors = std::mem::take(&mut cap.descriptors);
        finish(report, result, descriptors)
    }

    /// `mr address`: the address it derived (`None` when it refused).
    /// `kits_updated` is lower-cased first, as `mr`'s parser does (MD-13).
    pub fn address(mut req: AddressRequest, network: Network, io: &mut dyn Io) -> Outcome<Option<String>> {
        lower(&mut req.kits_updated);
        let mut cap = capture(io);
        let mut report = Report::default();
        let result = stub::app::address::run(&req, network, &mut report, &mut cap);
        let address = cap.address.take();
        finish(report, result, address)
    }

    /// The card's first receivable epoch on the shape at the tip, at slot 0
    /// (`Evaluator::try_first_receivable_epoch` at `min_lead`, spec §5), the
    /// epoch `mr create` prints as the earliest it will hand out; where the
    /// shape's deadlines are its `after()` locks, the earliest epoch
    /// `mr address` hands out at slot 0 without `--accept-deadline`. `None`,
    /// code 0, when no epoch is receivable (errata E89), and `None` when it
    /// refused; it refuses as `mr address` does on the card, the chain, the
    /// shape and the tip. It takes no `--kits-updated`: `mr address` refuses
    /// a retired or later card at the hand-out.
    pub fn first_receivable_epoch(req: FirstReceivableEpochRequest, network: Network, io: &mut dyn Io) -> Outcome<Option<u64>> {
        let _ = io;
        let mut report = Report::default();
        match stub::app::address::first_receivable_epoch(&req, network, &mut report) {
            Ok(e) => finish(report, Ok(0), e),
            Err(f) => finish(report, Err(f), None),
        }
    }

    /// W-14 stage 2: `mr create` with its typed results (§3.7): the outcome
    /// `create` gives, the kits the run built and, when it refused for a
    /// reason the GUI must tell apart, that reason's kind.
    pub fn create_typed(req: CreateRequest, network: Network, io: &mut dyn Io) -> TypedOutcome {
        let mut cap = capture(io);
        let mut report = Report::default();
        let result = stub::app::create::run(&req, network, &mut report, &mut cap);
        let minted = cap.minted.take();
        let kits = std::mem::take(&mut cap.kits);
        let failure_kind = if result.is_err() { cap.failure.take() } else { None };
        let closing_checklist = std::mem::take(&mut cap.closing_checklist);
        let other_plate_lines = std::mem::take(&mut cap.other_plate_lines);
        TypedOutcome { outcome: finish(report, result, minted), kits, failure_kind, closing_checklist, other_plate_lines }
    }

    /// What [`create_typed`] returns (§3.7).
    #[derive(Debug)]
    pub struct TypedOutcome {
        /// What [`create`] returns for the same call.
        pub outcome: Outcome<Option<MintedCard>>,
        /// One per kit, in the order `create` prints them; captured at
        /// `Io::record_kits`'s boundary before the epoch-axis block. Empty when
        /// the run fails before that boundary.
        /// Contents do not imply success; inspect `outcome.result`.
        pub kits: Vec<typed::KitView>,
        /// The kind of the refusal, when the run refused with one of
        /// [`typed::FailureKind`]'s kinds; `None` on success and on any other
        /// failure.
        pub failure_kind: Option<typed::FailureKind>,
        /// The closing checklist's item lines, each as `create` prints it under
        /// "closing checklist:", including its `  - ` prefix, in order
        /// (empty when it printed none).
        pub closing_checklist: Vec<String>,
        /// The plate lines (as `KitView::plate_lines` defines them) that no
        /// kit's `plate_lines` holds (the extra plates' lines,
        /// `"<k> kit mk1 plates + <e> extra plates"`,
        /// `"seed <L> is in two kits: …"`, the never-store line, each extra
        /// plate's `mr verify` line, the keep-old-extra-plates line), each as
        /// printed, in order.
        pub other_plate_lines: Vec<String>,
    }

    /// W-14 stage 2's typed results (`design/SPEC_mr_codec_api.md` §3.7): the
    /// kits, refuges and refusals `create` prints, as data, so the GUI reads
    /// them without parsing printed lines. Each field is one printed datum of
    /// spec §5c *The refuges in the kit notes*, *A refuge the creator holds no
    /// seat of* and §5c *Kits by role*; §3.7's tables map them.
    /// `KitView::lines`, `notes`, `plate_lines`, `TypedOutcome::closing_checklist`
    /// and `other_plate_lines` preserve stdout line text and order without the
    /// terminating newline or whitespace trimming. Apply exactly the numbering
    /// substitutions used by each existing printer, including `(typed @j)`.
    /// In `notes`, a hidden note is
    /// `    (a letter line naming a seed's word 1: printed on stderr)`.
    pub mod typed {
        /// A kit's role, as its header prints it (`kit <name> (<role>)`).
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum RoleKind {
            /// `creator`.
            Creator,
            /// `heir`.
            Heir,
            /// `cosigner`.
            Cosigner,
            /// `executor`; `letters` when its role lists letters (a co-signer's kit).
            Executor {
                /// The role lists letters.
                letters: bool,
            },
            /// `helper`.
            Helper,
        }

        /// An heir's card mode (spec §5c *Heir card modes*).
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub enum CardModeView {
            /// `sealed`: the card in the kit's bag.
            Sealed,
            /// `open`.
            Open,
            /// `executor:<name>`: the card in that kit.
            Executor(String),
        }

        /// One kit (one `--role` value; spec §5c *Kits by role*).
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub struct KitView {
            /// The role's name.
            pub name: String,
            /// The role.
            pub role: RoleKind,
            /// One engraved letter per plate in `Kit::ms1`, ascending, retaining
            /// equal letters for distinct plates. Use `Ms1Plate::letter()`
            /// converted to its letter character: a `HotChild` contributes its
            /// child's own letter, not its parent's. `lines` retains the full
            /// printed plate descriptions.
            pub ms1_plates: Vec<char>,
            /// The card seats whose mk1 plates the kit holds, ascending.
            pub mk1_plates: Vec<u8>,
            /// The roots whose plates the kit holds, by number, ascending.
            pub root_plates: Vec<usize>,
            /// The card mode of an heir kit; `None` for any other.
            pub card_mode: Option<CardModeView>,
            /// The kit block's lines after its header and before its
            /// `"  notes:"` line, each as `create` prints it (its leading spaces
            /// kept), in order.
            pub lines: Vec<String>,
            /// The plate lines that name this kit (the plate lines: the stdout
            /// lines after the last kit's notes, through the line
            /// `"if this set replaces another, keep the old set's extra plates …"`):
            /// each that begins `"kit <name>, "`, `"kit <name>: "` or
            /// `"for <name>'s kit: "`, or names it in `"(kit <name>)"` or
            /// `"(kits <names>: one plate each)"`, `<name>` as the plate lines
            /// write it (`"<name> (<role>)"` for a name of two or more roles),
            /// each as printed, in order.
            pub plate_lines: Vec<String>,
            /// The kit's stdout notes, with their leading spaces, in order;
            /// excludes the `"  notes:"` heading. A secret-channel note contributes
            /// its stdout placeholder here, not the secret-channel line.
            pub notes: Vec<String>,
            /// The refuges block of the notes, one per shape (spec §5c).
            pub refuges: Vec<RefugeView>,
        }

        /// One refuge (one shape) of the card, as the refuges block prints it.
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub struct RefugeView {
            /// The shape number k.
            pub shape: usize,
            /// The display id.
            pub display_id: String,
            /// Its `--shapes` block's `name`.
            pub name: Option<String>,
            /// E, the epoch the tables read.
            pub epoch: u64,
            /// The spending paths, numbered from 1.
            pub paths: Vec<PathView>,
            /// The @i table's rows, in its order.
            pub seats: Vec<SeatView>,
            /// The alone-spend table's rows, in its order.
            pub alone: Vec<AloneRow>,
            /// The `"needs <m> keys, yet <name> alone can spend it"` lines.
            pub needs: Vec<NeedsLine>,
            /// Whether, and how, the creator can spend it: the refuge's verdict,
            /// the same in every kit's `RefugeView` (W-REGROW's and W-LOUD's
            /// texts print on stderr and in the creator's kit notes only).
            pub creator: CreatorVerdict,
        }

        /// One spending path.
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub struct PathView {
            /// Its number j, from 1.
            pub number: usize,
            /// Its seats (card seats), ascending, each with its holders' names.
            pub seats: Vec<(u8, Vec<String>)>,
            /// m, the fewest of its seats that sign it.
            pub quorum: usize,
            /// The form its `<who>` takes.
            pub who: Who,
            /// When it opens: empty for "any time", else each lock it names, in
            /// `<when>`'s order.
            pub opens: Vec<Opens>,
        }

        /// The form of a path's `<who>` (spec §5c *The refuges in the kit
        /// notes*; the role table's reading of its signing sets, errata E51
        /// item 13).
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub enum Who {
            /// One seat: `"@<i> (<holders>) alone"`.
            Alone,
            /// Every seat signs it: `"… together"`.
            Together,
            /// Every set of `quorum` of its seats signs it: `"<m> of …"`.
            AnyOf,
            /// The seats every signing set holds, with every set of `of` of the
            /// others: `"<required> with <r> of <others>"`.
            RequiredWith {
                /// The required seats, ascending.
                required: Vec<u8>,
                /// r.
                of: usize,
            },
            /// Any other path: `"…, at least <m> of them as its script
            /// requires (…)"`.
            AtLeast,
        }

        /// One part of a path's `<when>`.
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub enum Opens {
            /// A height lock above the tip: its band (spec §6).
            Band {
                /// The block.
                block: u32,
                /// The early date, `YYYY-MM-DD` (or "after the year 9999").
                early: String,
                /// The late date.
                late: String,
            },
            /// A time lock above the tip's time: its date, `YYYY-MM-DD`.
            TimeLock(String),
            /// A relative lock: its words, as `"<N> after each deposit"` prints `<N>`.
            AfterEachDeposit(String),
        }

        /// One row of the @i table.
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub struct SeatView {
            /// The card seat i.
            pub seat: u8,
            /// The (name, role) holding it; `None` for "(no role lists it)".
            pub holder: Option<(String, RoleKind)>,
            /// The seed column.
            pub seed: SeedForm,
            /// The fingerprint qualifier of the printed seed reference, when present.
            /// Taken from KitCard::seat_seed(seat).fingerprint; retain 00000000 when
            /// printed. This is a display qualifier, not evidence that a seed was verified.
            pub seed_fingerprint: Option<bitcoin::bip32::Fingerprint>,
            /// The spending paths that hold the seat, ascending.
            pub paths: Vec<usize>,
        }

        /// The @i table's seed column.
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub enum SeedForm {
            /// `"<L> (own)"`.
            Own(char),
            /// `"<L> (grown from root <n>, index <i>)"`, or with `index: None`
            /// `"<L> (grown from root <n> on an earlier card)"`.
            Root {
                /// The letter.
                letter: char,
                /// The root's number.
                root: usize,
                /// Its BIP-85 index, when this run grew it.
                index: Option<u32>,
            },
            /// `"hot (seed <P>'s hot child <len>/<i>)"`.
            Hot {
                /// The parent's letter.
                parent: char,
                /// The child's length in words.
                len: u8,
                /// The child's index.
                index: u32,
            },
        }

        /// One row of the alone-spend table.
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub struct AloneRow {
            /// The name.
            pub person: String,
            /// One cell per spending path; empty when the row reads "signs nothing".
            pub cells: Vec<AloneCell>,
        }

        /// One alone-spend cell (its `<when>` is the path's).
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub enum AloneCell {
            /// `"alone, <when>"`.
            Alone,
            /// `"with <names>, <when>"`.
            With(Vec<String>),
            /// "never".
            Never,
        }

        /// One "spending path `<j>` of refuge `<k>` needs `<m>` keys, yet `<name>` alone
        /// can spend it: `<reason>`" line.
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub struct NeedsLine {
            /// j.
            pub path: usize,
            /// m.
            pub keys: usize,
            /// The name.
            pub person: String,
            /// The letters the reason names as held.
            pub held: Vec<char>,
            /// Per root, ascending, the letters the reason names as regrown from it.
            pub from_roots: Vec<(usize, Vec<char>)>,
        }

        /// The creator's verdict on a refuge (spec §5c *A refuge the creator
        /// holds no seat of*).
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub enum CreatorVerdict {
            /// The creator holds a seat of it: neither text prints, on stderr or
            /// in any kit.
            Holds,
            /// W-REGROW: path `path` regrown, one `--letters` per root, roots ascending.
            Regrow {
                /// j, the lowest qualifying path.
                path: usize,
                /// (root n, root n's letters as `--letters` takes them).
                letters_per_root: Vec<(usize, String)>,
            },
            /// "never".
            Never,
        }

        /// A refusal the GUI tells apart (stages 3 and 5 add kinds).
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub enum FailureKind {
            /// A `--shapes` `name` refusal at this file line.
            ShapesLine {
                /// The file's line, from 1.
                line: usize,
                /// The block, from 0.
                block: usize,
            },
            /// The selected refusal for a path whose earliest estimated opening
            /// is on or after 2046-01-01; `--accept-late-unlock` can override it.
            LateUnlock {
                /// The zero-based shape number (0 for a one-shape card).
                shape: usize,
            },
            /// The selected refusal for a path whose earliest estimated opening
            /// is on or after 2141-01-01; no flag overrides it.
            Past2140 {
                /// The zero-based shape number (0 for a one-shape card).
                shape: usize,
            },
        }
    }
}
