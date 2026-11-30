//! `sit`'s session after the start screen (spec §8.1). Built so far: drawn
//! keys on coins, their passphrases, the plates (§11.2), I3 (§6), I2 (§5)
//! and the end.

use crate::draws::{self, Method, Refusal};
use crate::net::Ui;
use crate::wipe::{self, Ram};
use mr_codec::Network;
use mr_codec::seeds::{Seed, SeedLanguage};
use mr_codec::sitting::handback::{self, HandBack, Record};
use mr_codec::sitting::payload::Plate;
use mr_codec::sitting::plan::{Make, Plan};
use std::path::{Path, PathBuf};
use zeroize::Zeroizing;

const ST_M_01: &str = "how are this seed's random bits drawn? 1 dice, hand-checkable (selected): more rolls, and each word can be checked by hand from its rolls; 2 dice, hashed: fewer rolls, mixed by SHA-256, so no word can be checked by hand; 3 coin flips; 4 Entropia pills. Press Enter for 1, or type 2, 3 or 4:";
const ST_M_02: &str = "type 1, 2, 3 or 4, or press Enter for 1";
const ST_D_01: &str = "dice, hand-checkable: roll one die at a time and type each roll (1 to 6) as it lands, until it says stop. 1 gives 00, 2 gives 01, 3 gives 10, 4 gives 11, 5 gives 0, 6 gives 1; 252 bits are needed, about 151 rolls. A die that favours a number passes that bias straight into the bits. Then an empty line:";
const ST_D_09: &str = "dice, hashed: type your dice rolls (1 to 6; at least 98, 99 recommended), on as many lines as you like, then an empty line to end:";
const ST_D_13A: &str = "Entropia pills: first, 7 coin flips (H or T), then an empty line:";
const ST_D_13B: &str = "then the 22 words that landed face up, one draw at a time, on as many lines as you like, then an empty line:";
const ST_D_13C: &str = "last, 3 coin flips (H or T), then an empty line:";
const ST_D_11: &str = "coin flips: type your 252 coin flips (H or T), on as many lines as you like, then an empty line to end:";
/// Q4 (mr1 spec, quoted shipped text): the 12-word seed rule.
const Q4: &str = "only for a seed whose word 1 came at random; a chosen word 1 leaves 117 random bits: make a 24-word seed instead";
const ST_PP_03: &str = "the same passphrase again:";
const ST_PP_04: &str = "the two passphrases differ: type it again, twice";
const ST_PL_09: &str = "type it again (a), engrave it again (e), or skip this check (s)?";
const ST_PL_11: &str = "the sentence does not match: the check is not skipped";
const ST_UI_02: &str = "answer y or n";
const ST_UI_01: &str = "press Enter to go on";
/// The title of a root's plate (§11.1).
const ROOT_TITLE: &str = "KEEP; DO NOT LOAD";
const Q35: &str =
    "type your 237 coin flips (H or T), on as many lines as you like, then an empty line to end:";
const Q36: &str = "type your dice rolls (1 to 6; at least 92, 99 recommended), on as many lines as you like, then an empty line to end:";
const Q37: &str = "type the 22 words that landed face up, one draw at a time, on as many lines as you like, then an empty line to end:";

/// The session ends before it is done (end of input: §3.5's stop).
pub struct Stop;

mod steel;
#[cfg(test)]
mod steel_tests;

use steel::{Device, Steel};

type R<T> = Result<T, Stop>;

/// What `sit` hands the session after the start screen.
pub struct Inputs<'a> {
    /// The plan (I1).
    pub plan: &'a Plan,
    /// SHA-256 of the plan file's bytes, 64 lowercase hex.
    pub plan_sha256: String,
    /// Where I2 is written.
    pub hand_back: &'a Path,
    /// Whether the network test found a network.
    pub networked: bool,
    /// The re-test rule before each secret screen (§3.4); `None` on the stick.
    pub retest: Option<crate::net::Retest>,
    /// The plan's network, as `main`, `signet`, `testnet` or `regtest`.
    pub network: String,
    /// The usable runtime folder, if any (§3.5).
    pub runtime: Option<PathBuf>,
    /// I8, when the plan has a phone wallet (§7.1).
    pub closing_in: Option<&'a Path>,
    /// Where I9 is written (§7.2).
    pub closing_out: Option<&'a Path>,
    /// The random source for the plates password's words, the key's salt and
    /// each plates file's iv (§T9.2's seam; the binary passes [`os_rng`]).
    pub rng: fn(&mut [u8]) -> std::io::Result<()>,
    /// The kept ST-HARD-01 lines the `Start` screen says (§T9.1), for going
    /// back to it.
    pub start_warnings: &'a [String],
    /// §T9.3's lock test: base §3.3 step 4's lock succeeded (the valve's
    /// unlock is read when the `Hand-back` screen is entered).
    pub locked: bool,
    /// §T9.3's swap probe's file (`/proc/swaps`; a test seam).
    pub swaps: &'a Path,
    /// The closing-file and hand-back renames (§T10.2, §T7.4; a test seam,
    /// the binary passes [`os_rename`]).
    pub rename: &'a (dyn Fn(&Path, &Path) -> std::io::Result<()> + Sync),
    /// The run-hold seam (plan section 6, S29): the worker, once steps 1-3
    /// return, waits for a message before it hands over its result. Unit-test
    /// build only.
    #[cfg(test)]
    pub hold: Option<std::sync::mpsc::Receiver<()>>,
}

/// What a closing check's worker hands over (§T10.2 steps 1-3).
pub struct RunDone {
    /// The card form's lines.
    pub first: crate::closing::Lines,
    /// The parentage form's lines, for a `hot` hand-back.
    pub hot: Option<crate::closing::Lines>,
    /// The ST-W-08 lines.
    pub w08: Vec<String>,
    /// Every run exited 0 and step 3 found nothing.
    pub pass: bool,
    /// The test hold's receiver, handed back for the next run.
    #[cfg(test)]
    pub hold: Option<std::sync::mpsc::Receiver<()>>,
}

/// Test seam: the worker thread cannot start (`ms_w1t_check_spawn_fails`).
#[cfg(test)]
pub static FAIL_SPAWN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// ST-W-12 (Brian 2026-11-19, P4 / I-1).
const ST_W_12: &str = "The wallet check did not run.";

/// ST-W-L2 (architect os-memlock M8, 2026-11-19): line mode's prompt after ST-W-12.
const ST_W_L2: &str = "press Enter to try the wallet check again, or type quit to stop:";

/// The worker's stack: it runs steps 1-3 only; a small one starts under the memory lock.
const WORKER_STACK: usize = 512 * 1024;

/// `<p>.replaced-<k>` (§T7.4).
fn replaced_name(p: &Path, k: u32) -> PathBuf {
    let mut s = p.as_os_str().to_owned();
    s.push(format!(".replaced-{k}"));
    PathBuf::from(s)
}

/// The least `k` of 1, 2, … for which no entry `<p>.replaced-<k>` exists (§T7.4).
fn free_k(p: &Path) -> u32 {
    (1..)
        .find(|&k| replaced_name(p, k).symlink_metadata().is_err())
        .unwrap_or(1)
}

/// `rename(2)`, the binary's rename function.
pub fn os_rename(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::rename(from, to)
}

/// This computer's random source (`getrandom::fill`).
pub fn os_rng(buf: &mut [u8]) -> std::io::Result<()> {
    getrandom::fill(buf).map_err(|e| match e.raw_os_error() {
        Some(code) => std::io::Error::from_raw_os_error(code),
        None => std::io::Error::other(e.to_string()),
    })
}

/// A seed made or read in this session.
#[derive(Clone)]
struct Made {
    /// The key's index in the plan.
    key_ix: usize,
    /// A brought seed (§8.2).
    brought: bool,
    letter: char,
    person: String,
    role: String,
    /// ST-NAME-02 (and -03): the key's name.
    name: String,
    entropy: Zeroizing<Vec<u8>>,
    pass: Zeroizing<String>,
    fingerprint: String,
    records: Vec<Record>,
    kind: Kind,
    /// §10: this seed's passphrase is asked (a drawn, a brought, a grown
    /// key B51 names); ST-PL-15 then asks it again at its plate.
    asks: bool,
    /// The dice-hand rolls that drew it, when typed in the TUI (ST-PL-17).
    rolls: Option<Zeroizing<String>>,
}

/// What a made seed is.
#[derive(Clone)]
enum Kind {
    /// A drawn or brought key.
    Own,
    /// A root (§8.1 step 3): its number, its grown keys (indexes into
    /// `made`, plan order).
    Root { number: u32, children: Vec<usize> },
    /// A grown key: its root (an index into `made`) and BIP-85 index.
    Grown { root: usize, index: u32 },
    /// The phone wallet seed: its parent (an index into `made`), the words
    /// used (12 or 24) and its BIP-85 index.
    Hot {
        parent: usize,
        words: u8,
        index: u32,
    },
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum State {
    Pending,
    Checked,
    Skipped,
}

/// One plate of the session.
struct PlateRec {
    title: String,
    plate: Plate,
    /// The key the plate is of (an index into `made`).
    key: usize,
    state: State,
    /// A brought key whose own backup is checked in place of a new plate
    /// (ST-PL-12 `n`, §11.3).
    own_backup: bool,
    /// ST-PL-13: a creator's grown key has words shown and no plate.
    show_only: bool,
    /// The seed's words were shown (E1, §T7.3): a plate's words screen, or the
    /// `Words` screen.
    shown: bool,
    /// K7.6: what this plate's steel copy is (a plate of the steel set).
    steel: Steel,
}

struct Session<'a, 'u> {
    inp: Inputs<'a>,
    ui: &'u mut dyn Ui,
    ram: Option<Ram>,
    made: Vec<Made>,
    plates: Vec<PlateRec>,
    written: bool,
    /// The hand-back's last §T7.4 rename target, until the next hand-back is
    /// written (ST-HB-W3 names it).
    replaced_to: Option<PathBuf>,
    /// The letters of the brought seeds read so far, by plan index.
    brought_letters: Vec<Option<char>>,
    /// The session ended with its own text (ST-BR-07, ST-BR-09): the exit 1
    /// carries no ST-END-03.
    ended: bool,
    /// The hand-back this session wrote last, with its SHA-256 (§T10.4).
    last_hb: Option<(HandBack, String)>,
    /// The closing-out path's I9: `Some(pass)` once a run wrote it.
    i9: Option<bool>,
    /// The I8 of the run that passed (the success screen reads it).
    passed_i8: Option<mr_codec::sitting::closing::ClosingIn>,
    /// Practice: ST-PR-10 or ST-PR-11, shown with the wait (§T12.8).
    pr_note: Option<String>,
    /// The practice label (`root 1`, `key C`) of the seed being made.
    cur_label: String,
    /// Practice: the seeds whose plate-check passphrase was asked once (ST-PF-15 is the first time only).
    pl_asked: std::collections::BTreeSet<String>,
    /// The ST-NAME of the key whose method was asked last (the live dice
    /// screen's line 1).
    cur_name: String,
    /// The rolls of the last dice-hand draw typed in the TUI (ST-PL-17).
    last_rolls: Option<Zeroizing<String>>,
    /// The step list and where the sitting is in it (§T5.1; the TUI draws it).
    steps: crate::steps::Steps,
    /// The plates password's words, kept only while no key is made (a salt
    /// draw failed, §T9.2 step 6).
    pw_words: Option<Zeroizing<String>>,
    /// The session's plates key and salt (§T9.2 step 6).
    pw_key: Option<PlatesKey>,
    /// The step the holder chose in the list, while the session unwinds to it.
    goto: Option<crate::steps::Id>,
    /// A screen's ST-UI-01 wait owed after its taken answer's result is stored
    /// (build readings 5, C-2): the caller pays it with `pay_hold`.
    owed_hold: bool,
    /// ST-W-12 is shown: the Wallet check screen offers Enter and quit, no skip.
    spawn_failed: bool,
    /// The step the session goes on from: rows before it are not done again.
    target: Option<crate::steps::Id>,
    /// The brought seeds made, by plan index (kept across a goto).
    brought: Vec<Option<Made>>,
    /// The RAM folder was tried once.
    ram_tried: bool,
    /// The plates password's words once drawn (§T7.1), for going back.
    pw_drawn: Option<Zeroizing<String>>,
    /// ST-PW-09 was shown: the words are set for the session.
    pw_set: bool,
    /// The random bits taken at a `random bits` row (§T7.1), in RAM until the
    /// session ends or a change replaces them.
    kept_bits: std::collections::HashMap<crate::steps::Id, KeptBits>,
    /// The passphrase taken at a `passphrase` row (§T7.1).
    kept_pass: std::collections::HashMap<crate::steps::Id, Zeroizing<String>>,
    /// ST-HOT-09's answer and the phone wallet words typed (§T7.1).
    kept_hot: Option<KeptHot>,
    /// Lines said while `Some` are also kept (the waiting screen's run lines, §T10.3).
    cap: Option<Vec<String>>,
    /// Some payload's write was tried: `plates.tmp` was made at least once (§T9.3).
    plates_file: bool,
    /// K7.2 step 4 to K7.5: whether the SeedHammer may hold the payload.
    device: Device,
    /// A write ran in this session (ST-SH-02's `<none>` fill).
    wrote_any: bool,
    /// An erase try failed since the last write (ST-SH-15's `<escape>` fill).
    erase_failed: bool,
    /// K7.6: where the `Steel plates` row is while its work is under way.
    steel_run: Option<steel::SteelRun>,
    /// K7.6: the row a going back waits for, after its erase.
    pending_back: Option<crate::steps::Id>,
    /// K7.8: the practice's emulator page server, once ST-SH-30 first showed.
    emu: Option<crate::emulator::Server>,
    /// K7.8: the practice tried to serve the page (there is no second try).
    emu_tried: bool,
}

/// The `Phone wallet` row's kept answers (`hot ?`).
#[derive(Clone)]
struct KeptHot {
    /// ST-HOT-09: `y` (no phone wallet).
    none: bool,
    /// The 12 or 24 words typed at ST-HOT-06, as entropy; `None`: an empty line.
    words: Option<Zeroizing<Vec<u8>>>,
}

/// A `random bits` row's kept answer.
#[derive(Clone)]
struct KeptBits {
    method: Method,
    entropy: Zeroizing<Vec<u8>>,
    rolls: Option<Zeroizing<String>>,
}

/// Runs the session; the exit code.
pub fn run(inp: Inputs<'_>, ui: &mut dyn Ui) -> u8 {
    let mut s = Session::new(inp, ui);
    // The `Start` row was the first screen (it is in the list already).
    s.steps.at(crate::steps::Id::Start);
    match s.go() {
        Ok(()) => 0,
        Err(Stop) if s.ended => s.wipe_ram(1),
        Err(Stop) => s.stopped(),
    }
}

impl<'a, 'u> Session<'a, 'u> {
    /// A session at its start, nothing made.
    fn new(inp: Inputs<'a>, ui: &'u mut dyn Ui) -> Session<'a, 'u> {
        let steps = crate::steps::Steps::new(inp.plan, inp.runtime.is_some());
        wipe::register_device(false);
        Session {
            inp,
            ui,
            ram: None,
            made: Vec::new(),
            plates: Vec::new(),
            written: false,
            replaced_to: None,
            brought_letters: Vec::new(),
            ended: false,
            last_hb: None,
            i9: None,
            passed_i8: None,
            cur_name: String::new(),
            cur_label: String::new(),
            pl_asked: std::collections::BTreeSet::new(),
            pr_note: None,
            last_rolls: None,
            steps,
            pw_words: None,
            pw_key: None,
            goto: None,
            owed_hold: false,
            spawn_failed: false,
            target: None,
            brought: Vec::new(),
            ram_tried: false,
            pw_drawn: None,
            pw_set: false,
            kept_bits: std::collections::HashMap::new(),
            kept_pass: std::collections::HashMap::new(),
            kept_hot: None,
            cap: None,
            plates_file: false,
            device: Device::None,
            wrote_any: false,
            erase_failed: false,
            steel_run: None,
            pending_back: None,
            emu: None,
            emu_tried: false,
        }
    }
}

impl Drop for Session<'_, '_> {
    fn drop(&mut self) {
        // A panic too: the RAM folder is wiped.
        if let Some(r) = self.ram.take() {
            wipe_on_drop(r, &mut |t| {
                use std::io::Write;
                let _ = writeln!(std::io::stderr(), "{t}");
            });
        }
    }
}

/// The wipe of a session dropped without its own end (a panic): ST-HARD-02
/// reaches `say` (stderr), as the signal path prints it, never a no-op.
fn wipe_on_drop(r: wipe::Ram, say: &mut dyn FnMut(&str)) {
    r.wipe(1, say);
}

const ST_PW_01: &str = "plates password. The SeedHammer cuts this sitting's seed plates on steel from a sealed payload, encrypted with this password: you type its words on the SeedHammer to open it. The password is words from the BIP-39 English list, drawn at random: you do not choose them, and you will write them down. It is not a seed passphrase and goes on no plate. mr-sitting erases the payload from the SeedHammer before the sitting ends; then destroy the paper. How many words, from 6 to 12? More words are stronger. Press Enter for 6, or type 6 to 12:";
const ST_PW_09: &str =
    "plates password set: the sealed payload for the SeedHammer is encrypted with it";
const ST_PW_02: &str = "type a number from 6 to 12, or press Enter for 6";
const ST_PW_04: &str = "type 0, 1, 2, 3 or 4, or press Enter for 0";

/// ST-PW-03.
fn st_pw_03(n: usize) -> String {
    format!(
        "how are the {n} words drawn? 0 this computer's random source (selected); 1 dice, hand-checkable; 2 dice, hashed; 3 coin flips; 4 Entropia pills. Press Enter for 0, or type 1, 2, 3 or 4:"
    )
}

/// ST-D-01 with `bits` (§T19.6): the base text's numbers read as N and about.
fn st_d_01_n(bits: usize) -> String {
    ST_D_01
        .replace("252 bits", &format!("{bits} bits"))
        .replace(
            "about 151 rolls",
            &format!("about {} rolls", draws::pw_dice_about(bits)),
        )
}

/// What the session keeps of the plates password's key (§T9.2 step 6).
struct PlatesKey {
    key: Zeroizing<[u8; 32]>,
    salt: [u8; 16],
}

const ST_HOT_03: &str = "no phone wallet in this sitting: the cold keys finish";

/// ST-HOT-05.
fn st_hot_05(person: &str) -> String {
    format!(
        "these words go into mr-gui's hot wallet (to spend from that computer) or into {person}'s phone wallet app (mr-gui then only watches): mr-gui asks which, after the card is made"
    )
}

fn names_of(key: char, person: &str, role: &str) -> String {
    format!("Seed {key} ({person}, {role})")
}

fn names_of_root(number: u32, person: &str, role: &str) -> String {
    format!("Root {number} ({person}, {role})")
}

const ST_W_L1: &str = "wallet check, before any deposit: in mr-gui, look the keys over and press Mint; when mr-gui says the Refugium wallet file is written, press Enter here to verify it, or type skip to check later:";
const ST_W_02: &str = "s = Skip: check later, retyping each seed's words from its plate";
const ST_T_08: &str = "s: skip the check  Esc: steps  Ctrl-G: glossary  Ctrl-Q: quit";
const ST_T_14: &str = "verifying the Refugium wallet  Ctrl-G: glossary  Ctrl-Q: quit";
const ST_T_15: &str = "Enter: verify  Ctrl-G: glossary  Ctrl-Q: quit";
const ST_W_04: &str = "Refugium wallet file read: verifying it against every seed of this sitting";
const ST_W_05: &str = "each seat of the Refugium wallet, against this sitting's seeds:";

/// SHA-256 of `bytes`, 64 lowercase hex.
pub(crate) fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    use std::fmt::Write;
    let mut out = String::new();
    for b in Sha256::digest(bytes) {
        write!(out, "{b:02x}").expect("write to a string");
    }
    out
}

