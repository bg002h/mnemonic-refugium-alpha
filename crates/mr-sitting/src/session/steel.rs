//! The `Steel plates` row (spec S3 K7): the sealed payload written to the
//! SeedHammer with picotool, each plate typed back from the steel, the erase.

use super::*;
use crate::picotool::{self, Erase, Runner};
use mr_codec::sitting::blob::{self, SealPlate};

/// What a steel-set plate's steel copy is (K7.6).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Steel {
    /// Not cut, or its steel copy is not current: owed.
    Owed,
    /// Its read-back matched (ST-SH-11): "checked on steel".
    Checked,
    /// "No steel copy".
    NoCopy,
}

/// Whether the SeedHammer may hold this sitting's payload (K7.2 step 4, K7.9).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Device {
    /// No write has run since the last blank erase.
    None,
    /// A write has started and no erase has read back blank.
    May,
    /// K7.9: the holder left the payload on it.
    Left,
}

/// Where the row is while its work is under way (K7.6): re-entered, it shows that prompt.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Stage {
    /// ST-SH-02 of the payload (the connect prompt), and ST-SH-03.
    Write,
    /// ST-SH-08 for the plate `k` of the payload.
    Read(usize),
    /// ST-SH-13 for the plate `k` of the payload.
    Skip(usize),
    /// ST-SH-15.
    Erase,
}

/// The row's run (K7.2): the owed plates, their payloads and the prompt it is at.
#[derive(Clone, Debug)]
pub(super) struct SteelRun {
    owed: Vec<usize>,
    ranges: Vec<std::ops::Range<usize>>,
    /// The payload (0-based).
    x: usize,
    stage: Stage,
}

/// Whether going back to row `t` while the device may hold the payload erases first (K7.6).
pub(super) fn erase_first(t: crate::steps::Id) -> bool {
    !matches!(
        t,
        crate::steps::Id::PlatesPw | crate::steps::Id::SteelPlates | crate::steps::Id::End
    )
}

/// ST-SH-22 (K11): the escape's text.
const ST_SH_22: &str = "the SeedHammer was not erased and may still hold this sitting's sealed payload; mr-sitting goes on without erasing it. Keep the SeedHammer in your custody: before it leaves your custody, connect it in BOOTSEL and run mr-sitting erase-sealed until it says the region reads back blank, then destroy the plates password paper. If the SeedHammer is already out of your custody, your seeds stand while the plates password paper is in your custody: destroy it when this sitting ends. If that paper may also be lost, treat this sitting's seeds as exposed and run the plan again (new draws make new seeds); a seed you brought and made a new plate for here is exposed too: do not bring it again, bring a different seed, and move any other funds that seed holds; deposit nothing more to this wallet, and once the new plan's wallet exists, move all funds in this wallet to it. Your paper plates and the steel plates checked here stay good while the plates password paper is in your custody.";

const ST_SH_04: &str = "press Enter, or type none";
const CHECK_BOARD: &str =
    "check that it is the only board plugged into this computer and that it is in BOOTSEL";

/// ST-SH-19's `<left>` part.
const ST_SH_19_LEFT: &str =
    "the SeedHammer was not erased: run mr-sitting erase-sealed before it leaves your custody";

/// ST-SH-19's `<left>` part in practice (K11).
const ST_SH_19_LEFT_PRACTICE: &str = "the emulator file was not erased";

/// ST-END-02's `<left>` (K11).
fn end_02_left() -> String {
    format!(
        "the SeedHammer may still hold this sitting's sealed payload: before it leaves your custody, connect it in BOOTSEL and run mr-sitting erase-sealed (if it leaves your custody before that, {}), then ",
        wipe::CUSTODY_TAIL
    )
}

/// ASCII case folded, spaces and tabs at the ends cut (K7.2 step 1).
fn fold(a: &str) -> String {
    a.trim_matches([' ', '\t']).to_ascii_lowercase()
}