fn trim_eol(s: &str) -> &str {
    s.trim_matches([' ', '\t'])
}

impl Session<'_, '_> {
    /// The sitting is at `id` of the step list (the TUI redraws its marks).
    fn at(&mut self, id: crate::steps::Id) {
        if self.target == Some(id) {
            self.target = None;
        }
        if self.ui.is_tui() {
            self.steps.at(id);
            self.ui.steps(self.steps.marks());
        }
    }

    /// Whether row `id` is before the step the session goes on from (§T6):
    /// it is not done again.
    fn passed(&self, id: crate::steps::Id) -> bool {
        match (self.target, self.steps.pos(id)) {
            (Some(t), Some(p)) => self.steps.pos(t).is_some_and(|tp| p < tp),
            _ => false,
        }
    }

    /// An answer was taken that differs from the kept one (§T7.2): the rows
    /// the table names are marked `!`.
    fn changed(&mut self, id: crate::steps::Id) {
        self.steps.changed(id);
        if self.ui.is_tui() {
            self.ui.steps(self.steps.marks());
        }
    }

    /// §T7.3's cost set for a changed answer at row `id` (ST-BK-02, ST-BK-03; the
    /// renames of ST-BK-04 and later are S31's): its lines, and the plates whose
    /// words are no longer shown once it is taken.
    fn cost_set(&self, id: crate::steps::Id) -> (Vec<String>, Vec<usize>) {
        use crate::steps::Id;
        let roots = self.inp.plan.roots.len();
        let grown_of = |r: usize| -> Vec<usize> {
            (0..self.made.len())
                .filter(|&k| matches!(self.made[k].kind, Kind::Grown { root, .. } if root == r))
                .collect()
        };
        let root_ix = |n: u32| {
            self.made
                .iter()
                .position(|m| matches!(m.kind, Kind::Root { number, .. } if number == n))
        };
        // `a`: seeds whose words change; `touched`: seeds whose keys change.
        let (mut a, mut touched): (Vec<usize>, Vec<usize>) = (Vec::new(), Vec::new());
        let mut brought_plate = None;
        match id {
            Id::RBits(n) | Id::RPass(n) => {
                if let Some(r) = root_ix(n) {
                    if matches!(id, Id::RBits(_)) {
                        a.push(r);
                    }
                    a.extend(grown_of(r));
                    touched = grown_of(r);
                }
            }
            Id::KBits(ix) => {
                a.push(roots + ix);
                touched.push(roots + ix);
            }
            Id::KPass(ix) | Id::BPass(ix) => touched.push(roots + ix),
            Id::BWords(ix) => {
                touched.push(roots + ix);
                brought_plate = Some(roots + ix);
            }
            _ => {}
        }
        let hot_plate = self.plates.iter().position(|p| p.plate == Plate::Hot);
        let hot_parent = hot_plate.and_then(|h| match self.made.get(self.plates[h].key)?.kind {
            Kind::Hot { parent, .. } => Some(parent),
            _ => None,
        });
        let mut lines = Vec::new();
        let mut reset = Vec::new();
        for (pi, p) in self.plates.iter().enumerate() {
            if p.shown && a.contains(&p.key) && p.plate != Plate::Hot {
                let made = if p.show_only {
                    "any paper copy of its words".to_owned()
                } else {
                    format!("its plate \"{}\" and any paper copy of its words", p.title)
                };
                lines.push(format!(
                    "- {} gets new words: its words were already shown, so {made} is then wrong. Destroy it (grind or cut through every character of a plate; burn paper) and make the new one when this sitting shows it",
                    self.made[p.key].name
                ));
                reset.push(pi);
            }
        }
        let hot_hit = matches!(id, Id::Hot) || hot_parent.is_some_and(|hp| touched.contains(&hp));
        if let (Some(h), true) = (hot_plate, hot_hit) {
            if self.plates[h].shown {
                let made = if self.plates[h].show_only {
                    "any paper copy of its words".to_owned()
                } else {
                    format!(
                        "its plate \"{}\" and any paper copy of its words",
                        self.plates[h].title
                    )
                };
                lines.push(format!(
                    "- the phone wallet seed gets new words: its words were already shown, so load them into no wallet, and destroy {made}"
                ));
                reset.push(h);
            }
        }
        if let Some(k) = brought_plate {
            if let Some(p) = self
                .plates
                .iter()
                .find(|p| p.key == k && p.shown && !p.show_only && !p.own_backup)
            {
                lines.push(format!(
                    "- {} now has other words: its plate \"{}\", made in this sitting, is wrong. Destroy it (grind or cut through every character; burn paper)",
                    self.made[k].name, p.title
                ));
            }
        }
        // ST-BK-04, then ST-BK-05 or ST-BK-07 (§T7.3, §T7.4).
        if self.written {
            let hb = self.pshow(self.inp.hand_back);
            lines.push(format!(
                "- the hand-back {hb} is already written: mr-sitting renames it {hb}.replaced-{} now, so that mr-gui cannot use it by mistake, and writes a new one when you press Enter at the Hand-back step. mr-gui reads the new one by itself: look the keys over there and press Mint again",
                free_k(self.inp.hand_back)
            ));
            if let (Some(pass), Some(cout)) = (self.i9, self.inp.closing_out) {
                if cout.exists() {
                    let c = self.pshow(cout);
                    lines.push(if pass {
                        "- the wallet check passed for the wallet as it was; this change makes that wallet wrong. mr-sitting marks the passed result as replaced, mr-gui stops taking deposits to that wallet, and you press Mint again and verify again".to_owned()
                    } else {
                        format!(
                            "- the closing result {c} (result fail) is for that hand-back: mr-sitting renames it {c}.replaced-{} now",
                            free_k(cout)
                        )
                    });
                }
            }
        }
        (lines, reset)
    }

    /// §T7.4: the renames ST-BK-04, ST-BK-05 and ST-BK-07 name, in order (the
    /// I9, then the I8, then the hand-back). `Ok`: made, with the session's
    /// state brought up to date. A failed one: each rename made is undone in
    /// reverse (each once); `Err` is ST-BK-06's text, or ST-BK-06b's with the
    /// stuck renames (`.1` true).
    fn carry_out_renames(&mut self) -> Result<(), (String, bool)> {
        let mut todo: Vec<PathBuf> = Vec::new();
        if let (Some(pass), Some(cout), Some(cin)) =
            (self.i9, self.inp.closing_out, self.inp.closing_in)
        {
            if cout.exists() {
                todo.push(cout.to_owned());
                if pass && cin.exists() {
                    todo.push(cin.to_owned());
                }
            }
        }
        todo.push(self.inp.hand_back.to_owned());
        let mut done: Vec<(PathBuf, PathBuf)> = Vec::new();
        for from in todo {
            let to = replaced_name(&from, free_k(&from));
            let failed = if to.symlink_metadata().is_ok() {
                Some(std::io::Error::from(std::io::ErrorKind::AlreadyExists))
            } else {
                (self.inp.rename)(&from, &to).err()
            };
            if let Some(e) = failed {
                let mut stuck: Vec<String> = Vec::new();
                for (f, t) in done.iter().rev() {
                    if let Err(ue) = (self.inp.rename)(t, f) {
                        stuck.push(format!("{} is now {} ({ue})", f.display(), t.display()));
                    }
                }
                let p = from.display();
                return Err(if stuck.is_empty() {
                    (
                        format!(
                            "{p} could not be renamed ({e}): nothing is changed; fix the drive, then press y to try again, or n to keep the answer from before"
                        ),
                        false,
                    )
                } else {
                    stuck.reverse();
                    (
                        format!(
                            "{p} could not be renamed ({e}), and these renames made before it could not be undone: {}. The hand-back is as it was; press n to keep the answer from before, then fix the drive",
                            stuck.join("; ")
                        ),
                        true,
                    )
                });
            }
            done.push((from, to));
        }
        if let Some((_, to)) = done.last() {
            wipe::register_replaced(to.clone());
            self.replaced_to = Some(to.clone());
        }
        self.written = false;
        self.steps.replaced();
        if self.ui.is_tui() {
            self.ui.steps(self.steps.marks());
        }
        self.i9 = None;
        self.passed_i8 = None;
        wipe::register_check(self.check_state());
        Ok(())
    }

    /// §T7.3: a changed answer at row `id` is about to be taken. `Ok(true)`
    /// takes it (an empty cost set at once); `Ok(false)`: n or Esc, the new
    /// answer is dropped and the kept one shows again.
    fn confirm(&mut self, id: crate::steps::Id) -> R<bool> {
        if !self.ui.is_tui() {
            return Ok(true);
        }
        let (costs, reset) = self.cost_set(id);
        if costs.is_empty() {
            return Ok(true);
        }
        let mut lines = vec![format!(
            "take the new answer for {}, in place of the one kept from before? That costs:",
            self.steps.row_label(id)
        )];
        lines.extend(costs);
        let question = lines[0].clone();
        let r = self.ui.confirm(lines);
        let mut yes = self.out(r)?;
        while yes && self.written {
            let Err((text, stuck)) = self.carry_out_renames() else {
                break;
            };
            // §T7.4: the overlay stays; ST-BK-06 or ST-BK-06b replaces the cost lines.
            let r = self.ui.confirm_failed(vec![question.clone(), text], !stuck);
            yes = self.out(r)?;
        }
        if yes {
            for i in reset {
                self.plates[i].shown = false;
            }
        }
        Ok(yes)
    }

    /// The step list's K7.6 state (the erase-first overlay, a pending going back) is as the
    /// session's, and drawn.
    fn sync_steps(&mut self) {
        self.steps
            .set_back(self.device == Device::May, self.pending_back.is_some());
        if self.ui.is_tui() {
            self.ui.steps(self.steps.marks());
        }
    }

    /// The current row's answers are taken (§T5.2).
    fn answered(&mut self) {
        self.steps.taken();
        if self.ui.is_tui() {
            self.ui.steps(self.steps.marks());
        }
    }

    /// `v`, or the stop; a goto the holder chose is noted for `go`.
    fn out<T>(&mut self, v: Option<T>) -> R<T> {
        match v {
            Some(x) => Ok(x),
            None => {
                // A signal stop takes no goto: a pending one would re-run a
                // row before the stop (`go`).
                if !crate::wipe::stop_requested() {
                    if let Some(g) = self.ui.take_goto() {
                        self.goto = Some(g);
                    }
                }
                Err(Stop)
            }
        }
    }

    /// Practice (§T12): the screen or prompt reached; its pre-fill and footer.
    fn hint(&mut self, h: crate::practice_ui::Hint<'_>) {
        let f = self.ui.practice().map(|r| crate::practice_ui::fill(r, &h));
        if let Some(f) = f {
            self.ui.fill(f);
        }
    }

    /// Practice: the case-file label of made seed `k` (§T12.6).
    fn pr_label(&self, k: usize) -> String {
        let m = &self.made[k];
        match &m.kind {
            Kind::Root { number, .. } => format!("root {number}"),
            Kind::Hot { .. } => "hot".to_owned(),
            _ if m.brought => format!("brought {}", m.person),
            _ => format!("key {}", m.letter),
        }
    }

    /// Practice: the `hot` block's `index` (§T12.6), when there is one.
    fn pr_hot_index(&self) -> Option<u32> {
        self.ui
            .practice()?
            .file
            .blocks
            .iter()
            .find(|b| b.label == "hot")?
            .index
    }

    /// A path as the texts print it: a practice file as `<dir>/<file>`
    /// (§T12.1), any other path as it is.
    fn pshow(&self, p: &Path) -> String {
        if let Some(r) = self.ui.practice() {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            for k in ["handback", "closing-in", "closing-out", "plan"] {
                if name == r.file_name(k) {
                    return r.shown(k);
                }
            }
        }
        p.display().to_string()
    }

    fn say(&mut self, text: &str) {
        if let Some(c) = self.cap.as_mut() {
            c.push(text.to_owned());
        }
        self.ui.say(text);
    }

    /// The next answer line; the end of input is the stop.
    fn ask(&mut self) -> R<String> {
        let a = self.ui.ask();
        self.out(a)
    }

    fn ask_z(&mut self) -> R<Zeroizing<String>> {
        let a = self.ui.ask_z();
        self.out(a)
    }

    /// A passphrase: nothing is shown as it is typed (the TUI).
    fn ask_hidden(&mut self) -> R<Zeroizing<String>> {
        let a = self.ui.ask_hidden();
        self.out(a)
    }

    /// ST-UI-01 where the TUI waits (E-SIT-33); line mode has no wait.
    fn hold(&mut self) -> R<()> {
        let a = self.ui.hold();
        self.out(a)
    }

    /// The wait a taken answer's screen owes, after its result is stored.
    fn pay_hold(&mut self) -> R<()> {
        if std::mem::take(&mut self.owed_hold) {
            self.hold()?;
        }
        Ok(())
    }

    /// Lines until the first empty one (or `None` at the end of input).
    fn read_block(&mut self) -> R<Zeroizing<String>> {
        let mut text = Zeroizing::new(String::with_capacity(512));
        self.ui.block(true);
        loop {
            let line = self.ask_z()?;
            if line.trim().is_empty() {
                self.ui.block(false);
                return Ok(text);
            }
            // A buffer that must grow is replaced by a larger `Zeroizing`
            // one, so the old bytes are wiped, not freed as they were.
            if text.capacity() - text.len() < line.len() + 1 {
                let mut bigger = Zeroizing::new(String::with_capacity(
                    (text.len() + line.len() + 1).max(text.capacity() * 2),
                ));
                bigger.push_str(&text);
                text = bigger;
            }
            text.push_str(&line);
            text.push('\n');
        }
    }

    /// A y/n answer (§3.7): ST-UI-02 and the question again on any other.
    fn ask_yn(&mut self, question: &str) -> R<bool> {
        loop {
            self.say(question);
            let a = self.ask()?;
            match trim_eol(&a).to_ascii_lowercase().as_str() {
                "y" | "yes" => return Ok(true),
                "n" | "no" => return Ok(false),
                _ => self.say(ST_UI_02),
            }
        }
    }

    /// The sitting; a step the holder chose in the list (§T6) unwinds it
    /// and it goes on from that row, the earlier rows kept as they are.
    fn go(&mut self) -> R<()> {
        loop {
            match self.sit_from() {
                Err(Stop) => match self.goto.take() {
                    Some(t) => {
                        self.steps.abandon();
                        // K7.6: while the device may hold the payload, going back to a
                        // row other than `Plates password` and `Steel plates` erases first.
                        if self.device == Device::May && steel::erase_first(t) {
                            self.pending_back = Some(t);
                            self.target = Some(crate::steps::Id::SteelPlates);
                        } else {
                            self.pending_back = None;
                            self.target = Some(t);
                        }
                        self.sync_steps();
                    }
                    None => return Err(Stop),
                },
                done => return done,
            }
        }
    }

    /// `sit`, after the `Start` screen when the holder went back to it.
    fn sit_from(&mut self) -> R<()> {
        if self.target == Some(crate::steps::Id::Start) {
            let plan = self.inp.plan;
            self.ui.screen();
            crate::sit::start_screen(
                self.ui,
                plan,
                self.inp.runtime.is_some(),
                self.inp.start_warnings,
            );
            self.steps.at(crate::steps::Id::Start);
            self.ui.steps(self.steps.marks());
            self.ask()?;
            self.target = None;
        }
        self.sit()
    }

    /// Slot `slot` of `made` is `m` (a row done again replaces it).
    fn set_made(&mut self, slot: usize, m: Made) {
        if slot < self.made.len() {
            // K7.6: a plate whose seed's entropy changed has no current steel copy, and its
            // "no steel copy" mark is void; `Steel plates` is marked `!` when it is done.
            if *self.made[slot].entropy != *m.entropy {
                let mut hit = false;
                for p in &mut self.plates {
                    if p.key == slot && p.steel != Steel::Owed {
                        p.steel = Steel::Owed;
                        hit = true;
                    }
                }
                if hit {
                    self.steps.stale_steel();
                    self.sync_steps();
                }
            }
            self.made[slot] = m;
        } else {
            self.made.push(m);
        }
    }

    /// §11.1's plates of the made seeds; a plate done before keeps its state.
    fn build_plates(&mut self) {
        let plan = self.inp.plan;
        let mut plates: Vec<PlateRec> = Vec::new();
        // §11.1: the roots' plates, then the keys in plan order.
        for (i, m) in self.made.iter().enumerate() {
            let rec = match &m.kind {
                Kind::Root { number, .. } => PlateRec {
                    title: ROOT_TITLE.to_owned(),
                    plate: Plate::Root(*number),
                    key: i,
                    state: State::Pending,
                    own_backup: false,
                    show_only: false,
                    shown: false,
                    steel: Steel::Owed,
                },
                _ => continue,
            };
            plates.push(rec);
        }
        for (i, m) in self.made.iter().enumerate() {
            if matches!(m.kind, Kind::Root { .. }) {
                continue;
            }
            if matches!(m.kind, Kind::Hot { .. }) {
                // §11.1: `HOT SEED <C>` iff `hot-plate yes`, else the words screen.
                plates.push(PlateRec {
                    title: format!("HOT SEED {}", m.letter),
                    plate: Plate::Hot,
                    key: i,
                    state: State::Pending,
                    own_backup: false,
                    show_only: !plan.hot.as_ref().is_some_and(|h| h.plate),
                    shown: false,
                    steel: Steel::Owed,
                });
                continue;
            }
            plates.push(PlateRec {
                title: format!("SEED {}", m.letter),
                plate: Plate::Key(m.letter),
                key: i,
                state: State::Pending,
                own_backup: false,
                // §11.1: a grown key whose role is `creator` has no plate.
                show_only: matches!(m.kind, Kind::Grown { .. }) && m.role == "creator",
                shown: false,
                steel: Steel::Owed,
            });
        }
        for (new, old) in plates.iter_mut().zip(&self.plates) {
            if new.title == old.title {
                new.state = old.state;
                new.own_backup = old.own_backup;
                new.shown = old.shown;
                new.steel = old.steel;
            }
        }
        self.plates = plates;
    }