/// ST-SH-38 (K11): the not-served form of ST-SH-30's `<open>`, and the refusal.
const ST_SH_38: &str = "mr-sitting cannot serve the SeedHammer emulator here. Type none to cut no steel plate in this practice";

/// Reads `path` whole, a link refused (`O_NOFOLLOW`, K7.8).
fn read_nofollow(path: &std::path::Path) -> std::io::Result<Vec<u8>> {
    use std::io::Read as _;
    use std::os::unix::fs::OpenOptionsExt as _;
    let mut f = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW)
        .open(path)?;
    let mut v = Vec::new();
    f.by_ref().take(1 << 20).read_to_end(&mut v)?;
    Ok(v)
}

impl Session<'_, '_> {
    /// K7.8: this session is a practice.
    pub(super) fn is_practice(&self) -> bool {
        self.ui.practice().is_some()
    }

    /// A new screen of the row; in a practice its footer is ST-PF-28.
    fn steel_screen(&mut self) {
        self.ui.screen();
        if self.is_practice() {
            self.hint(crate::practice_ui::Hint::Steel);
        }
    }

    /// K7.8: `<RAM folder>/refugium-emulator-<plan-id>.bin`, the sealed region of the emulator.
    fn emu_path(&self) -> std::path::PathBuf {
        let name = format!("refugium-emulator-{}.bin", self.inp.plan.plan_id);
        self.ram
            .as_ref()
            .map_or_else(|| std::path::PathBuf::from(&name), |r| r.file_path(&name))
    }

    /// K7.8: the first ST-SH-30 starts the page server, once; ST-SH-37 when it cannot.
    fn emu_start(&mut self) {
        if self.emu_tried {
            return;
        }
        self.emu_tried = true;
        match crate::emulator::Server::start() {
            Ok(s) => self.emu = Some(s),
            Err(d) => self.say(&format!(
                "warning: mr-sitting cannot serve the SeedHammer emulator on this computer ({d}). You can type none at the next prompt to cut no steel plate in this practice"
            )),
        }
    }

    /// K7.8's write: the emulator file holds `bytes`, then reads back the same.
    /// `Err` is ST-SH-31's `<detail>`.
    fn emu_put(&mut self, bytes: &[u8]) -> Result<Vec<String>, String> {
        let Some(ram) = &self.ram else {
            return Err("no RAM folder".to_owned());
        };
        let name = format!("refugium-emulator-{}.bin", self.inp.plan.plan_id);
        let links = ram
            .put(&name, bytes)
            .map_err(|e| e.to_string())?
            .into_iter()
            .collect::<Vec<_>>();
        let back = read_nofollow(&ram.file_path(&name)).map_err(|e| e.to_string())?;
        if back.len() != picotool::REGION_LEN {
            return Err(format!(
                "it read back {} bytes, not {}",
                back.len(),
                picotool::REGION_LEN
            ));
        }
        if back != bytes {
            // An erase writes blank bytes: its detail counts the bytes not erased (ST-SH-34).
            if bytes.iter().all(|b| *b == 0xFF) {
                let n = back.iter().filter(|b| **b != 0xFF).count();
                return Err(format!(
                    "{n} of {} bytes are not erased",
                    picotool::REGION_LEN
                ));
            }
            return Err("it read back different bytes".to_owned());
        }
        Ok(links)
    }

    /// K7.1: the `Plates password` and `Steel plates` rows are listed.
    pub(super) fn steel_listed(&self) -> bool {
        self.ram.is_some() && self.plates.iter().any(|p| !p.show_only)
    }

    /// K4.1: the plates of the steel set, in steel order (indexes into `plates`).
    pub(super) fn steel_set(&self) -> Vec<usize> {
        let mut v: Vec<usize> = (0..self.plates.len())
            .filter(|&i| !self.plates[i].show_only && !self.plates[i].own_backup)
            .collect();
        v.sort_by_key(|&i| match self.plates[i].plate {
            Plate::Key(l) => (0u8, u32::from(l)),
            Plate::Root(n) => (1, n),
            Plate::Hot => (2, 0),
        });
        v
    }

    /// `"<TITLE>"`, joined by `, ` (K11's `<list>`).
    fn steel_list(&self, idx: &[usize]) -> String {
        idx.iter()
            .map(|&i| format!("\"{}\"", self.plates[i].title))
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// The words count of the plates password (the blob's `pw_form`).
    fn pw_form(&self) -> u8 {
        let n = self.pw_drawn.as_ref().map_or(6, |w| w.split(' ').count());
        u8::try_from(n).unwrap_or(6)
    }

    /// K4.3: the region image of the payload of `plates` (indexes, steel order),
    /// sealed under the session's key with the given `iv`.
    pub(super) fn steel_image(
        &self,
        plates: &[usize],
        key: &PlatesKey,
        iv: &[u8; 12],
    ) -> Result<Vec<u8>, String> {
        let recs: Vec<SealPlate> = plates
            .iter()
            .map(|&i| {
                let m = &self.made[self.plates[i].key];
                SealPlate {
                    title: self.plates[i].title.clone(),
                    ms1: Zeroizing::new(
                        mr_codec::root::entropy_plate_string(&m.entropy)
                            .expect("an entropy plate string"),
                    ),
                }
            })
            .collect();
        let blob = blob::seal(&recs, &key.key, &key.salt, iv, self.pw_form())
            .map_err(|e| e.to_string())?;
        Ok(blob::region_image(&blob))
    }

    /// K7.2 step 3: the plates file of payload `plates`, a fresh iv. The first
    /// call after a failed salt draw draws the salt again.
    fn steel_write(&mut self, plates: &[usize]) -> Result<Vec<String>, (String, Vec<String>)> {
        // §T9.3: `plates.tmp` is made by this attempt, whether or not it succeeds.
        self.plates_file = true;
        let made = (|| -> std::io::Result<Vec<u8>> {
            if self.pw_key.is_none() {
                let Some(words) = self.pw_words.as_ref() else {
                    return Err(std::io::Error::other("no plates password"));
                };
                let mut salt = [0u8; 16];
                (self.inp.rng)(&mut salt)?;
                let key = mr_codec::sitting::sealed::plates_key(
                    words,
                    &salt,
                    mr_codec::sitting::sealed::PLATES_ITERATIONS,
                );
                self.pw_key = Some(PlatesKey { key, salt });
                self.pw_words = None;
            }
            let mut iv = [0u8; 12];
            // A practice's inputs are all published but the iv (K7.8): it is drawn from the OS.
            if self.is_practice() {
                super::os_rng(&mut iv)?;
            } else {
                (self.inp.rng)(&mut iv)?;
            }
            let k = self.pw_key.as_ref().expect("the key was just made");
            self.steel_image(plates, k, &iv)
                .map_err(std::io::Error::other)
        })();
        let Some(ram) = &self.ram else {
            return Err(("no RAM folder".to_owned(), Vec::new()));
        };
        match made.and_then(|bytes| ram.put("plates", &bytes)) {
            Ok(w) => Ok(w.into_iter().collect()),
            Err(e) => {
                let mut lines: Vec<String> = Vec::new();
                let links: Vec<String> = ram
                    .wipe_one("plates", &mut |t| lines.push(t.to_owned()))
                    .into_iter()
                    .collect();
                lines.push(format!(
                    "warning: the plates file could not be written ({e}): the SeedHammer was not written"
                ));
                Err((lines.join("\n"), links))
            }
        }
    }

    pub(super) fn device_set(&mut self, d: Device) {
        self.device = d;
        // A practice touches no device: ST-Q-02, ST-END-04 and ST-END-02 name none (K8).
        wipe::register_device(d != Device::None && !self.is_practice());
        self.sync_steps();
    }

    /// ST-END-02's `<pw>`: the paper of the plates password, with `<left>` when
    /// the device is left holding the payload (K8).
    pub(super) fn st_end_02_pw(&self) -> String {
        if self.pw_drawn.is_none() {
            return String::new();
        }
        let left = if self.device == Device::Left && !self.is_practice() {
            end_02_left()
        } else {
            String::new()
        };
        format!("; (4) {left}destroy the paper with the plates password")
    }

    /// K7: the row.
    pub(super) fn steel_plates(&mut self) -> R<()> {
        self.at(crate::steps::Id::SteelPlates);
        self.steel_screen();
        if let Some(t) = self.pending_back {
            return self.steel_back(t);
        }
        if let Some(run) = self.steel_run.clone() {
            return self.steel_go(run, true);
        }
        let owed: Vec<usize> = self
            .steel_set()
            .into_iter()
            .filter(|&i| self.plates[i].steel == Steel::Owed)
            .collect();
        if owed.is_empty() {
            // K7.5: a write since the last blank erase is erased at the row's end.
            return self.steel_leave();
        }
        let titles: Vec<&str> = owed
            .iter()
            .map(|&i| self.plates[i].title.as_str())
            .collect();
        let ranges = blob::split(&titles);
        let y = ranges.len();
        let payloads = if y == 1 {
            "one sealed payload".to_owned()
        } else {
            format!("{y} sealed payloads, one after another")
        };
        let list = self.steel_list(&owed);
        self.say(&format!(
            "steel plates: the SeedHammer can cut {list} on steel from {payloads}. For each payload, mr-sitting writes it to the SeedHammer; you open it there with the plates password (about 80 seconds) and cut its plates (about 21 minutes each); then you type each steel plate here to check it. Last, mr-sitting erases the payload from the SeedHammer: the sitting cannot end before that."
        ));
        let run = SteelRun {
            owed,
            ranges,
            x: 0,
            stage: Stage::Write,
        };
        self.steel_run = Some(run.clone());
        self.steel_go(run, false)
    }

    /// The payloads from `run.x` on; `resume`: the first one goes on at `run.stage`.
    fn steel_go(&mut self, run: SteelRun, resume: bool) -> R<()> {
        let y = run.ranges.len();
        for x0 in run.x..y {
            let payload: Vec<usize> = run.owed[run.ranges[x0].clone()].to_vec();
            let x = x0 + 1;
            let first = resume && x0 == run.x;
            let stage = if first { run.stage } else { Stage::Write };
            if stage == Stage::Erase {
                return self.steel_leave();
            }
            self.steel_stage(x0, stage);
            let (from, skip) = match stage {
                Stage::Read(k) => (k, false),
                Stage::Skip(k) => (k, true),
                _ => (0, false),
            };
            if matches!(stage, Stage::Write) && !self.steel_write_loop(x, y, &payload, &run.owed)? {
                return self.steel_leave();
            }
            self.steel_readback(x0, &payload, from, skip)?;
            if x < y {
                let next: Vec<usize> = run.owed[run.ranges[x].clone()].to_vec();
                let l = self.steel_list(&next);
                self.say(&format!(
                    "payload {x} of {y} is done; payload {} holds {l}.",
                    x + 1
                ));
            }
        }
        self.steel_leave()
    }

    fn steel_stage(&mut self, x: usize, stage: Stage) {
        if let Some(r) = self.steel_run.as_mut() {
            r.x = x;
            r.stage = stage;
        }
    }

    /// The going back to `t` is pending (K7.6): K7.5 from ST-SH-15, then ST-UI-01 and the row.
    fn steel_back(&mut self, t: crate::steps::Id) -> R<()> {
        if self.device == Device::May {
            if let Some(r) = self.steel_run.as_mut() {
                r.stage = Stage::Erase;
            }
            self.steel_erase()?;
            if self.device == Device::None {
                self.say(ST_UI_01);
                self.ask()?;
            }
        }
        // The payload the device held is gone (or left): the next entry starts K7.2 anew with
        // the plates still owed; the row is done when none is.
        self.steel_run = None;
        self.pending_back = None;
        if self
            .steel_set()
            .iter()
            .all(|&i| self.plates[i].steel != Steel::Owed)
        {
            self.answered();
        }
        self.sync_steps();
        self.goto = Some(t);
        Err(Stop)
    }

    /// K7.2 steps 1 to 4 for payload `x` of `y`: `Ok(true)` the payload is
    /// written; `Ok(false)` the holder declined (every plate not done is done as
    /// "no steel copy").
    fn steel_write_loop(
        &mut self,
        x: usize,
        y: usize,
        payload: &[usize],
        owed: &[usize],
    ) -> R<bool> {
        let practice = self.is_practice();
        loop {
            let mut served = true;
            if practice {
                self.emu_start();
                served = self.emu.is_some();
                let open = match &self.emu {
                    Some(s) => format!(
                        "Open http://127.0.0.1:{}/ in a browser on this computer: mr-sitting serves the SeedHammer emulator there until this practice ends. Press Enter when it is open",
                        s.port()
                    ),
                    None => ST_SH_38.to_owned(),
                };
                let none = if !served {
                    ""
                } else if self.device == Device::May {
                    ", or type none to cut no more steel plates (mr-sitting then erases the emulator file)"
                } else if self.wrote_any {
                    ", or type none to cut no more steel plates in this practice"
                } else {
                    ", or type none to cut no steel plate in this practice"
                };
                self.say(&format!(
                    "payload {x} of {y}: practice writes it to a file for the SeedHammer emulator, never to a SeedHammer. {open}{none}"
                ));
            } else {
                // K11: the erase is promised only where `none`, `y` runs it (K7.2 step 1).
                let none = if self.device == Device::May {
                    ", or type none to cut no more steel plates (mr-sitting then erases the SeedHammer)"
                } else if self.wrote_any {
                    ", or type none to cut no more steel plates in this sitting"
                } else {
                    ", or type none to cut no steel plate in this sitting"
                };
                self.say(&format!(
                    "payload {x} of {y}: connect the SeedHammer to this computer in BOOTSEL: unplug every other board from this computer, then hold the SeedHammer's BOOTSEL button while you plug its USB cable into this computer, and let go. Press Enter when it is connected{none}"
                ));
            }
            let a = self.ask()?;
            match fold(&a).as_str() {
                "" if !served => {
                    // K7.8: Enter is refused where nothing is served; the refusal stands above
                    // the prompt (W1T §T9.2's refusal rule).
                    self.steel_screen();
                    self.say(ST_SH_38);
                    continue;
                }
                "" => {}
                "none" => {
                    let rest: Vec<usize> = owed
                        .iter()
                        .copied()
                        .filter(|&i| self.plates[i].steel == Steel::Owed)
                        .collect();
                    let list = self.steel_list(&rest);
                    let q = format!(
                        "cut no more steel plates in this sitting? {list} then keep only their paper copy: you can type their words on the SeedHammer later. (y/n)"
                    );
                    if self.ask_yn(&q)? {
                        for i in rest {
                            self.plates[i].steel = Steel::NoCopy;
                        }
                        return Ok(false);
                    }
                    continue;
                }
                _ => {
                    if served {
                        self.say(ST_SH_04);
                    } else {
                        self.steel_screen();
                        self.say(ST_SH_38);
                    }
                    continue;
                }
            }
            // K7.8: a practice runs no picotool, not even `version`.
            let runner = Runner::current();
            if !practice {
                if let Err(why) = runner.usable() {
                    self.say(&format!(
                        "picotool, the program that writes the SeedHammer, cannot be used: {why}. Install picotool 2.0 or later to write the SeedHammer from this computer"
                    ));
                    continue;
                }
            }
            match self.steel_write(payload) {
                Ok(links) => self.ack_links(&links)?,
                Err((text, links)) => {
                    for l in text.lines() {
                        self.say(l);
                    }
                    self.ack_links(&links)?;
                    continue;
                }
            }
            // K7.2 step 4: from here the device may hold the payload.
            self.device_set(Device::May);
            self.wrote_any = true;
            self.erase_failed = false;
            if practice {
                // K7.2 step 4 in practice: the emulator file holds the plates file's bytes.
                let bytes = self
                    .ram
                    .as_ref()
                    .map(|r| read_nofollow(&r.file_path("plates")))
                    .unwrap_or_else(|| Err(std::io::Error::other("no RAM folder")));
                let put = bytes
                    .map_err(|e| e.to_string())
                    .and_then(|b| self.emu_put(&b));
                match put {
                    Ok(links) => self.ack_links(&links)?,
                    Err(d) => {
                        let path = self.emu_path().display().to_string();
                        self.say(&format!(
                            "warning: the emulator file {path} was not written ({d})"
                        ));
                        continue;
                    }
                }
                self.steel_screen();
                let n = self.pw_form();
                let list = self.steel_list(payload);
                let path = self.emu_path().display().to_string();
                self.say(&format!(
                    "payload {x} of {y} is written to the emulator file {path} and read back the same. In the SeedHammer emulator, load that file with Load sealed region, open Sealed Payload and type the {n} words of the plates password; it then works for about 80 seconds. Cut the plates it offers, in this order: {list}; the emulator draws each plate beside its screen. Type each plate here from that drawing once it is cut."
                ));
                return Ok(true);
            }
            let file = self
                .ram
                .as_ref()
                .map(|r| r.file_path("plates").to_string_lossy().into_owned())
                .unwrap_or_default();
            match runner.load(&file, picotool::SEALED.0) {
                Ok(o) if o.ok() => {}
                Ok(o) => {
                    self.say(&format!(
                        "the SeedHammer was not written ({}): {CHECK_BOARD}",
                        o.exit_and_last()
                    ));
                    continue;
                }
                Err(e) => {
                    self.say(&format!(
                        "the SeedHammer was not written ({e}): {CHECK_BOARD}"
                    ));
                    continue;
                }
            }
            self.steel_screen();
            let n = self.pw_form();
            let list = self.steel_list(payload);
            self.say(&format!(
                "payload {x} of {y} is written to the SeedHammer and read back the same. Now unplug it from this computer, connect it to its power supply, open Sealed Payload and type the {n} words of the plates password; it then works for about 80 seconds. Cut the plates it offers, in this order: {list}. Type each plate here once it is cut."
            ));
            return Ok(true);
        }
    }

    /// K7.3: each plate of the payload typed back from the steel.
    fn steel_readback(
        &mut self,
        x0: usize,
        payload: &[usize],
        from: usize,
        mut ask_skip: bool,
    ) -> R<()> {
        let m = payload.len();
        for (k0, &i) in payload.iter().enumerate().skip(from) {
            'plate: loop {
                let label = self.plate_label(i);
                let flat = if ask_skip {
                    Zeroizing::new("skip".to_owned())
                } else {
                    self.steel_stage(x0, Stage::Read(k0));
                    self.say(&format!(
                        "steel plate {} of {m}, {label}: once the SeedHammer has cut it, type its ms1 string from the steel (spaces and capitals do not matter), then an empty line. If it was not cut, type skip",
                        k0 + 1
                    ));
                    let typed = self.read_block()?;
                    Zeroizing::new(
                        typed
                            .lines()
                            .collect::<Vec<_>>()
                            .join(" ")
                            .trim_matches([' ', '\t'])
                            .to_ascii_lowercase(),
                    )
                };
                if flat.as_str() == "skip" {
                    self.steel_stage(x0, Stage::Skip(k0));
                    ask_skip = false;
                    let q = format!(
                        "leave {label} without a steel copy from this sitting? It keeps only its paper copy; you can type its words on the SeedHammer later. (y/n)"
                    );
                    if self.ask_yn(&q)? {
                        self.plates[i].steel = Steel::NoCopy;
                        break 'plate;
                    }
                    continue 'plate;
                }
                let stripped: Zeroizing<String> =
                    Zeroizing::new(flat.chars().filter(|c| *c != ' ' && *c != '\t').collect());
                let words = flat.split_whitespace().count();
                if !stripped.is_empty()
                    && stripped.bytes().all(|b| b.is_ascii_lowercase())
                    && (words == 12 || words == 24)
                {
                    self.say("those are words: the steel plate holds the ms1 string, not the words; type the ms1 string");
                    continue 'plate;
                }
                match crate::brought::parse(&stripped) {
                    Err(_) => self.say(&format!(
                        "{label} on steel does not match: the ms1 string does not read as a seed: a character is mistyped or mis-cut. Type it again from the steel; if it fails again, cut it again (on the SeedHammer: open the payload again and skip to it), then type it"
                    )),
                    Ok(e) => {
                        let want = &self.made[self.plates[i].key].entropy;
                        if **want == *e {
                            self.say(&format!("{label} on steel is checked: it matches"));
                            self.plates[i].steel = Steel::Checked;
                            break 'plate;
                        }
                        if let Some(j) = self.other_plate(i, &e) {
                            let other = self.plate_label(j);
                            self.say(&format!("this is {other}, not {label}: type {label}"));
                        } else {
                            self.say(&format!(
                                "{label} on steel does not match: a character of the ms1 string is mistyped or mis-cut. Type it again from the steel; if it fails again, cut it again (on the SeedHammer: open the payload again and skip to it), then type it"
                            ));
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// K7.5 when the device may hold the payload, then K7.6's end.
    fn steel_leave(&mut self) -> R<()> {
        if self.device == Device::May {
            if let Some(r) = self.steel_run.as_mut() {
                r.stage = Stage::Erase;
            }
            self.steel_erase()?;
        }
        self.steel_run = None;
        self.steel_end()
    }

    /// K7.5: the erase, until it reads back blank.
    fn steel_erase(&mut self) -> R<()> {
        // One screen for the row's erase: a failed try's text (ST-SH-17) stays above ST-SH-15.
        self.steel_screen();
        let practice = self.is_practice();
        loop {
            let escape = match (practice, self.erase_failed) {
                (false, true) => {
                    ". If it cannot be erased (it is lost or broken, or this keeps failing), type leave the payload on the SeedHammer to go on without erasing it"
                }
                (false, false) => "; the sitting cannot end before this is done",
                (true, true) => {
                    ". If it cannot be erased, type leave the payload on the SeedHammer to go on without erasing it"
                }
                (true, false) => "; the practice cannot end before this is done",
            };
            if practice {
                let path = self.emu_path().display().to_string();
                self.say(&format!(
                    "erase the practice payload: press the SeedHammer emulator's Erase sealed region button, then press Enter here; mr-sitting then erases the emulator file {path}{escape}"
                ));
            } else {
                self.say(&format!(
                    "erase the sealed payload from the SeedHammer now: connect it to this computer in BOOTSEL (unplug every other board, then hold the SeedHammer's BOOTSEL button while you plug its USB cable into this computer, and let go). Press Enter when it is connected{escape}"
                ));
            }
            let a = self.ask()?;
            let norm = fold(&a)
                .split([' ', '\t'])
                .filter(|w| !w.is_empty())
                .collect::<Vec<_>>()
                .join(" ");
            if norm == "leave the payload on the seedhammer" && self.erase_failed {
                // K7.9: the holder goes on without the erase; nothing is run on the device.
                if practice {
                    let path = self.emu_path().display().to_string();
                    self.say(&format!(
                        "the emulator file {path} was not erased and may still hold the practice payload; mr-sitting goes on without erasing it and wipes the file when this practice ends. In a real sitting this step tells you how to keep the SeedHammer and erase it later."
                    ));
                } else {
                    self.say(ST_SH_22);
                }
                self.device_set(Device::Left);
                self.say(ST_UI_01);
                self.ask()?;
                return Ok(());
            }
            if !norm.is_empty() {
                continue;
            }
            if practice {
                self.erase_check_wipe();
                if self.emu_erase()? {
                    return Ok(());
                }
                continue;
            }
            let runner = Runner::current();
            if let Err(why) = runner.usable() {
                self.say(&format!(
                    "picotool, the program that writes the SeedHammer, cannot be used: {why}. Install picotool 2.0 or later to write the SeedHammer from this computer"
                ));
                self.erase_failed = true;
                continue;
            }
            let Some(path) = self.ram.as_ref().map(|r| r.file_path("erase-check")) else {
                continue;
            };
            self.erase_check_wipe();
            let r = picotool::erase_and_check(&runner, &path);
            self.erase_check_wipe();
            match r {
                Erase::Picotool(why) => {
                    self.say(&format!(
                        "the SeedHammer was not erased ({why}): {CHECK_BOARD}"
                    ));
                    self.erase_failed = true;
                }
                Erase::Read(d) => {
                    self.say(&format!(
                        "the SeedHammer was not erased (its region could not be read back: {d}): {CHECK_BOARD}"
                    ));
                    self.erase_failed = true;
                }
                Erase::NotBlank(b) => {
                    self.say(&format!(
                        "the SeedHammer's sealed payload region did not read back blank ({b} of 65536 bytes are not erased): erase it again"
                    ));
                    self.erase_failed = true;
                }
                Erase::Blank => {
                    self.say("the SeedHammer's sealed payload region is erased and reads back blank: no payload of this sitting is left on it");
                    self.device_set(Device::None);
                    return Ok(());
                }
            }
        }
    }

    /// K7.5 in practice: the emulator file is overwritten with `0xFF` and read back; `true`
    /// when it reads back blank (ST-SH-35), else ST-SH-34 and the failed try is noted.
    fn emu_erase(&mut self) -> R<bool> {
        let path = self.emu_path().display().to_string();
        let blank = vec![0xFFu8; picotool::REGION_LEN];
        let r = self.emu_put(&blank);
        let detail = match r {
            Ok(links) => {
                self.ack_links(&links)?;
                self.say(&format!(
                    "the emulator file {path} is erased and reads back blank: no practice payload is left in it"
                ));
                self.device_set(Device::None);
                return Ok(true);
            }
            Err(d) => d,
        };
        self.say(&format!(
            "the emulator file {path} was not erased ({detail})"
        ));
        self.erase_failed = true;
        Ok(false)
    }

    /// The one-file wipe of `erase-check` (ST-LINK-01, ST-HARD-02 as base §3.5).
    fn erase_check_wipe(&mut self) {
        let Some(ram) = &self.ram else {
            return;
        };
        let mut said: Vec<String> = Vec::new();
        let link = ram.wipe_one("erase-check", &mut |t| said.push(t.to_owned()));
        for l in link.into_iter().chain(said) {
            self.say(&l);
        }
    }

    /// K7.6's row end: ST-SH-19, ST-UI-01.
    fn steel_end(&mut self) -> R<()> {
        let set = self.steel_set();
        let checked: Vec<usize> = set
            .iter()
            .copied()
            .filter(|&i| self.plates[i].steel == Steel::Checked)
            .collect();
        let nocopy: Vec<usize> = set
            .iter()
            .copied()
            .filter(|&i| self.plates[i].steel == Steel::NoCopy)
            .collect();
        let mut parts: Vec<String> = Vec::new();
        if !checked.is_empty() {
            parts.push(format!("checked on steel: {}", self.steel_list(&checked)));
        }
        if !nocopy.is_empty() {
            parts.push(format!("no steel copy: {}", self.steel_list(&nocopy)));
        }
        if self.device == Device::Left {
            // K11 ST-SH-19's `<left>`: practice's own form (no SeedHammer is touched, K7.8).
            parts.push(if self.is_practice() {
                ST_SH_19_LEFT_PRACTICE.to_owned()
            } else {
                ST_SH_19_LEFT.to_owned()
            });
        }
        let done = if set.is_empty() {
            "no plate of this sitting goes to the SeedHammer".to_owned()
        } else {
            parts.join("; ")
        };
        self.steel_screen();
        self.say(&format!("steel plates: {done}"));
        self.say(ST_UI_01);
        self.ask()?;
        self.answered();
        Ok(())
    }
}