    fn sit(&mut self) -> R<()> {
        use crate::steps::Id;
        let plan = self.inp.plan;
        // §8.1 step 2: brought seeds first, before any draw, each with its
        // passphrase right after its letter (E-SIT-50).
        if self.brought.is_empty() {
            self.brought = (0..plan.keys.len()).map(|_| None).collect();
        }
        for (ix, key) in plan.keys.iter().enumerate() {
            if key.make == Make::Existing {
                if self.passed(Id::BPass(ix)) {
                    continue;
                }
                let (letter, entropy) = if self.passed(Id::BWords(ix)) {
                    let b = self.brought[ix].as_ref().expect("a brought seed was read");
                    (b.letter, b.entropy.clone())
                } else {
                    self.at(Id::BWords(ix));
                    self.read_brought(ix)?
                };
                let m = self.make_brought(ix, letter, entropy)?;
                self.brought[ix] = Some(m);
                self.pay_hold()?;
            }
        }
        // §3.5: the folder is made when the session starts making keys.
        if !self.ram_tried {
            self.ram_tried = true;
            if let Some(rt) = self.inp.runtime.clone() {
                self.ram = Ram::create(&rt).ok();
            }
        }
        // §8.1 step 3: the roots, plan order.
        for (ri, root) in plan.roots.iter().enumerate() {
            if self.passed(Id::RPass(root.number)) {
                continue;
            }
            let m = self.make_root(root)?;
            self.set_made(ri, m);
            self.pay_hold()?;
        }
        // Step 4: the keys, plan order.
        let base = plan.roots.len();
        for (ix, key) in plan.keys.iter().enumerate() {
            let slot = base + ix;
            let m = match key.make {
                Make::Existing => self.brought[ix].clone().expect("a brought seed was read"),
                Make::GrownRoot(n) => {
                    if self.passed(self.steps.leaf_of_key(ix)) {
                        continue;
                    }
                    self.make_grown(ix, key, n, slot)?
                }
                Make::Draws => {
                    if self.passed(Id::KPass(ix)) {
                        continue;
                    }
                    self.make_drawn(ix, key)?
                }
            };
            self.set_made(slot, m);
            self.pay_hold()?;
        }
        // Step 5: the phone wallet seed.
        if let Some(h) = plan.hot.as_ref() {
            let slot = base + plan.keys.len();
            if !self.passed(Id::Hot) {
                match self.make_hot(h)? {
                    Some(m) => self.set_made(slot, m),
                    None => self.made.truncate(slot),
                }
            }
        }
        self.build_plates();
        // K6, K7.1: `Plates password` and `Steel plates` are listed iff the RAM
        // folder is usable and a plate row exists.
        let listed = self.steel_listed();
        for i in 0..self.plates.len() {
            let id = self.plate_step(i);
            if self.passed(id) {
                continue;
            }
            self.at(id);
            if self.plates[i].show_only {
                self.show_words(i)?;
            } else {
                self.plate(i)?;
            }
        }
        if !self.passed(crate::steps::Id::HandBack) {
            self.at(crate::steps::Id::HandBack);
            if self.written && self.ui.is_tui() {
                // §T9.3: the hand-back is at its path, with no change since: the
                // `Wallet check` screen opens; nothing is written again.
                self.ui.screen();
                let t = self.st_w_01();
                self.say(&t);
                self.say(&format!(
                    "Hand-back written: {}. In mr-gui, look the keys over and press Mint; this screen then finds the wallet by itself.",
                    self.pshow(self.inp.hand_back)
                ));
            } else {
                self.write_hand_back()?;
            }
        }
        if !self.passed(crate::steps::Id::Wallet) {
            self.at(crate::steps::Id::Wallet);
            self.closing_check()?;
        }
        if listed {
            // K3 steps 9 and 10.
            if !self.passed(Id::PlatesPw) {
                self.plates_password()?;
            }
            if !self.passed(Id::SteelPlates) {
                self.steel_plates()?;
            }
        }
        self.at(crate::steps::Id::End);
        if self.ui.is_tui() && self.inp.closing_in.is_some() {
            // The End screen follows the wait screen; no wait, no new screen.
            self.ui.screen();
            if self.passed_i8.is_none() && self.i9.is_none() && self.inp.closing_out.is_some() {
                let t = self.st_cl_02();
                self.say(&t);
            }
        }
        if let Some(i8) = self.passed_i8.clone() {
            // §T9.5: the success screen in place of ST-END-01; line mode
            // prints its lines, then reads the line ST-END-01 reads.
            for (i, l) in self.success_lines(&i8).into_iter().enumerate() {
                if i == 0 {
                    // ST-END-05, in reverse video (§T9.5).
                    self.ui.say_rev(&l);
                } else {
                    self.say(&l);
                }
            }
        } else {
            let end = self.st_end_01();
            self.say(&end);
        }
        let changed = self.ui.practice_changed();
        self.hint(crate::practice_ui::Hint::End { changed });
        self.ask()?;
        self.wipe_ram(0);
        let hb = self.pshow(self.inp.hand_back);
        let next = match self.i9 {
            Some(true) => "in mr-gui, finish the wallet card (its mr1 strings) and run its other checks before any deposit".to_owned(),
            Some(false) => format!(
                "mr-gui will not take deposits to this wallet: the wallet card (its mr1 strings) does not match this sitting's seeds; in mr-gui, read the hand-back {hb} again, press Mint again, and run the wallet check"
            ),
            None => "in mr-gui, finish the wallet card (its mr1 strings) and run the wallet check before any deposit, as mr-gui lists it".to_owned(),
        };
        let (unchecked, wait) = self.unchecked_clauses();
        let pw = self.st_end_02_pw();
        // ST-END-02 (E-SIT-58).
        self.ui.say_final(&format!(
            "session over: the seeds and passphrases are wiped from this computer's memory, and the plates file is deleted. Next, in order: (1) {next}; (2) keep every plate (steel or paper) that passed its check, each in its own safe place{unchecked}; (3) only once the wallet check has passed, destroy every other copy of words or of an ms1 string (a note, a print, a photo; not a plate), and every plate engraved again after a failed check{wait}{pw}. mr-sitting glossary explains each term"
        ));
        Ok(())
    }

    /// The `Plates password` row (§T9.2 steps 1-6).
    fn plates_password(&mut self) -> R<()> {
        self.at(crate::steps::Id::PlatesPw);
        if self.pw_set {
            // Step 7 (§T7.1): going back to the row once ST-PW-09 is shown.
            let words = self.pw_drawn.clone().expect("the words were drawn");
            self.ui.screen();
            self.hint(crate::practice_ui::Hint::PwSet);
            self.say("the plates password is set for this session and cannot be changed");
            self.say_words(&words);
            return self.hold();
        }
        let (words, n) = if let Some(w) = self.pw_drawn.clone() {
            // Going back after the draw and before ST-PW-09: the same words.
            let n = w.split(' ').count();
            (w, n)
        } else {
            // Step 1: the count.
            self.ui.screen();
            self.hint(crate::practice_ui::Hint::PwCount);
            let n = loop {
                self.say(ST_PW_01);
                let a = self.ask()?;
                let t = a.trim_matches([' ', '\t']);
                if t.is_empty() {
                    break 6;
                }
                match t.parse::<usize>() {
                    Ok(n)
                        if (6..=12).contains(&n) && !t.starts_with('0') && !t.starts_with('+') =>
                    {
                        break n;
                    }
                    _ => self.say(ST_PW_02),
                }
            };
            // Steps 2 and 3: the source and the draw.
            let bits = self.pw_draw(n)?;
            let words = mr_codec::sitting::sealed::words_from_bits(&bits, n);
            drop(bits);
            (words, n)
        };
        self.pw_drawn = Some(words.clone());
        let (a, b) = mr_codec::sitting::sealed::check_positions(&words);
        let list: Vec<&str> = words.split(' ').collect();
        // Steps 4 and 5: show, then check.
        let mut again = false;
        loop {
            self.retest()?;
            self.ui.screen();
            if again {
                self.say(&format!(
                    "those are not words {a} and {b} of the plates password: here are the words again; write them down as shown"
                ));
            }
            self.say(&format!(
                "plates password, {n} words: write them down now, in this order, and keep the paper until the session ends:"
            ));
            self.hint(crate::practice_ui::Hint::PwWords);
            self.say_words(&words);
            self.say(ST_UI_01);
            self.ask()?;
            self.ui.screen();
            self.say(&format!(
                "check: type word {a} and word {b} of the plates password, from your paper, on one line:"
            ));
            self.hint(crate::practice_ui::Hint::PwCheck {
                a,
                b,
                typed: {
                    let mut t = Zeroizing::new(String::with_capacity(48));
                    t.push_str(list[a - 1]);
                    t.push(' ');
                    t.push_str(list[b - 1]);
                    t
                },
            });
            let typed = self.ask_z()?;
            // Compared through `Zeroizing` buffers: no plain copy of the
            // typed words is left behind (§T9.2 step 6).
            let typed_l = Zeroizing::new(typed.to_lowercase());
            let toks: Vec<&str> = typed_l.split_whitespace().collect();
            if toks.len() == 2 && toks[0] == list[a - 1] && toks[1] == list[b - 1] {
                break;
            }
            again = true;
        }
        // Step 6: the key.
        let mut salt = [0u8; 16];
        match (self.inp.rng)(&mut salt) {
            Ok(()) => {
                let key = mr_codec::sitting::sealed::plates_key(
                    &words,
                    &salt,
                    mr_codec::sitting::sealed::PLATES_ITERATIONS,
                );
                self.pw_key = Some(PlatesKey { key, salt });
            }
            Err(_) => self.pw_words = Some(words),
        }
        self.pw_set = true;
        self.hint(crate::practice_ui::Hint::PwSet);
        self.say(ST_PW_09);
        if self.ui.is_tui() {
            self.hold()?;
        }
        Ok(())
    }

    /// §T9.2 steps 2 and 3: the source, then the 11 x `n` bits (packed).
    fn pw_draw(&mut self, n: usize) -> R<Zeroizing<Vec<u8>>> {
        let nb = 11 * n;
        self.ui.screen();
        self.hint(crate::practice_ui::Hint::PwSource);
        loop {
            self.say(&st_pw_03(n));
            let a = self.ask()?;
            match trim_eol(&a) {
                "" | "0" => {
                    let mut buf = Zeroizing::new(vec![0u8; nb.div_ceil(8)]);
                    match (self.inp.rng)(&mut buf) {
                        Ok(()) => return Ok(buf),
                        Err(e) => self.say(&format!(
                            "this computer's random source failed ({e}): choose another way to draw the words"
                        )),
                    }
                }
                "1" => {
                    self.ui.screen();
                    self.hint(crate::practice_ui::Hint::PwDraws {
                        digit: 1,
                        n: nb,
                        words: n,
                    });
                    if self.ui.is_tui() {
                        let intro = st_d_01_n(nb);
                        let intro = intro.strip_suffix(" Then an empty line:").unwrap_or(&intro);
                        let mut status = String::new();
                        loop {
                            let rolls = {
                                let r = self.ui.dice_live("", intro, nb, &status);
                                self.out(r)?
                            };
                            match draws::pw_dice_hand(&rolls, nb) {
                                Ok(b) => return Ok(b),
                                Err(r) => status = r.text().unwrap_or_default(),
                            }
                        }
                    }
                    return self.ask_draw(&st_d_01_n(nb), &|i| draws::pw_dice_hand(i, nb));
                }
                "2" => {
                    self.ui.screen();
                    self.hint(crate::practice_ui::Hint::PwDraws {
                        digit: 2,
                        n: draws::pw_dice_min(nb) + 1,
                        words: n,
                    });
                    let m = draws::pw_dice_min(nb);
                    let prompt = format!(
                        "dice, hashed: type your dice rolls (1 to 6; at least {m}, {} recommended), on as many lines as you like, then an empty line to end:",
                        m + 1
                    );
                    return self.ask_draw(&prompt, &|i| draws::pw_dice_hashed(i, nb));
                }
                "3" => {
                    self.ui.screen();
                    self.hint(crate::practice_ui::Hint::PwDraws {
                        digit: 3,
                        n: nb,
                        words: n,
                    });
                    let prompt = format!(
                        "coin flips: type your {nb} coin flips (H or T), on as many lines as you like, then an empty line to end:"
                    );
                    return self.ask_draw(&prompt, &|i| draws::pw_coins(i, nb));
                }
                "4" => {
                    self.ui.screen();
                    self.hint(crate::practice_ui::Hint::PwDraws {
                        digit: 4,
                        n,
                        words: n,
                    });
                    let rule = mr_codec::app::root::TOSS_RULE
                        .strip_suffix("22 draws")
                        .map(|h| format!("{h}{n} draws"))
                        .unwrap_or_else(|| mr_codec::app::root::TOSS_RULE.to_owned());
                    self.say(&rule);
                    let prompt = format!(
                        "Entropia pills: type the {n} words that landed face up, one draw at a time, on as many lines as you like, then an empty line:"
                    );
                    return self.ask_draw(&prompt, &|i| draws::pw_pills(i, n));
                }
                _ => self.say(ST_PW_04),
            }
        }
    }

    /// The step-list row of plate record `i` (§T5.1).
    fn plate_step(&self, i: usize) -> crate::steps::Id {
        use crate::steps::Id;
        let rec = &self.plates[i];
        match rec.plate {
            Plate::Root(n) => Id::PlateRoot(n),
            Plate::Hot => {
                if rec.show_only {
                    Id::WordsHot
                } else {
                    Id::PlateHot
                }
            }
            Plate::Key(_) => {
                let ix = self.made[rec.key].key_ix;
                if rec.show_only {
                    Id::WordsKey(ix)
                } else {
                    Id::PlateKey(ix)
                }
            }
        }
    }

    /// ST-END-04's `<check>`: what the closing-out path holds.
    fn check_state(&self) -> wipe::Check {
        match self.i9 {
            None => wipe::Check::NotRun,
            Some(false) => wipe::Check::Failed,
            Some(true) => wipe::Check::Passed,
        }
    }

    /// The ST-NAME of the key `m` (ST-W-08's `<name>`).
    fn st_name(&self, m: &Made) -> String {
        let base = names_of(m.letter, &m.person, &m.role);
        match m.kind {
            Kind::Grown { root, .. } => match self.made[root].kind {
                Kind::Root { number, .. } => format!("{base}, grown from root {number}"),
                _ => base,
            },
            _ => base,
        }
    }

    /// The plates whose check this sitting skipped (or whose row is stale),
    /// in plate order.
    fn skipped_plates(&self) -> Vec<usize> {
        (0..self.plates.len())
            .filter(|&i| {
                self.plates[i].state == State::Skipped || self.steps.is_stale(self.plate_step(i))
            })
            .collect()
    }

    /// ST-END-02's `<unchecked>` and `<wait>`.
    fn unchecked_clauses(&self) -> (String, String) {
        let skipped = self.skipped_plates();
        if skipped.is_empty() {
            return (String::new(), String::new());
        }
        let list: Vec<String> = skipped.iter().map(|&i| self.plate_label(i)).collect();
        let (it, was) = if skipped.len() == 1 {
            ("it", "its check was")
        } else {
            ("them", "their checks were")
        };
        (
            format!(
                "; check {} before anything else, as mr-gui lists it, and keep {it} until then ({was} skipped)",
                list.join(", ")
            ),
            ", but only once every skipped plate check has passed".to_owned(),
        )
    }

    /// ST-END-01 (§T15.1).
    fn st_end_01(&self) -> String {
        let mut names = crate::sit::start_names(self.inp.plan);
        for m in self.made.iter().filter(|m| m.brought) {
            let from = format!("Brought seed ({}, {})", m.person, m.role);
            if let Some(n) = names.iter_mut().find(|n| **n == from) {
                *n = names_of(m.letter, &m.person, &m.role);
            }
        }
        let closing = match (self.i9, self.inp.closing_out) {
            (Some(_), Some(out)) => format!(" and the closing result {}", self.pshow(out)),
            _ => String::new(),
        };
        let result = if self.i9 == Some(false) {
            "failed: mr-gui will not take deposits to this wallet"
        } else {
            "skipped: make no deposit until it is done"
        };
        format!(
            "the sitting is done. It made or read: {}. It wrote the hand-back {} (public keys only, for mr-gui){closing}. Wallet check: {result}. Press Enter to end: mr-sitting then wipes the seeds and passphrases from this computer's memory, deletes the plates file{}",
            names.join("; "),
            self.pshow(self.inp.hand_back),
            if self.ui.is_tui() {
                ", and clears this screen"
            } else {
                ""
            }
        )
    }

    /// The seats the hand-back `hb` fills (§T10.2 step 3 (i)), ascending.
    fn expect_seats(&self, hb: &HandBack) -> Vec<crate::closing::Expect> {
        let mut v = Vec::new();
        for k in &hb.keys {
            let Some(m) = self.made.iter().find(|m| {
                m.letter == k.letter && !matches!(m.kind, Kind::Root { .. } | Kind::Hot { .. })
            }) else {
                continue;
            };
            for r in &k.records {
                v.push(crate::closing::Expect {
                    seat: r.seat,
                    letter: k.letter,
                    fingerprint: r.fingerprint.clone(),
                    path: r.path.clone(),
                    name: self.st_name(m),
                });
            }
        }
        let hot_seat = self.inp.plan.hot.as_ref().and_then(|h| h.seat.as_ref());
        if let (Some(h), Some(seat)) = (hb.hot.as_ref(), hot_seat) {
            let fp = h
                .keys
                .first()
                .and_then(|k| k.strip_prefix('['))
                .and_then(|k| k.split('/').next())
                .unwrap_or_default()
                .to_owned();
            v.push(crate::closing::Expect {
                seat: seat.seat,
                letter: h.word1.chars().next().unwrap_or('A'),
                fingerprint: fp,
                path: seat
                    .path
                    .strip_prefix("m/")
                    .unwrap_or(&seat.path)
                    .to_owned(),
                name: "the phone wallet seed".to_owned(),
            });
        }
        v.sort_by_key(|e| e.seat);
        v
    }

    /// §T9.5's success screen lines (line mode prints them as they are).
    fn success_lines(&self, i8: &mr_codec::sitting::closing::ClosingIn) -> Vec<String> {
        let Some((hb, _)) = self.last_hb.as_ref() else {
            return Vec::new();
        };
        let expect = self.expect_seats(hb);
        let mut v = vec![
            "SUCCESS! Your secrets can sign for this Refugium wallet: each seat marked proved below holds the key your seed makes.".to_owned(),
            String::new(),
        ];
        let by_letter = |l: char| {
            self.made
                .iter()
                .find(|m| m.letter == l && !matches!(m.kind, Kind::Root { .. } | Kind::Hot { .. }))
        };
        let hot_seat = self
            .inp
            .plan
            .hot
            .as_ref()
            .and_then(|h| h.seat.as_ref())
            .map(|s| s.seat);
        for e in &expect {
            if Some(e.seat) == hot_seat {
                v.push(format!(
                    "  seat @{}: proved: its key is made from the words of the phone wallet seed",
                    e.seat
                ));
            } else {
                let pp = by_letter(e.letter).is_some_and(|m| !m.pass.is_empty());
                v.push(format!(
                    "  seat @{}: proved: its key is made from the words{} of {}",
                    e.seat,
                    if pp { " and the passphrase" } else { "" },
                    e.name
                ));
            }
        }
        for (ri, m) in self.made.iter().enumerate() {
            let Kind::Root {
                number,
                ref children,
            } = m.kind
            else {
                continue;
            };
            let mut seats: Vec<u32> = expect
                .iter()
                .filter(|e| {
                    by_letter(e.letter).is_some_and(|k| {
                        matches!(k.kind, Kind::Grown { root, .. } if root == ri)
                            && children.iter().any(|c| self.made[*c].letter == k.letter)
                    })
                })
                .map(|e| e.seat)
                .collect();
            seats.sort_unstable();
            if seats.is_empty() {
                continue;
            }
            let list: Vec<String> = seats.iter().map(|j| format!("@{j}")).collect();
            v.push(format!(
                "  {}: fills no seat itself; seats {} above are proved from seeds this sitting grew from its words{}",
                names_of_root(number, &m.person, &m.role),
                list.join(", "),
                if m.pass.is_empty() { "" } else { " and its passphrase" }
            ));
        }
        if let Some(h) = hb.hot.as_ref() {
            v.push(format!(
                "  the phone wallet seed: proved: it is seed {}'s BIP-85 child, as the wallet card records it",
                h.letter
            ));
        }
        v.push(String::new());
        let mut recs: Vec<(u32, &str)> = i8
            .records
            .iter()
            .filter_map(|r| {
                let r = r.strip_prefix('@')?;
                let (j, rest) = r.split_once('=')?;
                Some((j.parse().ok()?, rest))
            })
            .collect();
        recs.sort_by_key(|(j, _)| *j);
        for (j, rest) in recs {
            let inner = rest
                .strip_prefix('[')
                .and_then(|r| r.split_once(']'))
                .map_or("", |(a, _)| a);
            let (fp, path) = inner.split_once('/').unwrap_or((inner, ""));
            v.push(format!(
                "  seat @{j}: not proved here: only its holder's public key was given to mr-gui, so this sitting cannot check the seed behind it. Before any deposit, its holder checks it on their signer:"
            ));
            v.push(
                "    1. load the seed's words on your Coldcard, with its passphrase if it has one"
                    .to_owned(),
            );
            v.push(format!(
                "    2. check that the Coldcard's main screen shows the fingerprint {fp} (in either case): another fingerprint means the wrong words or the wrong passphrase"
            ));
            v.push(format!(
                "    3. from mr-gui, register this Refugium wallet on the Coldcard, with its Skip Checks setting off (Skip Checks turns every check off): the Coldcard registers it only if the key it makes at m/{path} is in the wallet, and otherwise refuses it with a message such as \"my key not included\", \"My key … missing in descriptor.\" or \"… wrong pubkey\""
            ));
            v.push(
                "    4. make no deposit to this wallet until the Coldcard has registered it"
                    .to_owned(),
            );
            v.push(format!(
                "    Registering proves only that this wallet holds the key your Coldcard makes at m/{path}; it does not check the other seats' keys, or that this key is the one at seat @{j}."
            ));
            v.push(String::new());
        }
        let (unchecked, _) = self.unchecked_clauses();
        v.push(format!(
            "Next: in mr-gui, finish the Refugium wallet and run its other checks before any deposit{unchecked}"
        ));
        v.push(String::new());
        v.push("Press Enter to wipe your secrets from memory and end.".to_owned());
        v
    }

    /// The wallet check (§T10, §T14): ST-W-L1 until a run passes or the
    /// holder types `skip`.
    fn closing_check(&mut self) -> R<()> {
        let (Some(cin), Some(cout)) = (self.inp.closing_in, self.inp.closing_out) else {
            return Ok(());
        };
        if self.ui.is_tui() {
            if self.i9 == Some(true) && self.passed_i8.is_some() {
                // §T10.3: back at `Wallet check` after a pass, with no change
                // since: nothing is polled or run.
                let t = self.st_cl_03();
                self.say(&t);
                self.say(ST_UI_01);
                self.ask()?;
                return Ok(());
            }
            return self.wait_screen(cin, cout);
        }
        if let Some(t) = self.pr_note.take() {
            self.say(&t);
        }
        loop {
            // After ST-W-12 (the worker could not start): retry or quit, no skip.
            if self.spawn_failed {
                self.say(ST_W_L2);
                let answer = self.ask()?;
                let a = trim_eol(&answer).trim().to_ascii_lowercase();
                if a == "quit" {
                    return Err(Stop);
                }
                if a.is_empty() && self.run_closing(cin, cout)? {
                    return Ok(());
                }
                continue;
            }
            self.say(ST_W_L1);
            let answer = self.ask()?;
            let a = trim_eol(&answer).to_ascii_lowercase();
            if a == "skip" {
                if self.i9.is_none() {
                    let t = self.st_cl_02();
                    self.say(&t);
                }
                return Ok(());
            }
            if a.is_empty() && self.run_closing(cin, cout)? {
                return Ok(());
            }
        }
    }

    /// Reads I8 at `cin` against the hand-back written last (§T10.4): the
    /// loaded file, or the refusal's text.
    fn load_closing(&self, cin: &Path) -> Result<crate::closing::Loaded, String> {
        let (hb, hb_sha) = self.last_hb.as_ref().expect("a hand-back was written");
        let expect = self.expect_seats(hb);
        let filled: Vec<(u32, String)> = expect.iter().map(|e| (e.seat, e.name.clone())).collect();
        let parent = self.made.iter().find_map(|m| match m.kind {
            Kind::Hot { parent, .. } => Some(parent),
            _ => None,
        });
        let letter = parent.map_or('A', |p| self.made[p].letter);
        let written = crate::closing::Written {
            sha256: hb_sha,
            hand_back: self.inp.hand_back,
            has_hot: hb.hot.is_some(),
            filled: &filled,
        };
        crate::closing::load(
            cin,
            &self.inp.plan.plan_id,
            &self.inp.plan_sha256,
            &self.inp.network,
            &written,
        )
        .map_err(|e| e.text(cin, letter, self.inp.hand_back, self.ui.is_tui()))
    }

    /// §T10.3's screen below the hand-back's lines: the wait lines, the status
    /// line and the lines of the last run.
    fn paint_wait(&mut self, base: usize, cin: &Path, found: bool, status: &str, run: &[String]) {
        self.ui.rewind(base);
        if found {
            self.ui.say(&format!(
                "New Refugium wallet found: {}. Press Enter to verify it.",
                self.pshow(cin)
            ));
        } else {
            self.ui.say(ST_W_02);
            self.ui.say(&format!(
                "waiting for the Refugium wallet file: {}",
                self.pshow(cin)
            ));
        }
        self.ui.say(status);
        for l in run {
            self.ui.say(l);
        }
        if let Some(t) = self.pr_note.clone() {
            self.ui.say(&t);
        }
        self.ui.key_line(Some(if found || self.spawn_failed {
            ST_T_15
        } else {
            ST_T_08
        }));
    }

    /// The `Wallet check` screen (§T10.3): polls the closing-in path every
    /// 500 ms and at each key; `s` skips while no file is found, Enter runs
    /// §T10.2 on a found one.
    fn wait_screen(&mut self, cin: &Path, cout: &Path) -> R<()> {
        use std::os::unix::fs::MetadataExt;
        let base = self.ui.mark();
        let changed = self.ui.practice_changed();
        self.hint(crate::practice_ui::Hint::Wallet { changed });
        let mut last: Option<(u64, u64, u64, i64, i64)> = None;
        let mut found = false;
        let mut status = String::new();
        let mut run: Vec<String> = Vec::new();
        self.paint_wait(base, cin, found, &status, &run);
        let mut first = true;
        loop {
            let wake = if first {
                first = false;
                crate::net::Wake::Tick
            } else {
                let w = self.ui.wake(found);
                self.out(w)?
            };
            match wake {
                crate::net::Wake::Skip if !found && !self.spawn_failed => {
                    self.unlock();
                    return Ok(());
                }
                crate::net::Wake::Enter if found => {
                    // A new run clears the lines of the run before (§T10.3).
                    self.paint_wait(base, cin, found, "", &[]);
                    self.cap = Some(Vec::new());
                    let passed = self.run_closing(cin, cout);
                    run = self.cap.take().unwrap_or_default();
                    if passed? {
                        // §T5.3: a pass ends the lock.
                        self.unlock();
                        return Ok(());
                    }
                    if self.i9.is_some() {
                        self.unlock();
                    }
                    found = false;
                    last = None;
                    status.clear();
                    self.paint_wait(base, cin, found, &status, &run);
                    continue;
                }
                _ => {}
            }
            // The poll: `stat`, then a read when the file differs (§T10.3).
            let before = (found, status.clone());
            match std::fs::metadata(cin) {
                Err(_) => {
                    last = None;
                    found = false;
                }
                Ok(m) => {
                    let id = (m.dev(), m.ino(), m.size(), m.mtime(), m.mtime_nsec());
                    if last != Some(id) {
                        last = Some(id);
                        match self.load_closing(cin) {
                            Ok(_) => {
                                found = true;
                                status.clear();
                            }
                            Err(t) => {
                                found = false;
                                status = t;
                            }
                        }
                    }
                }
            }
            if before != (found, status.clone()) {
                self.paint_wait(base, cin, found, &status, &run);
            }
        }
    }

    /// ST-W-10 waits for Enter (TUI: ST-T-15, every other key dropped, no
    /// poll; line mode: an empty line).
    fn retry_enter(&mut self) -> R<()> {
        if !self.ui.is_tui() {
            self.ask()?;
            return Ok(());
        }
        self.ui.key_line(Some(ST_T_15));
        loop {
            let w = self.ui.wake(true);
            if self.out(w)? == crate::net::Wake::Enter {
                return Ok(());
            }
        }
    }

    /// ST-CL-03 (`<hot>` iff the hand-back has a `hot` block).
    fn st_cl_03(&self) -> String {
        let parent = self.made.iter().find_map(|m| match m.kind {
            Kind::Hot { parent, .. } => Some(parent),
            _ => None,
        });
        let letter = parent.map_or('A', |p| self.made[p].letter);
        let hot_clause = if self.last_hb.as_ref().is_some_and(|(h, _)| h.hot.is_some()) {
            format!(", and the phone wallet seed is seed {letter}'s BIP-85 child")
        } else {
            String::new()
        };
        format!(
            "wallet check passed: on the wallet card (its mr1 strings), each seat the hand-back gives a seed of this sitting holds that seed's key{hot_clause}"
        )
    }

    /// The rows before `Wallet check` are selectable again (§T5.3).
    fn unlock(&mut self) {
        self.steps.lock(false);
        self.ui.steps(self.steps.marks());
    }

    /// §T9.3: ST-W-01, ST-W-01c or ST-W-01b, by the lock test and the swap probe.
    fn st_w_01(&self) -> String {
        let locked = self.inp.locked && !crate::valve::fired();
        let clause = if locked && (!self.swap_active() || !self.plates_file) {
            "your secrets are never written to disk"
        } else if self.plates_file {
            "the only file this program writes them to is the plates file, encrypted with your plates password, which it wipes when it ends"
        } else {
            "this program writes them to no file"
        };
        format!(
            "Your seeds and their secret keys stay in this program's memory, and this program wipes its memory when it ends; {clause}. When you press Enter, this program (mr-sitting) gives mr-gui the PUBLIC keys made from your secrets, in the hand-back file: mr-gui needs them to make your Refugium wallet. After the Refugium wallet is made, this program confirms that your secrets can make the keys needed to sign the spending paths in your wallet. Press Enter to write the hand-back for mr-gui."
        )
    }

    /// §T9.3's swap probe: `false` only for a readable `/proc/swaps` with its
    /// header line and no later line holding anything but spaces and tabs.
    fn swap_active(&self) -> bool {
        let Ok(bytes) = std::fs::read(self.inp.swaps) else {
            return true;
        };
        let mut lines = bytes.split(|b| *b == b'\n');
        let header = lines.next().is_some_and(|l| l.starts_with(b"Filename"));
        !(header && lines.all(|l| l.iter().all(|b| matches!(b, b' ' | b'\t'))))
    }

    /// ST-CL-02 (§T15.1).
    fn st_cl_02(&self) -> String {
        let mut grown: Vec<&PlateRec> = self.plates.iter().filter(|p| p.show_only).collect();
        grown.sort_by_key(|p| self.made[p.key].key_ix);
        let mut regrow = String::new();
        for p in grown {
            let m = &self.made[p.key];
            let number = match m.kind {
                Kind::Grown { root, .. } => match self.made[root].kind {
                    Kind::Root { number, .. } => Some(number),
                    _ => None,
                },
                _ => None,
            };
            if let Some(number) = number {
                regrow.push_str(&format!(
                    " (seed {l} has no plate of its own: regrow its words from root {number}'s plate with mr-sitting child --network {} --letters {l})",
                    self.inp.network,
                    l = m.letter
                ));
            }
        }
        format!(
            "wallet check skipped: make no deposit until it is done. With the wallet card (its mr1 strings), mr-gui lists the checks to run before any deposit: run them on an offline computer that has mr, typing each seed's words from its plate{regrow}; a seed with a passphrase is typed with it (mr verify takes it with `--passphrase-stdin N`, N the seed's position, on the line after the empty line that ends the seeds), never without it"
        )
    }

    /// An empty line at ST-W-L1: reads I8, runs §T10.2, writes I9. `true`
    /// when the run passed; `false` for a refusal or a failed run.
    fn run_closing(&mut self, cin: &Path, cout: &Path) -> R<bool> {
        use std::os::unix::fs::MetadataExt;
        let Some((hb, _)) = self.last_hb.clone() else {
            return Ok(false);
        };
        let read_id = std::fs::metadata(cin).ok().map(|m| (m.dev(), m.ino()));
        let expect = self.expect_seats(&hb);
        let parent = self.made.iter().find_map(|m| match m.kind {
            Kind::Hot { parent, .. } => Some(parent),
            _ => None,
        });
        let letter = parent.map_or('A', |p| self.made[p].letter);
        let loaded = match self.load_closing(cin) {
            Ok(l) => l,
            Err(t) => {
                self.say(&t);
                return Ok(false);
            }
        };
        let network: Network = self
            .inp
            .network
            .parse()
            .expect("the plan's network is valid");
        let words_of = |m: &Made| {
            Zeroizing::new(
                Seed::from_entropy(SeedLanguage::English, &m.entropy, "")
                    .expect("a seed")
                    .words_text()
                    .to_string(),
            )
        };
        // Step 1's seeds: every seed of this sitting that fills a seat.
        let mut seeds: Vec<Zeroizing<String>> = Vec::new();
        let mut passes: Vec<Zeroizing<String>> = Vec::new();
        for m in self.made.iter().filter(|m| {
            !matches!(m.kind, Kind::Root { .. } | Kind::Hot { .. }) && !m.records.is_empty()
        }) {
            seeds.push(words_of(m));
            if !m.pass.is_empty() {
                passes.push(Zeroizing::new(format!(
                    "{}={}",
                    seeds.len(),
                    m.pass.as_str()
                )));
            }
        }
        if self.inp.plan.hot.as_ref().is_some_and(|h| h.seat.is_some()) {
            if let Some(m) = self
                .made
                .iter()
                .find(|m| matches!(m.kind, Kind::Hot { .. }))
            {
                seeds.push(words_of(m));
            }
        }
        // The parentage form's seeds (K14's gloss): seed L, then the holder's
        // other passphrase-free seeds, in plan order.
        let form = loaded.cli.map(|cli| {
            let holder = self
                .inp
                .plan
                .hot
                .as_ref()
                .map(|h| h.holder.clone())
                .unwrap_or_default();
            let p = parent.expect("a hot block has a parent");
            let mut others: Vec<&Made> = self
                .made
                .iter()
                .enumerate()
                .filter(|(i, m)| {
                    *i != p
                        && !matches!(m.kind, Kind::Root { .. } | Kind::Hot { .. })
                        && m.person == holder
                        && m.pass.is_empty()
                })
                .map(|(_, m)| m)
                .collect();
            others.sort_by_key(|m| m.key_ix);
            // Room for every seed up front (a seed is at most 24 words of at
            // most 8 letters, 215 bytes): a push past the capacity would
            // free the old buffer unwiped.
            let mut s = Zeroizing::new(String::with_capacity(256 * (others.len() + 1)));
            s.push_str(&words_of(&self.made[p]));
            for m in others {
                s.push(',');
                s.push_str(&words_of(m));
            }
            (cli, s, self.made[p].pass.clone())
        });
        let cards = loaded.i8.cards.clone();
        let records = loaded.i8.records.clone();
        let i8_seats: Vec<u32> = records
            .iter()
            .filter_map(|r| r.strip_prefix('@')?.split('=').next()?.parse().ok())
            .collect();
        // The worker thread runs steps 1-3 and nothing else (§T10.2); it hands
        // its result to this thread, which draws and writes (§T10.2).
        #[cfg(test)]
        let hold = self.inp.hold.take();
        let expect_owned = expect.clone();
        let waker = self.ui.run_waker();
        let (tx, rx) = std::sync::mpsc::channel::<RunDone>();
        // Counted before the spawn: `main` waits for a live run to drop its
        // seeds (`wipe::finished`).
        let guard = crate::wipe::RunGuard::start();
        let work = move || {
            let (l1, c1) = crate::closing::run_card(&cards, seeds, passes, &records, network);
            let mut ok = c1 == 0;
            let hot = form.map(|(cli, s, pass)| {
                let (l2, c2) = crate::closing::run_form(cli, &s, &pass);
                ok &= c2 == 0;
                l2
            });
            let w08 = crate::closing::seat_map(&cards, network, &expect_owned, &i8_seats);
            ok &= w08.is_empty();
            // The test seam (plan section 6): wait for the test's release.
            #[cfg(test)]
            if let Some(h) = &hold {
                let _ = h.recv();
            }
            let _ = tx.send(RunDone {
                first: l1,
                hot,
                w08,
                pass: ok,
                #[cfg(test)]
                hold,
            });
            waker();
            drop(guard);
        };
        // The thread may not start (e.g. under the memory lock): the locks stay, the
        // hand-back is as written, no I9 is written (ST-W-12; Brian 2026-11-19).
        #[cfg(test)]
        let refused = FAIL_SPAWN.load(std::sync::atomic::Ordering::SeqCst);
        #[cfg(not(test))]
        let refused = false;
        let started = if refused {
            Err(())
        } else {
            std::thread::Builder::new()
                .stack_size(WORKER_STACK)
                .spawn(work)
                .map(|_| ())
                .map_err(|_| ())
        };
        self.spawn_failed = started.is_err();
        if started.is_err() {
            self.say(ST_W_12);
            return Ok(false);
        }
        // In flight from ST-W-04 until the I9 write returns (§T10.2).
        if self.ui.is_tui() {
            self.ui.key_line(Some(ST_T_14));
        }
        self.say(ST_W_04);
        let done = self.ui.run_wait(&rx);
        let done = self.out(done)?;
        let RunDone {
            first,
            hot,
            w08,
            pass,
            #[cfg(test)]
            hold,
        } = done;
        #[cfg(test)]
        {
            self.inp.hold = hold;
        }
        self.say(ST_W_05);
        for l in first.iter() {
            self.say(l);
        }
        if let Some(l2) = &hot {
            self.say(&format!(
                "the phone wallet seat, against seed {letter}'s BIP-85 child:"
            ));
            for l in l2.iter() {
                self.say(l);
            }
        }
        for l in &w08 {
            self.say(l);
        }
        let out = mr_codec::sitting::closing::ClosingOut {
            network: self.inp.network.clone(),
            plan_id: self.inp.plan.plan_id.clone(),
            plan_sha256: self.inp.plan_sha256.clone(),
            closing_in_sha256: loaded.sha256.clone(),
            pass,
        };
        let bytes = mr_codec::sitting::closing::write_i9(&out);
        let mut links: Vec<String> = Vec::new();
        loop {
            match wipe::write_atomic(cout, &bytes) {
                Ok(w) => {
                    links.extend(w);
                    break;
                }
                Err(e) => {
                    self.say(&format!(
                        "the closing result could not be written to {} ({e}): fix the drive and press Enter to try again",
                        self.pshow(cout)
                    ));
                    self.ask()?;
                }
            }
        }
        self.i9 = Some(pass);
        wipe::register_check(self.check_state());
        self.say(&format!("closing result written: {}", self.pshow(cout)));
        self.ack_links(&links)?;
        if pass {
            let t = self.st_cl_03();
            self.say(&t);
            self.passed_i8 = Some(loaded.i8);
            return Ok(true);
        }
        // §T10.2: the failed I8 is renamed, iff it is still the file read.
        let mut failed = cin.as_os_str().to_owned();
        failed.push(".failed");
        let failed = PathBuf::from(failed);
        if std::fs::metadata(cin).ok().map(|m| (m.dev(), m.ino())) == read_id {
            while let Err(e) = (self.inp.rename)(cin, &failed) {
                self.say(&format!(
                    "the Refugium wallet file {} could not be renamed {} ({e}): fix the drive and press Enter to try again",
                    self.pshow(cin),
                    failed.display()
                ));
                self.retry_enter()?;
            }
        }
        if w08.is_empty() {
            self.say("ERROR! This Refugium wallet does not match this sitting's seeds! The lines above say which check failed.");
        }
        self.say("mr-gui will not take deposits to this wallet.");
        self.say(if self.ui.is_tui() {
            "Go back to mr-gui, read the hand-back again and press Mint again. This screen then asks you to verify again."
        } else {
            "Go back to mr-gui, read the hand-back again and press Mint again."
        });
        Ok(false)
    }

    /// The wipe of §3.5 (ST-HARD-02 on a failure; the exit code is the
    /// caller's, `code`).
    fn wipe_ram(&mut self, code: u8) -> u8 {
        // K7.8: the emulator page's server stops with the session, by any end.
        self.emu = None;
        let Some(r) = self.ram.take() else {
            return code;
        };
        let mut texts: Vec<String> = Vec::new();
        let code = r.wipe(code, &mut |t| texts.push(t.to_owned()));
        for t in texts {
            self.ui.say_final(&t);
        }
        code
    }

    /// The stop of §3.5: wipe, then ST-END-03 (no hand-back yet) or
    /// ST-END-04; exit 1.
    fn stopped(&mut self) -> u8 {
        let code = self.wipe_ram(1);
        wipe::mark_end_printed();
        if self.written {
            let t = wipe::st_end_04(self.inp.hand_back, self.check_state());
            self.ui.say_final(&t);
        } else {
            self.ui.say_final(&wipe::st_end_03());
        }
        code
    }

    /// The network re-test before a secret screen (§3.4, §8.6): a name not
    /// accepted before fires the rule again; a refusal stops the session
    /// (ST-NET-06, then the stop's text).
    fn retest(&mut self) -> R<()> {
        let Some(rule) = self.inp.retest.as_mut() else {
            return Ok(());
        };
        let names = crate::net::netnames(Path::new("/"));
        if let Some(joined) = rule.check(&names) {
            self.inp.networked = true;
            let net = self.inp.network.clone();
            if crate::net::fire(&net, &joined, self.ui).is_err() {
                self.ui.say_final(crate::net::NET_STOPPED);
                return Err(Stop);
            }
        }
        Ok(())
    }

    // ---- a drawn key (§8.1 step 4, §8.3, §9.1, §10) ----

    /// §T7.1: the kept random bits offered as ST-T-11; `true`: kept.
    fn keep_bits(&mut self, name: &str, old: Option<&KeptBits>) -> R<bool> {
        if old.is_none() || !self.ui.is_tui() {
            return Ok(false);
        }
        self.ui.named(name, "");
        let r = self.ui.offer_kept("the random bits drawn");
        self.out(r)
    }

    fn make_drawn(&mut self, key_ix: usize, key: &mr_codec::sitting::plan::Key) -> R<Made> {
        use crate::steps::Id;
        let letter = key.letter.unwrap_or('?');
        let name = names_of(letter, &key.person, &key.role);
        self.cur_label = format!("key {letter}");
        let id = Id::KBits(key_ix);
        let old = self.kept_bits.get(&id).cloned();
        let (entropy, rolls);
        if self.passed(id) {
            // Going on from the passphrase: the draws are as they were.
            let o = old.as_ref().expect("the draws were made");
            (entropy, rolls) = (o.entropy.clone(), o.rolls.clone());
        } else {
            self.at(id);
            (entropy, rolls) = loop {
                if self.keep_bits(&name, old.as_ref())? {
                    let o = old.as_ref().expect("kept");
                    break (o.entropy.clone(), o.rolls.clone());
                }
                let m = self.ask_method(&name, old.as_ref().map(|o| o.method))?;
                let value = u8::try_from(u32::from(letter) - u32::from('A')).unwrap_or(0);
                let e = self.draw(m, value)?;
                let r = self.last_rolls.take();
                let differs = old.as_ref().is_some_and(|o| *o.entropy != *e);
                if differs && !self.confirm(id)? {
                    continue;
                }
                if differs {
                    self.changed(id);
                }
                self.kept_bits.insert(
                    id,
                    KeptBits {
                        method: m,
                        entropy: e.clone(),
                        rolls: r.clone(),
                    },
                );
                break (e, r);
            };
            self.answered();
        }
        self.at(Id::KPass(key_ix));
        let pass = self.ask_pass(&name, &key.person, letter, PassKind::Own, Id::KPass(key_ix))?;
        let mut m = self.finish_key(key_ix, false, letter, name, entropy, pass);
        m.rolls = rolls;
        Ok(m)
    }

    // ---- a root (§8.1 step 3, §8.3, §9, §10) ----

    fn make_root(&mut self, root: &mr_codec::sitting::plan::Root) -> R<Made> {
        use crate::steps::Id;
        let name = format!("Root {} ({}, {})", root.number, root.person, root.role);
        self.cur_label = format!("root {}", root.number);
        let id = Id::RBits(root.number);
        let old = self.kept_bits.get(&id).cloned();
        let as_32 = |v: &[u8]| {
            let mut e = Zeroizing::new([0u8; 32]);
            e.copy_from_slice(v);
            e
        };
        let (entropy, rolls): (Zeroizing<[u8; 32]>, _);
        if self.passed(id) {
            let o = old.as_ref().expect("the draws were made");
            (entropy, rolls) = (as_32(&o.entropy), o.rolls.clone());
        } else {
            self.at(id);
            (entropy, rolls) = loop {
                if self.keep_bits(&name, old.as_ref())? {
                    let o = old.as_ref().expect("kept");
                    break (as_32(&o.entropy), o.rolls.clone());
                }
                let m = self.ask_method(&name, old.as_ref().map(|o| o.method))?;
                let letters: Vec<String> = root.letters.iter().map(char::to_string).collect();
                let mask = mr_codec::app::root::mask_of_letters(&letters);
                let e = self.draw_root(m, mask, root.number)?;
                let r = self.last_rolls.take();
                let differs = old.as_ref().is_some_and(|o| o.entropy[..] != e[..]);
                if differs && !self.confirm(id)? {
                    continue;
                }
                if differs {
                    self.changed(id);
                }
                self.kept_bits.insert(
                    id,
                    KeptBits {
                        method: m,
                        entropy: Zeroizing::new(e.to_vec()),
                        rolls: r.clone(),
                    },
                );
                break (e, r);
            };
            self.answered();
        }
        self.at(Id::RPass(root.number));
        let pass = self.ask_pass(
            &name,
            &root.person,
            'A',
            PassKind::Root(root.number),
            Id::RPass(root.number),
        )?;
        // ST-PP-09 (E-SIT-52), in place of K12's text: the sitting's own.
        // The fingerprint `mr root` shows (K12's line, `<fp>` its 8 hex).
        let k12 =
            mr_codec::app::root::screen_fingerprint_line(&entropy, &pass).expect("a root's master");
        let fp = k12
            .strip_prefix("root fingerprint with this passphrase: ")
            .and_then(|t| t.get(..8))
            .expect("K12's line starts with its fingerprint")
            .to_owned();
        let n = root.number;
        self.say(&format!(
            "root {n}'s fingerprint with this passphrase: {fp}. It is shown once, on this screen only. Do not write it down: written beside the plate, it shows whether root {n} has a passphrase. Nothing asks for it later: the plate check and the card's seed fingerprints check this passphrase"
        ));
        // ST-PP-09 follows the screen's last answer (waited for in `sit`,
        // once the result is stored).
        self.owed_hold = true;
        let fingerprint = Seed::from_entropy(SeedLanguage::English, &entropy[..], &pass)
            .expect("a root's seed")
            .master_fingerprint()
            .to_string();
        Ok(Made {
            key_ix: 0,
            brought: false,
            letter: 'A',
            person: root.person.clone(),
            role: root.role.clone(),
            name,
            entropy: Zeroizing::new(entropy.to_vec()),
            pass,
            fingerprint,
            records: Vec::new(),
            kind: Kind::Root {
                number: root.number,
                children: Vec::new(),
            },
            asks: true,
            rolls,
        })
    }

    /// A root's draws (§8.3 E-SIT-31, §9): `mr root`'s prompts, K3's checks.
    fn draw_root(&mut self, method: Method, mask: u16, number: u32) -> R<Zeroizing<[u8; 32]>> {
        use mr_codec::root::Source;
        let n = usize::try_from(number).unwrap_or(1);
        let (prompt, source): (String, Source) = match method {
            Method::Coins => (Q35.to_owned(), Source::Coins),
            Method::DiceHashed => (Q36.to_owned(), Source::Dice),
            Method::Pills => {
                self.say(mr_codec::app::root::TOSS_RULE);
                (Q37.to_owned(), Source::Pills)
            }
            Method::DiceHand => (
                ST_D_01.replace("252", "237").replace("151", "142"),
                Source::Coins,
            ),
        };
        let live = method == Method::DiceHand && self.ui.is_tui();
        let mut status = String::new();
        let l = format!("root {number}");
        self.hint(crate::practice_ui::Hint::Draw {
            label: &l,
            n: 237,
            part: 0,
        });
        loop {
            let input = if live {
                // §9.2's live dice screen (E-SIT-40).
                let intro = prompt
                    .strip_suffix(" Then an empty line:")
                    .unwrap_or(&prompt);
                let name = self.cur_name.clone();
                {
                    let r = self.ui.dice_live(&name, intro, 237, &status);
                    self.out(r)?
                }
            } else {
                self.say(&prompt);
                self.read_block()?
            };
            if input.trim().is_empty() {
                // §9.5: empty input, the prompt again.
                continue;
            }
            let draws: Zeroizing<String> = match method {
                Method::Coins => Zeroizing::new(input.to_uppercase()),
                Method::DiceHand => match crate::rootchild::dice_hand_coins(&input) {
                    Ok(c) => c,
                    Err(f) => {
                        if live {
                            status = f.message.clone();
                        } else {
                            self.say(&f.message);
                        }
                        continue;
                    }
                },
                _ => input.clone(),
            };
            match mr_codec::root::root_from_draws(source, &draws, mask) {
                Ok(e) => {
                    if live {
                        self.last_rolls = Some(input);
                    }
                    return Ok(e);
                }
                Err(e) => {
                    let t = mr_cli::common::public_text(&e.for_root(n));
                    if live {
                        status = t;
                    } else {
                        self.say(&t);
                    }
                }
            }
        }
    }

    // ---- the phone wallet seed (§8.5) ----

    /// §8.5: the taken letters: `hot-taken`, every plan key's letter and
    /// every read letter (the made keys' letters, a brought key's read).
    fn taken(&self, _hot: &mr_codec::sitting::plan::Hot) -> std::collections::BTreeSet<u8> {
        let read: Vec<char> = self
            .made
            .iter()
            .filter(|m| m.brought)
            .map(|m| m.letter)
            .collect();
        crate::hot::taken(self.inp.plan, &read)
    }

    /// `y`/`n` where the first asking may carry its screen's name and a
    /// repeat after ST-UI-02 is not named again (§15).
    fn ask_yn_screen(
        &mut self,
        name: &str,
        first: &str,
        again: &str,
        kept: Option<bool>,
        hint: Option<crate::practice_ui::Hint<'_>>,
    ) -> R<bool> {
        self.ui.named(name, first);
        if let Some(h) = hint {
            self.hint(h);
        }
        if let Some(k) = kept {
            // §T7.1: a kept y/n is already typed.
            self.ui.prefill(if k { "y" } else { "n" });
        }
        loop {
            let a = self.ask()?;
            match trim_eol(&a).to_ascii_lowercase().as_str() {
                "y" | "yes" => return Ok(true),
                "n" | "no" => return Ok(false),
                _ => {
                    self.say(ST_UI_02);
                    self.say(again);
                }
            }
        }
    }

    /// §8.1 step 5. `None`: no phone wallet in this sitting (ST-HOT-03).
    fn make_hot(&mut self, hot: &mr_codec::sitting::plan::Hot) -> R<Option<Made>> {
        use mr_codec::sitting::plan::HotParent;
        self.at(crate::steps::Id::Hot);
        let (parent_ix, floor) = match &hot.parent {
            HotParent::Letter { letter, floor, .. } => (
                self.made
                    .iter()
                    .position(|m| {
                        matches!(m.kind, Kind::Own | Kind::Grown { .. }) && m.letter == *letter
                    })
                    .expect("the plan check gives the hot parent a key"),
                floor.map(u32::from),
            ),
            HotParent::Brought { person, role } => (
                self.made
                    .iter()
                    .position(|m| {
                        m.brought
                            && self.inp.plan.keys[m.key_ix].person == *person
                            && self.inp.plan.keys[m.key_ix].role == *role
                    })
                    .expect("the plan check gives `hot ?` its brought parent"),
                None,
            ),
        };
        let pl = self.made[parent_ix].letter;
        let plabel = self.pr_label(parent_ix);
        let name = format!("Phone wallet seed ({}), from seed {pl}", hot.holder);
        let parent = Seed::from_entropy(
            SeedLanguage::English,
            &self.made[parent_ix].entropy,
            &self.made[parent_ix].pass,
        )
        .expect("a seed");
        let taken = self.taken(hot);
        let found = match &hot.parent {
            HotParent::Letter { words, .. } => {
                self.hot_by_floor(&name, &parent, *words, &taken, floor)?
            }
            HotParent::Brought { .. } => {
                self.hot_by_words(&name, &parent, pl, &hot.holder, &plabel, &taken)?
            }
        };
        let Some((words, index, child, named)) = found else {
            self.say(ST_HOT_03);
            self.hold()?;
            return Ok(None);
        };
        let c = char::from(b'A' + child.letter());
        // ST-HOT-04 (E-SIT-56): (a) the search made it; (b) the holder typed it.
        let st_hot_04 = match &hot.parent {
            HotParent::Letter { .. } => {
                let after = floor.map_or_else(String::new, |f| format!(" after child {f}"));
                format!(
                    "phone wallet seed: made from seed {pl} by BIP-85: its child {index} at {words} words, the first child{after} whose letter, {c}, no other seed of this card has (a card holds one seed per letter). Its words are shown with the plates, for {}'s phone wallet",
                    hot.holder
                )
            }
            HotParent::Brought { .. } => format!(
                "phone wallet seed: these words are seed {pl}'s BIP-85 child {index} at {words} words, letter {c}"
            ),
        };
        if named {
            self.ui.named(&name, &st_hot_04);
        } else {
            self.say(&st_hot_04);
        }
        if matches!(hot.parent, HotParent::Letter { .. }) {
            self.hint(crate::practice_ui::Hint::HotFound { parent: &plabel });
        }
        self.hold()?;
        let entropy = mr_codec::root::words_entropy(&child.words_text()).expect("a child's words");
        let fingerprint = child.master_fingerprint().to_string();
        Ok(Some(Made {
            key_ix: 0,
            brought: false,
            letter: c,
            person: hot.holder.clone(),
            role: String::new(),
            name,
            entropy,
            pass: Zeroizing::new(String::new()),
            fingerprint,
            records: Vec::new(),
            kind: Kind::Hot {
                parent: parent_ix,
                words,
                index,
            },
            asks: false,
            rolls: None,
        }))
    }

    /// `hot <L>`: `history::search_above`, ST-HOT-02 once for the other length.
    fn hot_by_floor(
        &mut self,
        name: &str,
        parent: &Seed,
        words: u8,
        taken: &std::collections::BTreeSet<u8>,
        floor: Option<u32>,
    ) -> R<Option<(u8, u32, Seed, bool)>> {
        use mr_codec::header::ChildLength;
        let len = |w: u8| {
            if w == 12 {
                ChildLength::Words12
            } else {
                ChildLength::Words24
            }
        };
        match mr_codec::history::search_above(parent, len(words), taken, floor) {
            // The screen starts with ST-HOT-04: named (§15).
            Ok((i, c)) => Ok(Some((words, i, c, true))),
            Err(e) => {
                let other = if words == 12 { 24 } else { 12 };
                let first = format!("{e} Try {other} words? (y/n)");
                let again = format!("{e} Try {other} words? (y/n)");
                if !self.ask_yn_screen(name, &first, &again, None, None)? {
                    return Ok(None);
                }
                match mr_codec::history::search_above(parent, len(other), taken, floor) {
                    Ok((i, c)) => Ok(Some((other, i, c, false))),
                    Err(_) => Ok(None),
                }
            }
        }
    }

    /// `hot ?`: ST-HOT-09, then the typed words searched by entropy.
    fn hot_by_words(
        &mut self,
        name: &str,
        parent: &Seed,
        pl: char,
        holder: &str,
        plabel: &str,
        taken: &std::collections::BTreeSet<u8>,
    ) -> R<Option<(u8, u32, Seed, bool)>> {
        use mr_codec::header::ChildLength;
        // Practice (ST-PF-10): the case's index and that child's words.
        let pr_index = self.pr_hot_index();
        let pr_words = pr_index.map(|i| {
            parent
                .bip85_child(ChildLength::Words24, i)
                .expect("a child")
                .words_text()
        });
        let q = format!(
            "has seed {pl} made a phone wallet for another card before? (y/n) n: this card records, as {holder}'s word, that it never has; y: no phone wallet in this sitting"
        );
        let st_hot_06 = format!(
            "type {holder}'s phone wallet seed: the 12 or 24 words of a BIP-85 child of seed {pl} (index 0 to 15), on one line or several, then an empty line; an empty line alone makes no phone wallet. The card records it with no passphrase of its own:"
        );
        let own = parent.letter();
        let tui = self.ui.is_tui();
        // The child of `parent` whose entropy is `typed`, as (words, index, child).
        let search = |typed: &[u8]| {
            let length = if typed.len() == 16 {
                ChildLength::Words12
            } else {
                ChildLength::Words24
            };
            (0..mr_codec::bip85::HOT_RESERVED).find_map(|i| {
                let c = parent.bip85_child(length, i).expect("a child");
                let e = mr_codec::root::words_entropy(&c.words_text()).expect("a child's words");
                (*e == *typed).then_some((if typed.len() == 16 { 12u8 } else { 24 }, i, c))
            })
        };
        let not_a_child = format!(
            "these words are not a BIP-85 child of seed {pl} at index 0 to 15, with seed {pl}'s passphrase as typed in this sitting: type them again, or an empty line for no phone wallet"
        );
        'ask: loop {
            let kept = if tui { self.kept_hot.clone() } else { None };
            let h9 = pr_index.map(|index| crate::practice_ui::Hint::HotQ {
                parent: plabel,
                letter: pl,
                index,
                words: None,
            });
            let none = self.ask_yn_screen(name, &q, &q, kept.as_ref().map(|k| k.none), h9)?;
            if none {
                if kept.as_ref().is_some_and(|k| !k.none) {
                    if !self.confirm(crate::steps::Id::Hot)? {
                        continue 'ask;
                    }
                    self.changed(crate::steps::Id::Hot);
                }
                self.kept_hot = Some(KeptHot {
                    none: true,
                    words: None,
                });
                return Ok(None);
            }
            let kept_words = kept.as_ref().and_then(|k| k.words.clone());
            let was_none = kept.as_ref().is_some_and(|k| k.none);
            if let Some(kw) = &kept_words {
                // §T7.1: the kept words, ST-T-11 in place of the prompt.
                self.ui.named(name, "");
                let r = self.ui.offer_kept("the phone wallet words typed");
                if self.out(r)? {
                    if was_none {
                        self.changed(crate::steps::Id::Hot);
                    }
                    if let Some((w, i, c)) = search(kw)
                        .filter(|(_, _, c)| c.letter() != own && !taken.contains(&c.letter()))
                    {
                        self.kept_hot = Some(KeptHot {
                            none: false,
                            words: Some(kw.clone()),
                        });
                        return Ok(Some((w, i, c, false)));
                    }
                    // The parent changed since: the kept words no longer fit.
                    match search(kw) {
                        Some((w, i, c)) => self.say(&format!("this is child {i} of seed {pl} at {w} words, letter {}, which seed {pl} or another seed of this card has: it cannot be this card's phone wallet. Type another child, or an empty line for no phone wallet", char::from(b'A' + c.letter()))),
                        None => self.say(&not_a_child),
                    }
                }
            }
            loop {
                if let (Some(index), Some(w)) = (pr_index, &pr_words) {
                    self.hint(crate::practice_ui::Hint::HotQ {
                        parent: plabel,
                        letter: pl,
                        index,
                        words: Some(w.clone()),
                    });
                }
                self.say(&st_hot_06);
                let input = self.read_block()?;
                if input.trim().is_empty() {
                    if kept_words.is_some() || was_none {
                        // Another value than the kept one (§T7.2).
                        if !self.confirm(crate::steps::Id::Hot)? {
                            continue 'ask;
                        }
                        self.changed(crate::steps::Id::Hot);
                    }
                    self.kept_hot = Some(KeptHot {
                        none: false,
                        words: None,
                    });
                    return Ok(None);
                }
                // Words only (§8.2's rules): an ms1 string is one word that is
                // not in the list.
                let typed =
                    if mr_codec::seeds::is_ms1(&input.split_whitespace().collect::<String>()) {
                        Err(crate::brought::Refusal::Word(1))
                    } else {
                        crate::brought::parse(&input)
                    };
                let typed = match typed {
                    Ok(e) => e,
                    Err(r) => {
                        self.say(&r.text());
                        continue;
                    }
                };
                let Some((words, i, c)) = search(&typed) else {
                    self.say(&not_a_child);
                    continue;
                };
                if c.letter() == own || taken.contains(&c.letter()) {
                    let cl = char::from(b'A' + c.letter());
                    self.say(&format!("this is child {i} of seed {pl} at {words} words, letter {cl}, which seed {pl} or another seed of this card has: it cannot be this card's phone wallet. Type another child, or an empty line for no phone wallet"));
                    continue;
                }
                let differs = kept.is_some() && kept_words.as_ref().is_none_or(|k| **k != *typed);
                if differs {
                    if !self.confirm(crate::steps::Id::Hot)? {
                        continue 'ask;
                    }
                    self.changed(crate::steps::Id::Hot);
                }
                self.kept_hot = Some(KeptHot {
                    none: false,
                    words: Some(typed),
                });
                return Ok(Some((words, i, c, false)));
            }
        }
    }

    /// I2's `hot` block, when the session made a phone wallet seed.
    fn hot_block(&self, plate_skipped: &dyn Fn(usize) -> bool) -> Option<handback::Hot> {
        let plan_hot = self.inp.plan.hot.as_ref()?;
        let (i, m) = self
            .made
            .iter()
            .enumerate()
            .find(|(_, m)| matches!(m.kind, Kind::Hot { .. }))?;
        let Kind::Hot {
            parent,
            words,
            index,
        } = m.kind
        else {
            return None;
        };
        let network: Network = self
            .inp
            .plan
            .network
            .parse()
            .expect("the plan's network is valid");
        let child = Seed::from_entropy(SeedLanguage::English, &m.entropy, "").expect("a seed");
        let fp = child.master_fingerprint().to_string();
        let keys = plan_hot
            .paths
            .iter()
            .map(|p| {
                let x = child
                    .xpub_at(&p.parse().expect("the plan's path is valid"), network)
                    .expect("a hardened path derives");
                format!("[{fp}/{}]{x}", p.strip_prefix("m/").unwrap_or(p))
            })
            .collect();
        Some(handback::Hot {
            letter: self.made[parent].letter,
            words,
            index,
            word1: char::from(b'A' + child.letter()).to_string(),
            parent_passphrase: !self.made[parent].pass.is_empty(),
            seat: plan_hot.seat.as_ref().map(|s| s.seat),
            keys,
            verified: plan_hot.plate.then(|| !plate_skipped(i)),
        })
    }

    // ---- a grown key (§8.4, §10) ----

    fn make_grown(
        &mut self,
        key_ix: usize,
        key: &mr_codec::sitting::plan::Key,
        number: u32,
        slot: usize,
    ) -> R<Made> {
        let letter = key.letter.unwrap_or('?');
        let root_ix = self
            .made
            .iter()
            .position(|m| matches!(m.kind, Kind::Root { number: x, .. } if x == number))
            .expect("the plan check gives every grown key its root");
        let root_person = self
            .inp
            .plan
            .roots
            .iter()
            .find(|r| r.number == number)
            .map_or_else(String::new, |r| r.person.clone());
        let (entropy, index) = self.regrow(
            &self.made[root_ix].entropy,
            &self.made[root_ix].pass,
            letter,
        );
        let name = format!(
            "Seed {letter} ({}, {}), grown from root {number}",
            key.person, key.role
        );
        // §8.4, §10 (B51, E-W2-9).
        let asks = crate::steps::grown_asks(&key.role, &key.person, &root_person);
        self.at(if asks {
            crate::steps::Id::KPass(key_ix)
        } else {
            crate::steps::Id::Key(key_ix)
        });
        let pass = if asks {
            self.ask_pass(
                &name,
                &key.person,
                letter,
                PassKind::Grown(number),
                crate::steps::Id::KPass(key_ix),
            )?
        } else {
            // ST-GR-01 (E-SIT-53): its one screen, at its turn.
            self.ui.named(&name, &format!(
                "seed {letter} is grown from root {number}: made now, with no passphrase (only the root holder's own grown seeds are asked one). Its words and its plate, SEED {letter}, come later in this sitting"
            ));
            self.hint(crate::practice_ui::Hint::Grown {
                label: &format!("key {letter}"),
                letter,
                root: number,
            });
            // ST-UI-01 where the TUI waits; line mode has no wait (E-SIT-33).
            self.hold()?;
            Zeroizing::new(String::new())
        };
        let mut m = self.finish_key(key_ix, false, letter, name, entropy, pass);
        m.kind = Kind::Grown {
            root: root_ix,
            index,
        };
        m.asks = asks;
        if let Kind::Root { children, .. } = &mut self.made[root_ix].kind {
            if !children.contains(&slot) {
                children.push(slot);
            }
        }
        Ok(m)
    }

    // ---- a brought key (§8.2, §10) ----

    /// §8.2: the typed seed of the plan's key `ix`, its letter checked; ends
    /// the session on a clash or a refused 12-word seed.
    fn read_brought(&mut self, ix: usize) -> R<(char, Zeroizing<Vec<u8>>)> {
        loop {
            if let Some(r) = self.read_brought_once(ix)? {
                return Ok(r);
            }
        }
    }

    /// One reading of a brought seed's words; `None`: the new words were
    /// refused at the confirmation (§T7.3), the kept ones show again.
    fn read_brought_once(&mut self, ix: usize) -> R<Option<(char, Zeroizing<Vec<u8>>)>> {
        let plan = self.inp.plan;
        let kept = self.brought[ix]
            .as_ref()
            .map(|b| (b.letter, b.entropy.clone()));
        if let (Some((l, e)), true) = (&kept, self.ui.is_tui()) {
            // §T7.1: the kept words, ST-T-11 in place of the prompt.
            self.ui.named(
                &format!(
                    "Brought seed ({}, {})",
                    plan.keys[ix].person, plan.keys[ix].role
                ),
                "",
            );
            let r = self.ui.offer_kept("the words typed");
            if self.out(r)? {
                self.answered();
                return Ok(Some((*l, e.clone())));
            }
        }
        let key = &plan.keys[ix];
        let st_br_01 = "type this seed's 12 or 24 words, or its ms1 string, on one line or several, then an empty line:";
        // ST-BR-12 (E-SIT-49): the plan asks no letter; the letters taken.
        let mut taken: Vec<char> = plan.keys.iter().filter_map(|k| k.letter).collect();
        taken.extend(
            (0..self.brought_letters.len())
                .filter(|j| *j != ix)
                .filter_map(|j| self.brought_letters.get(j).copied().flatten()),
        );
        taken.sort_unstable();
        taken.dedup();
        let head = "the plan needs no particular letter for this seed: its letter is read from its words (the first 4 bits of its entropy, A to P)";
        let st_br_12 = if taken.is_empty() {
            head.to_owned()
        } else {
            format!(
                "{head}, and any letter is fine but {}, which this card's other seeds have: one of those ends the session, before any draw",
                or_list(&taken)
            )
        };
        let mut first = true;
        let blabel = format!("brought {}", key.person);
        let entropy = loop {
            if first {
                self.ui.named(
                    &format!("Brought seed ({}, {})", key.person, key.role),
                    &st_br_12,
                );
            }
            self.hint(crate::practice_ui::Hint::BrWords { label: &blabel });
            self.say(st_br_01);
            first = false;
            let input = self.read_block()?;
            match crate::brought::parse(&input) {
                Ok(e) => break e,
                Err(r) => self.say(&r.text()),
            }
        };
        let letter = crate::brought::letter_of(&entropy);
        if self.ui.is_tui() && kept.is_none() {
            self.steps.set_letter(ix, letter);
            self.ui.steps(self.steps.marks());
        }
        self.say(&format!(
            "its letter is {letter} (read from its words): it is seed {letter} from now on"
        ));
        let other = plan
            .keys
            .iter()
            .find(|k| k.letter == Some(letter))
            .map(|k| names_of(letter, &k.person, &k.role))
            .or_else(|| {
                (0..self.brought_letters.len())
                    .find(|j| {
                        *j != ix && self.brought_letters.get(*j).copied().flatten() == Some(letter)
                    })
                    .map(|j| names_of(letter, &plan.keys[j].person, &plan.keys[j].role))
            });
        if let Some(name) = other {
            self.ui.say_final(&format!(
                "mr-sitting: letter {letter} is already {name}'s: two seeds of one card cannot share a letter. The session ends here, before any draw: re-plan in mr-gui (this brought seed's letter is {letter}) and start a new session"
            ));
            self.ended = true;
            return Err(Stop);
        }
        if letter == 'A' {
            self.say("warning: seed A: letter A is also a root's letter; this seed's plate is titled SEED A, a root's KEEP; DO NOT LOAD");
        }
        if entropy.len() == 16 {
            let q = format!(
                "this seed has 12 words. {} Was word 1 of this seed random? (y/n)",
                Q4
            );
            self.hint(crate::practice_ui::Hint::BrYn { label: &blabel });
            if !self.ask_yn(&q)? {
                self.ui.say_final(&format!(
                    "mr-sitting: {}'s 12-word seed is not used. The session ends here, before any draw: bring a 24-word seed, or re-plan in mr-gui, and start a new session",
                    key.person
                ));
                self.ended = true;
                return Err(Stop);
            }
        }
        // §T7.2, §T7.3: other words than the kept ones, after the base's own
        // checks, ask the confirmation; the seed's rows take the new letter
        // only once the new words are taken.
        if let Some((_, ke)) = &kept {
            if **ke != *entropy {
                if !self.confirm(crate::steps::Id::BWords(ix))? {
                    return Ok(None);
                }
                self.changed(crate::steps::Id::BWords(ix));
            }
            if self.ui.is_tui() {
                self.steps.set_letter(ix, letter);
                self.ui.steps(self.steps.marks());
            }
        }
        if self.brought_letters.len() <= ix {
            self.brought_letters.resize(ix + 1, None);
        }
        self.brought_letters[ix] = Some(letter);
        if entropy.len() != 16 {
            // ST-BR-06 (and ST-BR-10) follow the screen's last answer.
            self.hold()?;
        }
        self.answered();
        Ok(Some((letter, entropy)))
    }

    /// A brought key's passphrase (ST-PP-02) and its keys.
    fn make_brought(
        &mut self,
        key_ix: usize,
        letter: char,
        entropy: Zeroizing<Vec<u8>>,
    ) -> R<Made> {
        let key = &self.inp.plan.keys[key_ix];
        let name = names_of(letter, &key.person, &key.role);
        let person = key.person.clone();
        self.at(crate::steps::Id::BPass(key_ix));
        let pass = self.ask_pass(
            &name,
            &person,
            letter,
            PassKind::Brought,
            crate::steps::Id::BPass(key_ix),
        )?;
        Ok(self.finish_key(key_ix, true, letter, name, entropy, pass))
    }

    /// ST-M-01 and its answer (ST-M-02 and the question again on another).
    fn ask_method(&mut self, name: &str, kept: Option<Method>) -> R<Method> {
        self.cur_name = name.to_owned();
        self.ui.named(name, ST_M_01);
        let l = self.cur_label.clone();
        self.hint(crate::practice_ui::Hint::Method(&l));
        if let Some(m) = kept {
            // §T7.1: a kept non-secret answer is already typed.
            self.ui.prefill(match m {
                Method::DiceHand => "1",
                Method::DiceHashed => "2",
                Method::Coins => "3",
                Method::Pills => "4",
            });
        }
        loop {
            let a = self.ask()?;
            match trim_eol(&a) {
                "" | "1" => return Ok(Method::DiceHand),
                "2" => return Ok(Method::DiceHashed),
                "3" => return Ok(Method::Coins),
                "4" => return Ok(Method::Pills),
                _ => {
                    self.say(ST_M_02);
                    self.say(ST_M_01);
                }
            }
        }
    }

    /// One prompt, one block of lines, and `parse` of it; a refusal is
    /// said and the prompt comes again.
    fn ask_draw<T>(&mut self, prompt: &str, parse: &dyn Fn(&str) -> Result<T, Refusal>) -> R<T> {
        loop {
            self.say(prompt);
            let input = self.read_block()?;
            match parse(&input) {
                Ok(v) => return Ok(v),
                Err(r) => {
                    if let Some(t) = r.text() {
                        self.say(&t);
                    }
                }
            }
        }
    }

    /// The 252 random bits of a drawn seed by `method`, as its entropy.
    fn draw(&mut self, method: Method, letter: u8) -> R<Zeroizing<Vec<u8>>> {
        let l = self.cur_label.clone();
        if method != Method::Pills {
            self.hint(crate::practice_ui::Hint::Draw {
                label: &l,
                n: 252,
                part: 0,
            });
        }
        match method {
            Method::Coins => self.ask_draw(ST_D_11, &|i| draws::drawn_coins(letter, i)),
            Method::DiceHand if self.ui.is_tui() => {
                // §9.2's live dice screen (E-SIT-40).
                let intro = ST_D_01
                    .strip_suffix(" Then an empty line:")
                    .unwrap_or(ST_D_01);
                let mut status = String::new();
                loop {
                    let name = self.cur_name.clone();
                    let rolls = {
                        let r = self.ui.dice_live(&name, intro, 252, &status);
                        self.out(r)?
                    };
                    match draws::drawn_dice_hand(letter, &rolls) {
                        Ok(e) => {
                            self.last_rolls = Some(rolls);
                            return Ok(e);
                        }
                        Err(r) => status = r.text().unwrap_or_default(),
                    }
                }
            }
            Method::DiceHand => self.ask_draw(ST_D_01, &|i| draws::drawn_dice_hand(letter, i)),
            Method::DiceHashed => self.ask_draw(ST_D_09, &|i| draws::drawn_dice_hashed(letter, i)),
            Method::Pills => loop {
                self.hint(crate::practice_ui::Hint::Draw {
                    label: &l,
                    n: 252,
                    part: 1,
                });
                let first = self.ask_draw(ST_D_13A, &|i| draws::pill_flips(i, 7))?;
                self.say(mr_codec::app::root::TOSS_RULE);
                self.hint(crate::practice_ui::Hint::Draw {
                    label: &l,
                    n: 252,
                    part: 2,
                });
                let words = self.ask_draw(ST_D_13B, &draws::pill_words)?;
                self.hint(crate::practice_ui::Hint::Draw {
                    label: &l,
                    n: 252,
                    part: 3,
                });
                let last = self.ask_draw(ST_D_13C, &|i| draws::pill_flips(i, 3))?;
                match draws::drawn_pills(letter, &first, &words, &last) {
                    Ok(e) => return Ok(e),
                    Err(r) => {
                        if let Some(t) = r.text() {
                            self.say(&t);
                        }
                    }
                }
            },
        }
    }

    /// ST-PP-01 and ST-PP-03, ST-PP-04 on a mismatch, ST-PP-06 after a
    /// non-empty passphrase.
    fn ask_pass(
        &mut self,
        name: &str,
        person: &str,
        letter: char,
        kind: PassKind,
        row: crate::steps::Id,
    ) -> R<Zeroizing<String>> {
        let kept = self.kept_pass.get(&row).cloned();
        let st_pp_01 = if kind == PassKind::Brought {
            // ST-PP-02.
            format!(
                "passphrase. Only {person} types it: exactly the passphrase this seed already uses, or nothing if it has none. A new passphrase here makes another wallet, not this seed's. It is not shown:"
            )
        } else {
            format!(
                "passphrase. Only {person} types it; {person} will need it to sign and to check this seed's plate. Empty means none. It is not shown:"
            )
        };
        // §T7.1: a kept passphrase is offered as ST-T-11 in place of the prompt.
        let pass = loop {
            let mut keep: Option<Zeroizing<String>> = None;
            if let (Some(k), true) = (&kept, self.ui.is_tui()) {
                if let PassKind::Grown(n) = kind {
                    self.ui.named(name, &format!(
                    "warning: a passphrase on a grown seed at least partly defeats growing: seed {letter} can then no longer be regrown from root {n}'s plate and passphrase alone. {person} must keep it, and no plate or kit note says whether it exists"
                ));
                } else {
                    self.ui.named(name, "");
                }
                let r = self.ui.offer_kept("the passphrase");
                if self.out(r)? {
                    keep = Some(k.clone());
                }
            }
            let mut first = true;
            let pass = if let Some(k) = keep {
                k
            } else {
                loop {
                    if first {
                        if let PassKind::Grown(n) = kind {
                            // ST-PP-05 begins a grown key's screen (§10).
                            self.ui.named(name, &format!(
                        "warning: a passphrase on a grown seed at least partly defeats growing: seed {letter} can then no longer be regrown from root {n}'s plate and passphrase alone. {person} must keep it, and no plate or kit note says whether it exists"
                    ));
                            self.say(&st_pp_01);
                        } else {
                            self.ui.named(name, &st_pp_01);
                        }
                    } else {
                        self.say(&st_pp_01);
                    }
                    let l = match kind {
                        PassKind::Root(n) => format!("root {n}"),
                        PassKind::Brought => format!("brought {person}"),
                        _ => format!("key {letter}"),
                    };
                    self.hint(crate::practice_ui::Hint::Pass {
                        label: &l,
                        person,
                        second: !first,
                    });
                    first = false;
                    let a = self.ask_hidden()?;
                    self.say(ST_PP_03);
                    let b = self.ask_hidden()?;
                    if *a == *b {
                        break a;
                    }
                    self.say(ST_PP_04);
                }
            };
            let differs = kept.as_ref().is_some_and(|k| **k != *pass);
            if differs && !self.confirm(row)? {
                continue;
            }
            break pass;
        };
        if kept.as_ref().is_some_and(|k| **k != *pass) {
            self.changed(row);
        }
        self.kept_pass.insert(row, pass.clone());
        self.answered();
        // ST-PP-07 or ST-PP-08 (E-SIT-52): the outcome, on every seed's screen.
        let who = match kind {
            PassKind::Root(n) => format!("root {n}"),
            _ => format!("seed {letter}"),
        };
        if pass.is_empty() {
            self.say(&format!("no passphrase: {who} has none"));
        } else {
            self.say(&format!("passphrase set for {who}"));
        }
        if matches!(kind, PassKind::Root(_)) {
            if !pass.is_empty() {
                // K11, right after the repeat (§10).
                self.say(mr_codec::error::T22_ROOT_FORM);
            }
            // The root's screen waits after ST-PP-09 (make_root).
        } else if !pass.is_empty() {
            // K18's text with `seed <n>` read as `seed <L>`.
            let n = 0;
            let t = mr_codec::error::t22_seed_form(n).replacen(
                "seed 0's plate",
                &format!("seed {letter}'s plate"),
                1,
            );
            self.say(&t);
            // ST-PP-06 follows the screen's last answer.
            self.owed_hold = true;
        } else {
            // ST-PP-07 follows the screen's last answer (E-SIT-52).
            self.owed_hold = true;
        }
        Ok(pass)
    }

    /// The fingerprint and the seat records of a seed with its passphrase.
    fn keys_of(
        &self,
        entropy: &[u8],
        pass: &str,
        key: &mr_codec::sitting::plan::Key,
    ) -> (String, Vec<Record>) {
        let network: Network = self
            .inp
            .plan
            .network
            .parse()
            .expect("the plan's network is valid");
        let seed = Seed::from_entropy(SeedLanguage::English, entropy, pass)
            .expect("32 bytes of entropy are a seed");
        let fp = seed.master_fingerprint().to_string();
        let records = key
            .seats
            .iter()
            .map(|s| {
                let xpub = seed
                    .xpub_at(&s.path.parse().expect("the plan's path is valid"), network)
                    .expect("a hardened path derives");
                Record {
                    seat: s.seat,
                    fingerprint: fp.clone(),
                    path: s.path.strip_prefix("m/").unwrap_or(&s.path).to_owned(),
                    xpub: xpub.to_string(),
                }
            })
            .collect();
        (fp, records)
    }

    fn finish_key(
        &self,
        key_ix: usize,
        brought: bool,
        letter: char,
        name: String,
        entropy: Zeroizing<Vec<u8>>,
        pass: Zeroizing<String>,
    ) -> Made {
        let key = &self.inp.plan.keys[key_ix];
        let (fingerprint, records) = self.keys_of(&entropy, &pass, key);
        Made {
            key_ix,
            brought,
            letter,
            person: key.person.clone(),
            role: key.role.clone(),
            name,
            entropy,
            pass,
            fingerprint,
            records,
            kind: Kind::Own,
            asks: true,
            rolls: None,
        }
    }

    // ---- plates (§11.2) ----

    fn plate(&mut self, i: usize) -> R<()> {
        if self.made[self.plates[i].key].brought {
            // ST-PL-12 (§11.1): a new plate, or the key's own backup.
            let name = self.made[self.plates[i].key].name.clone();
            let q = "this seed was brought with its own backup. Engrave a new plate for it? (y/n)";
            let pl = self.pr_label(self.plates[i].key);
            let engrave = self.ask_yn_screen(
                &name,
                q,
                q,
                None,
                Some(crate::practice_ui::Hint::PlNew { label: &pl }),
            )?;
            self.own_backup_set(i, !engrave);
        }
        self.plate_checked(i)
    }

    /// ST-PL-12's answer for plate `i` (`own`: `n`). K7.6: a change `n` to `y` adds an owed
    /// plate to the steel set, so a done `Steel plates` is marked `!`.
    fn own_backup_set(&mut self, i: usize, own: bool) {
        let was = self.plates[i].own_backup;
        self.plates[i].own_backup = own;
        if was && !own && self.plates[i].steel == Steel::Owed {
            self.steps.stale_steel();
            self.sync_steps();
        }
    }

    /// §11.2 steps 1-5 (or §11.3's steps 3-5).
    fn plate_checked(&mut self, i: usize) -> R<()> {
        let title = self.plates[i].title.clone();
        let kept = self.plates[i].state;
        'show: loop {
            if !self.plates[i].own_backup {
                self.show_plate(i)?;
                let st_pl_02 = format!(
                    "is {} written or engraved correctly? y = yes, check it now; n = no, show it again",
                    self.plate_label(i)
                );
                let pl = self.pr_label(self.plates[i].key);
                self.hint(crate::practice_ui::Hint::PlOk { label: &pl });
                if !self.ask_yn(&st_pl_02)? {
                    continue 'show;
                }
            }
            'check: loop {
                // Each check is a screen of its own (E-SIT-17): named.
                let name = self.made[self.plates[i].key].name.clone();
                if self.plates[i].own_backup {
                    // ST-PL-14.
                    self.ui.named(&name, "check this seed's own backup: type it as you keep it, its words or its ms1 string, then an empty line:");
                } else {
                    let n = if self.made[self.plates[i].key].entropy.len() == 16 {
                        12
                    } else {
                        24
                    };
                    // ST-PL-03 (E-SIT-54): one of the two forms; what is asked next.
                    self.ui.named(&name, &format!(
                        "check {}: type it from the steel or the paper, not from memory: either its {n} words or its ms1 string (one of the two, not both), then an empty line. {}",
                        self.plate_label(i),
                        self.next_asked(i)
                    ));
                }
                {
                    let k = self.plates[i].key;
                    let pl = self.pr_label(k);
                    let w = Seed::from_entropy(SeedLanguage::English, &self.made[k].entropy, "")
                        .expect("a seed")
                        .words_text();
                    self.hint(crate::practice_ui::Hint::PlWords {
                        label: &pl,
                        words: &w,
                    });
                }
                let typed = self.read_block()?;
                let want = self.made[self.plates[i].key].entropy.len();
                let outcome = match crate::brought::parse(&typed) {
                    // ST-PL-20 (E-SIT-55): the refusal's reason, no passphrase.
                    Err(r) => Outcome::Refused(r.plate_reason(if want == 16 { 12 } else { 24 })),
                    Ok(e) if e.len() != want && self.other_plate(i, &e).is_none() => {
                        Outcome::Refused(format!(
                            "it has {} words; this plate has {}",
                            if e.len() == 16 { 12 } else { 24 },
                            if want == 16 { 12 } else { 24 }
                        ))
                    }
                    Ok(e) => {
                        let passes = self.ask_plate_passes(i)?;
                        match self.compare(i, &e, &passes) {
                            Outcome::NotThisSeed => {
                                Outcome::Differs(self.first_difference(i, &e, &typed))
                            }
                            o => o,
                        }
                    }
                };
                let label = self.plate_label(i);
                let scripted = matches!(outcome, Outcome::KeysDiffer(_));
                match outcome {
                    Outcome::Matches => {
                        self.say(&format!("{label} is checked: it matches"));
                        // §T7.3: the check's result, when it differs from the kept one.
                        let id = self.plate_step(i);
                        if kept == State::Skipped {
                            if !self.confirm(id)? {
                                return Ok(());
                            }
                            self.changed(id);
                        }
                        self.plates[i].state = State::Checked;
                        // §T7.3: the plate row's answer is taken with its result.
                        self.answered();
                        // ST-PL-04 follows the screen's last answer.
                        self.hold()?;
                        return Ok(());
                    }
                    Outcome::Other(j, checked) => {
                        let how = if checked {
                            "already checked"
                        } else {
                            "not engraved yet"
                        };
                        let other = self.plate_label(j);
                        self.say(&format!(
                            "this is {other}, {how}; type {label}, just engraved"
                        ));
                        // ST-PL-05, ST-PL-06: the next check starts a screen.
                        self.hold()?;
                        continue 'check;
                    }
                    Outcome::NotThisSeed => unreachable!("NotThisSeed becomes Differs"),
                    Outcome::Differs(where_) => self.say(&format!(
                        "this is not the seed of {label}: {where_}. Type it again from the steel or the paper; if it fails again, engrave it again"
                    )),
                    Outcome::Refused(reason) => {
                        self.say(&format!("{label} was not read: {reason}"));
                    }
                    Outcome::KeysDiffer(name) => self.say(&format!(
                        "the words of {label} match, but with the passphrase typed for {name} the keys differ: type that passphrase again"
                    )),
                }
                // Step 5.
                loop {
                    if scripted {
                        let pl = self.pr_label(self.plates[i].key);
                        self.hint(crate::practice_ui::Hint::PlAgain { label: &pl });
                    } else {
                        self.hint(crate::practice_ui::Hint::Other);
                    }
                    self.say(ST_PL_09);
                    let a = self.ask()?;
                    match trim_eol(&a).to_ascii_lowercase().as_str() {
                        "a" => continue 'check,
                        "e" => {
                            // §11.3 (E-SIT-24): `e` at a brought key's own-backup
                            // check makes the plate, as ST-PL-12's `y`.
                            self.own_backup_set(i, false);
                            continue 'show;
                        }
                        "s" => {
                            let covers = self.covers(i);
                            self.say(&format!(
                                "skipping leaves {label} unchecked: the hand-back marks {covers} verified no, and mr-gui warns until it is checked. To skip, type exactly: plate {title} is not checked"
                            ));
                            let typed = self.ask()?;
                            if crate::net::matches_rule(
                                &typed,
                                &format!("plate {title} is not checked"),
                            ) {
                                let id = self.plate_step(i);
                                if kept == State::Checked {
                                    if !self.confirm(id)? {
                                        return Ok(());
                                    }
                                    self.changed(id);
                                }
                                self.plates[i].state = State::Skipped;
                                self.answered();
                                return Ok(());
                            }
                            self.say(ST_PL_11);
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    /// `<PLATE>` (E-SIT-54): whose plate, its title quoted.
    fn plate_label(&self, i: usize) -> String {
        let t = &self.plates[i].title;
        match self.plates[i].plate {
            Plate::Root(n) => format!("root {n}'s plate \"{t}\""),
            Plate::Key(l) => format!("seed {l}'s plate \"{t}\""),
            Plate::Hot => format!("the phone wallet seed's plate \"{t}\""),
        }
    }

    /// ST-PL-03's `<next>` (E-SIT-54): the passphrases §11.2 step 3 asks.
    fn next_asked(&self, i: usize) -> String {
        let k = self.plates[i].key;
        let mut who: Vec<String> = Vec::new();
        if self.made[k].asks {
            who.push(match self.made[k].kind {
                Kind::Root { number, .. } => format!("root {number}"),
                _ => format!("seed {}", self.made[k].letter),
            });
        }
        if let Kind::Root { children, .. } = &self.made[k].kind {
            for c in children {
                if self.made[*c].asks {
                    who.push(format!("seed {}", self.made[*c].letter));
                }
            }
        }
        if who.is_empty() {
            "No passphrase is asked for this plate".to_owned()
        } else {
            format!(
                "Then mr-sitting asks the passphrase of {}",
                who.join(", then of ")
            )
        }
    }

    /// The §11.1 plate other than `i` whose seed is `typed` (E-SIT-24).
    fn other_plate(&self, i: usize, typed: &[u8]) -> Option<usize> {
        if self.plates[i].own_backup {
            return None;
        }
        self.plates.iter().enumerate().position(|(j, p)| {
            !p.own_backup && !p.show_only && j != i && *self.made[p.key].entropy == *typed
        })
    }

    /// ST-PL-07's `<where>`: the first typed word that is not the plate's,
    /// or the ms1 string (E-SIT-55).
    fn first_difference(&self, i: usize, typed: &[u8], text: &str) -> String {
        let flat: Zeroizing<String> =
            Zeroizing::new(text.split_whitespace().collect::<Vec<_>>().join(" "));
        if mr_codec::seeds::is_ms1(&flat) {
            return "a character of the ms1 string is mistyped or mis-engraved".to_owned();
        }
        let words = |e: &[u8]| {
            Seed::from_entropy(SeedLanguage::English, e, "")
                .expect("a seed")
                .words_text()
        };
        let want = words(&self.made[self.plates[i].key].entropy);
        let got = words(typed);
        let n = want
            .split(' ')
            .zip(got.split(' '))
            .position(|(a, b)| a != b)
            .map_or(1, |x| x + 1);
        format!(
            "word {n} is not this seed's word {n} (the first that differs): it is mistyped or mis-engraved"
        )
    }

    /// ST-PL-10's `<the keys it covers>` (E-SIT-19).
    fn covers(&self, i: usize) -> String {
        let m = &self.made[self.plates[i].key];
        match &m.kind {
            Kind::Root { children, .. } => {
                let ls: Vec<String> = children
                    .iter()
                    .map(|c| self.made[*c].letter.to_string())
                    .collect();
                format!(
                    "{} and every seed grown from it ({})",
                    m.name,
                    ls.join(", ")
                )
            }
            _ => m.name.clone(),
        }
    }

    /// Step 1: I3, the secret screen, ST-PL-01 and its Enter.
    fn show_plate(&mut self, i: usize) -> R<()> {
        self.retest()?;
        let m = &self.made[self.plates[i].key];
        let title = self.plates[i].title.clone();
        let words = Seed::from_entropy(SeedLanguage::English, &m.entropy, "")
            .expect("a seed")
            .words_text();
        let ms1 = Zeroizing::new(
            mr_codec::root::entropy_plate_string(&m.entropy).expect("an entropy plate string"),
        );
        let name = m.name.clone();
        // ST-PL-17 (E-SIT-41): a seed drawn by dice, hand-checkable.
        let pl17 = m.rolls.as_ref().and_then(|r| {
            crate::tui::pl17_lines(&m.entropy, r, m.letter, matches!(m.kind, Kind::Root { .. }))
        });
        self.ui.named(&name, "");
        let pl = self.pr_label(self.plates[i].key);
        self.hint(crate::practice_ui::Hint::Words { label: &pl });
        self.plates[i].shown = true;
        self.say_words(&words);
        // The ms1 string in groups of 4, at most 10 groups to a line, so no
        // terminal wraps a short last group onto a line of its own (E-SIT-59).
        let groups: Vec<&str> = ms1
            .as_bytes()
            .chunks(4)
            .map(|c| std::str::from_utf8(c).unwrap_or(""))
            .collect();
        for row in groups.chunks(10) {
            let line: Zeroizing<String> = Zeroizing::new(row.join(" "));
            self.say(&line);
        }
        // ST-PL-18 and ST-PL-19 (E-SIT-54): what these are; that they are secrets.
        let (st_pl_18, st_pl_19) = self.plate_what(i);
        self.say(&st_pl_18);
        self.say(&st_pl_19);
        if self.ui.is_tui() {
            if let Some(lines) = pl17 {
                self.ui.set_toggle(lines);
            }
        }
        if matches!(self.made[self.plates[i].key].kind, Kind::Hot { .. }) {
            let person = self.made[self.plates[i].key].person.clone();
            self.say(&st_hot_05(&person));
        }
        // K3 step 6: no I3 write; ST-PL-01 when `Steel plates` is listed, else ST-PL-01b.
        if self.steel_listed() {
            self.say(&format!(
                "make plate \"{title}\" now: write these words and the ms1 string on paper under the title \"{title}\", or engrave them on steel by typing them on the SeedHammer. After the wallet check, this sitting's steel plates step can have the SeedHammer cut this plate on steel from a sealed payload. Press Enter when the plate is done"
            ));
        } else {
            self.say(&format!(
                "make plate \"{title}\" now: write these words and the ms1 string on paper, or engrave them on steel by typing them on the SeedHammer, under the title \"{title}\". This sitting has no steel plates step: this computer has no RAM-only folder for the plates file. Press Enter when the plate is done"
            ));
        }
        self.ask()?;
        Ok(())
    }

    /// ST-PL-18 and ST-PL-19 of plate `i` (E-SIT-54).
    fn plate_what(&self, i: usize) -> (String, String) {
        let m = &self.made[self.plates[i].key];
        let n_words = if m.entropy.len() == 16 { 12 } else { 24 };
        let tail = "Show them to no one, and photograph neither";
        match &m.kind {
            Kind::Root {
                number: n,
                children,
            } => {
                let ls: Vec<char> = children.iter().map(|c| self.made[*c].letter).collect();
                (
                    format!(
                        "the 24 words above are root {n}'s seed; the ms1 string under them is the same seed, written another way (codex32): either one alone restores root {n}. Root {n} is never loaded on a signer: its plate is kept to make again the seeds grown from it ({}), with mr-sitting child",
                        and_list(&ls)
                    ),
                    format!(
                        "these are secrets: anyone who reads the words or the ms1 string can make root {n} and the seeds grown from it again (with root {n}'s passphrase, if it has one) and sign with them. {tail}"
                    ),
                )
            }
            Kind::Hot { .. } => (
                format!(
                    "the {n_words} words above are the phone wallet seed; the ms1 string under them is the same seed, written another way (codex32): either one alone restores it"
                ),
                format!(
                    "these are secrets: anyone who reads the words or the ms1 string can spend from the phone wallet. {tail}"
                ),
            ),
            _ => {
                let l = m.letter;
                (
                    format!(
                        "the {n_words} words above are seed {l}'s seed, for {}'s signer; the ms1 string under them is the same seed, written another way (codex32): either one alone restores seed {l}",
                        m.person
                    ),
                    format!(
                        "these are secrets: anyone who reads the words or the ms1 string can sign as seed {l} (with its passphrase, if it has one). {tail}"
                    ),
                )
            }
        }
    }

    /// The words, numbered, four to a line (§11.2 step 1's layout).
    fn say_words(&mut self, words: &str) {
        use std::fmt::Write as _;
        let ws: Vec<&str> = words.split(' ').collect();
        for (r, row) in ws.chunks(4).enumerate() {
            // Written into a buffer sized up front (a row is at most 50
            // bytes for the English list), so nothing reallocates and no
            // `format!` temporary holds the words.
            let mut line = Zeroizing::new(String::with_capacity(160));
            for (c, w) in row.iter().enumerate() {
                if c > 0 {
                    line.push_str("  ");
                }
                let _ = write!(line, "{:>2} {w:<8}", r * 4 + c + 1);
            }
            self.say(line.trim_end());
        }
    }

    /// §11.1's ST-PL-13 screen: a creator's grown key, its words, no plate.
    fn show_words(&mut self, i: usize) -> R<()> {
        self.retest()?;
        let m = &self.made[self.plates[i].key];
        let words = Seed::from_entropy(SeedLanguage::English, &m.entropy, "")
            .expect("a seed")
            .words_text();
        let name = m.name.clone();
        let person = m.person.clone();
        let tail = match m.kind {
            Kind::Grown { root, .. } => {
                let Kind::Root { number, .. } = self.made[root].kind else {
                    unreachable!("a grown key's root is a root");
                };
                format!(
                    "no plate of its own: root {number}'s plate ({ROOT_TITLE}) stands in for it. Its words are shown to load on {person}'s signer; later, regrow them from root {number}'s plate with mr-sitting child"
                )
            }
            // §11.1: the phone wallet seed's words screen.
            Kind::Hot { .. } => st_hot_05(&person),
            _ => unreachable!("only a grown key or the phone wallet seed has a words screen"),
        };
        self.ui.named(&name, "");
        let pl = self.pr_label(self.plates[i].key);
        self.hint(crate::practice_ui::Hint::Words { label: &pl });
        self.plates[i].shown = true;
        self.say_words(&words);
        self.say(&tail);
        self.say(ST_UI_01);
        self.ask()?;
        Ok(())
    }

    /// ST-PL-15 (and ST-PL-16 for each grown key of a root that §10 asks):
    /// the plate's passphrases, each once.
    fn ask_plate_passes(&mut self, i: usize) -> R<Passes> {
        let k = self.plates[i].key;
        let mut p = Passes {
            own: Zeroizing::new(String::new()),
            grown: Vec::new(),
        };
        if self.made[k].asks {
            let t = format!(
                "{}: its passphrase, as {} types it to sign (empty for none; not shown):",
                self.made[k].name, self.made[k].person
            );
            let pl = self.pr_label(k);
            let first = self.pl_asked.insert(pl.clone());
            self.hint(crate::practice_ui::Hint::PlPass { label: &pl, first });
            self.say(&t);
            // "not shown" (ST-PL-15): hidden as it is typed.
            p.own = self.ask_hidden()?;
        }
        if let Kind::Root { children, .. } = self.made[k].kind.clone() {
            for c in children {
                if self.made[c].asks {
                    let t = format!(
                        "{}: its own passphrase, if it was given one (empty for none; not shown):",
                        self.made[c].name
                    );
                    let pl = self.pr_label(c);
                    let first = self.pl_asked.insert(pl.clone());
                    self.hint(crate::practice_ui::Hint::PlPass { label: &pl, first });
                    self.say(&t);
                    let a = self.ask_hidden()?;
                    p.grown.push((c, a));
                }
            }
        }
        Ok(p)
    }

    /// Walk 2b for the root made at `root` (its entropy `entropy`) with
    /// `pass`: the child of `letter`, its entropy and index.
    fn regrow(&self, entropy: &[u8], pass: &str, letter: char) -> (Zeroizing<Vec<u8>>, u32) {
        let network: Network = self
            .inp
            .plan
            .network
            .parse()
            .expect("the plan's network is valid");
        let e: Zeroizing<[u8; 32]> =
            Zeroizing::new(entropy.try_into().expect("a root's entropy is 32 bytes"));
        let master = mr_codec::root::root_master(&e, pass).expect("a root master");
        let link = mr_codec::bip85::grown(
            &master,
            mr_codec::root::coin(network),
            u8::try_from(u32::from(letter) - u32::from('A')).expect("a letter B to P"),
        )
        .expect("a letter's window holds it (walk 2b)");
        let ent = mr_codec::root::words_entropy(&link.words).expect("a child's words");
        (ent, link.index)
    }

    fn compare(&self, i: usize, typed: &[u8], passes: &Passes) -> Outcome {
        if *self.made[self.plates[i].key].entropy != *typed {
            // E-SIT-24: "another plate" is a §11.1 plate; a brought key checked
            // from its own backup is none, and an own-backup check has no
            // ST-PL-05 or ST-PL-06 at all.
            for (j, p) in self.plates.iter().enumerate() {
                if !self.plates[i].own_backup
                    && !p.own_backup
                    && !p.show_only
                    && j != i
                    && *self.made[p.key].entropy == *typed
                {
                    return Outcome::Other(j, p.state != State::Pending);
                }
            }
            return Outcome::NotThisSeed;
        }
        let m = &self.made[self.plates[i].key];
        if matches!(m.kind, Kind::Hot { .. }) {
            // The phone wallet seed has no passphrase (B51): equal entropy is
            // equal keys.
            return Outcome::Matches;
        }
        if let Kind::Root { children, .. } = &m.kind {
            // E-SIT-34: the root first, then its grown keys in plan order.
            let e: Zeroizing<Vec<u8>> = Zeroizing::new(typed.to_vec());
            let fp = Seed::from_entropy(SeedLanguage::English, &e, &passes.own)
                .expect("a root's seed")
                .master_fingerprint()
                .to_string();
            if fp != m.fingerprint {
                return Outcome::KeysDiffer(m.name.clone());
            }
            for c in children {
                let cm = &self.made[*c];
                let cpass = passes
                    .grown
                    .iter()
                    .find(|(x, _)| x == c)
                    .map_or("", |(_, p)| p.as_str());
                let (ent, index) = self.regrow(typed, &passes.own, cm.letter);
                let (cfp, records) = self.keys_of(&ent, cpass, &self.inp.plan.keys[cm.key_ix]);
                let Kind::Grown { index: want, .. } = cm.kind else {
                    unreachable!("a root's children are grown keys");
                };
                if index != want || cfp != cm.fingerprint || records != cm.records {
                    return Outcome::KeysDiffer(cm.name.clone());
                }
            }
            return Outcome::Matches;
        }
        let key = &self.inp.plan.keys[m.key_ix];
        let (fp, records) = self.keys_of(typed, &passes.own, key);
        if fp == m.fingerprint && records == m.records {
            Outcome::Matches
        } else {
            Outcome::KeysDiffer(m.name.clone())
        }
    }

    // ---- I2 (§5) ----

    fn write_hand_back(&mut self) -> R<()> {
        // `verified yes` only for a plate whose check is current: a skipped
        // one, or one whose row is still `!`, reads as no (build readings 5,
        // C-1; unreachable while `Steps::target_of` refuses rows past a `!`).
        let plate_skipped = |k: usize| {
            self.plates.iter().enumerate().any(|(i, p)| {
                p.key == k && (p.state == State::Skipped || self.steps.is_stale(self.plate_step(i)))
            })
        };
        let roots = self
            .made
            .iter()
            .enumerate()
            .filter_map(|(i, m)| {
                let Kind::Root { number, children } = &m.kind else {
                    return None;
                };
                let letters = self
                    .inp
                    .plan
                    .roots
                    .iter()
                    .find(|r| r.number == *number)
                    .map(|r| r.letters.clone())
                    .unwrap_or_default();
                let children = children
                    .iter()
                    .map(|c| {
                        let cm = &self.made[*c];
                        let Kind::Grown { index, .. } = cm.kind else {
                            unreachable!("a root's children are grown keys");
                        };
                        handback::Child {
                            letter: cm.letter,
                            index,
                            fingerprint: cm.fingerprint.clone(),
                        }
                    })
                    .collect();
                Some(handback::Root {
                    number: *number,
                    letters,
                    children,
                    verified: !plate_skipped(i),
                })
            })
            .collect();
        let hot = self.hot_block(&plate_skipped);
        let keys = self
            .made
            .iter()
            .enumerate()
            .filter(|(_, m)| !matches!(m.kind, Kind::Root { .. } | Kind::Hot { .. }))
            .map(|(i, m)| {
                // A root's plate covers every key grown from it.
                let skipped = plate_skipped(i)
                    || matches!(m.kind, Kind::Grown { root, .. } if plate_skipped(root));
                handback::Key {
                    letter: m.letter,
                    person: m.person.clone(),
                    role: m.role.clone(),
                    fingerprint: m.fingerprint.clone(),
                    records: m.records.clone(),
                    verified: !skipped,
                }
            })
            .collect();
        let h = HandBack {
            network: self.inp.plan.network.clone(),
            plan_id: self.inp.plan.plan_id.clone(),
            plan_sha256: self.inp.plan_sha256.clone(),
            made_by_version: env!("CARGO_PKG_VERSION").to_owned(),
            made_by_commit: crate::version::made_by_commit(mr_cli::GIT_COMMIT),
            networked: self.inp.networked,
            roots,
            keys,
            hot,
            practice: self.ui.practice().is_some(),
        };
        let bytes = handback::write(&h);
        let path = self.inp.hand_back.to_owned();
        // ST-HB-W1 (or the first ST-HB-W2) to ST-END-01 is one unnamed screen.
        self.ui.screen();
        self.hint(crate::practice_ui::Hint::HandBack);
        let tui = self.ui.is_tui();
        if tui {
            // §T9.3: nothing is written until Enter.
            let t = self.st_w_01();
            self.say(&t);
            self.ask()?;
        }
        let mut links: Vec<String> = Vec::new();
        loop {
            match wipe::write_atomic(&path, &bytes) {
                Ok(w) => {
                    links.extend(w);
                    break;
                }
                Err(e) => {
                    self.say(&format!(
                        "the hand-back could not be written to {} ({e}): fix the drive and press Enter to try again",
                        self.pshow(&path)
                    ));
                    self.ask()?;
                }
            }
        }
        self.written = true;
        self.practice_closing(&bytes);
        self.last_hb = Some((h, sha256_hex(&bytes)));
        wipe::register_hand_back(path.clone());
        if tui {
            // ST-HB-W3 after a cost of §T7.4, else ST-HB-W4.
            let text = match self.replaced_to.take() {
                Some(to) => format!(
                    "Hand-back written again: {}. The one before is now {}. In mr-gui, look the keys over and press Mint again; this screen then finds the wallet by itself.",
                    self.pshow(&path),
                    to.display()
                ),
                None => format!(
                    "Hand-back written: {}. In mr-gui, look the keys over and press Mint; this screen then finds the wallet by itself.",
                    path.display()
                ),
            };
            self.say(&text);
            // §T5.3: locked until the wait it begins ends (no closing paths, no wait).
            self.steps
                .lock(self.inp.closing_in.is_some() && self.inp.closing_out.is_some());
        } else {
            self.say(&format!("hand-back written: {}", self.pshow(&path)));
        }
        self.ack_links(&links)?;
        if tui {
            self.say("");
        }
        Ok(())
    }

    /// §T12.8: in a practice run that matches the library, the case's
    /// closing-in file is written at the closing-in path; ST-PR-10, else ST-PR-11.
    fn practice_closing(&mut self, bytes: &[u8]) {
        let Some(run) = self.ui.practice() else {
            return;
        };
        let strip = |b: &[u8]| -> Vec<String> {
            String::from_utf8_lossy(b)
                .lines()
                .filter(|l| !l.starts_with("made-by ") && !l.starts_with("networked "))
                .map(str::to_owned)
                .collect()
        };
        let same = strip(bytes) == strip(&run.case.hand_back);
        let (case, shown) = (run.case.name.clone(), run.shown("closing-in"));
        let stored = String::from_utf8_lossy(&run.case.closing_in).into_owned();
        let sha = sha256_hex(bytes);
        let mut ok = false;
        if let (true, false, Some(cin)) = (same, self.ui.practice_changed(), self.inp.closing_in) {
            let text: String = stored
                .lines()
                .map(|l| {
                    if l.starts_with("handback-sha256 ") {
                        format!("handback-sha256 {sha}\n")
                    } else {
                        format!("{l}\n")
                    }
                })
                .collect();
            ok = wipe::write_atomic(cin, text.as_bytes()).is_ok();
        }
        self.pr_note = Some(if ok {
            format!(
                "practice: the stored closing file for case {case} is now at {shown}, as mr-gui would write it from this hand-back"
            )
        } else {
            "practice: this run changed, so no stored closing file fits its hand-back: press s to skip the check and end the practice (line mode: type skip)".to_owned()
        });
    }

    /// E-SIT-46: each ST-LINK-01, then ST-UI-01 and one answer line in
    /// either mode; nothing when no link was found.
    fn ack_links(&mut self, links: &[String]) -> R<()> {
        if links.is_empty() {
            return Ok(());
        }
        for w in links {
            self.say(w);
        }
        self.say(ST_UI_01);
        self.ask().map(|_| ())
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PassKind {
    /// ST-PP-01.
    Own,
    /// ST-PP-02.
    Brought,
    /// ST-PP-05 first, for a grown key of root `n`.
    Grown(u32),
    /// Root `n`'s (K11 after a non-empty one).
    Root(u32),
}

/// The passphrases typed at a plate's check (step 3).
struct Passes {
    /// ST-PL-15's (empty when the key asks none).
    own: Zeroizing<String>,
    /// ST-PL-16's: a root's grown keys that §10 asks, by `made` index.
    grown: Vec<(usize, Zeroizing<String>)>,
}

enum Outcome {
    Matches,
    /// The typed plate is another plate of this session (its index in
    /// `plates`, whether it is checked already).
    Other(usize, bool),
    NotThisSeed,
    /// ST-PL-07's `<where>` (E-SIT-55).
    Differs(String),
    /// ST-PL-20's `<reason>` (E-SIT-55).
    Refused(String),
    KeysDiffer(String),
}

/// `A`, `A or B`, `A, B or C` (ST-BR-12's and ST-PL-18's `<letters>`).
fn or_list(letters: &[char]) -> String {
    let all: Vec<String> = letters.iter().map(char::to_string).collect();
    match all.split_last() {
        None => String::new(),
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} or {last}", rest.join(", ")),
    }
}

/// `A`, `A and B`, `A, B and C` (ST-PL-18's root `<letters>`).
fn and_list(letters: &[char]) -> String {
    or_list(letters).replace(" or ", " and ")
}
