//! `mr-sitting sit` and `verify`: the start (spec §3.3 steps 2 to 8).

use crate::cli::{SitArgs, VerifyArgs};
use crate::{net, start, wipe};
use mr_codec::sitting::plan::{self, Make, Plan};
use mr_codec::sitting::{FileError, handback};
use std::io::IsTerminal;
use std::path::Path;

/// A refusal that ends the run before any secret: the text and the exit
/// code.
pub struct Refusal(pub String, pub u8);

/// ST-FILE-…: `mr-sitting: <file> <path> line <n>: <reason>`.
fn file_refusal(file: &str, path: &Path, e: &FileError) -> Refusal {
    Refusal(
        format!(
            "mr-sitting: {file} {} line {}: {}",
            path.display(),
            e.line,
            e
        ),
        2,
    )
}

/// Reads and parses I1; the plan and the SHA-256 of its bytes.
fn read_plan(path: &Path) -> Result<(Plan, String), Refusal> {
    use sha2::{Digest, Sha256};
    let bytes = std::fs::read(path).map_err(|e| {
        Refusal(
            format!(
                "mr-sitting: plan {}: cannot read the file: {e}",
                path.display()
            ),
            2,
        )
    })?;
    let p = plan::parse(&bytes).map_err(|e| file_refusal("plan", path, &e))?;
    Ok((p, format!("{:x}", Sha256::digest(&bytes))))
}

/// The start screen: the banner and step list in the TUI, then ST-START-06.
/// `ram`: the RAM folder is usable (the `Plates password` row, §T5.1);
/// `warnings`: the kept ST-HARD-01 lines (§T9.1; empty in line mode, which
/// printed them to stderr).
pub fn start_screen(ui: &mut dyn net::Ui, p: &Plan, ram: bool, warnings: &[String]) {
    start_screen_p(ui, p, ram, warnings, None);
}

/// End of input at the start screen: the stop of §3.5, before the hand-back
/// is written (ST-END-03; marked printed so the 5 s fallback does not print a
/// second end text).
pub(crate) fn end_of_input_stop(ui: &mut dyn net::Ui) -> u8 {
    wipe::mark_end_printed();
    ui.say_final(wipe::ST_END_03);
    1
}

/// [`start_screen`] with ST-PR-08 (practice, §T9.1) before ST-START-06.
pub fn start_screen_p(
    ui: &mut dyn net::Ui,
    p: &Plan,
    ram: bool,
    warnings: &[String],
    st_pr_08: Option<&str>,
) {
    ui.banner(&format!("mr-sitting: plan {} on {}", p.plan_id, p.network));
    if ui.is_tui() {
        let mut steps = crate::steps::Steps::new(p, ram);
        steps.at(crate::steps::Id::Start);
        ui.steps(steps.marks());
    }
    for w in warnings {
        ui.say(w);
        ui.say("");
    }
    if !warnings.is_empty() {
        ui.say(ST_T_12);
        ui.say("");
    }
    if let Some(t) = st_pr_08 {
        ui.say(t);
    }
    ui.say(&format!(
        "plan {} on {}: this sitting makes or reads, in this order:",
        p.plan_id, p.network
    ));
    for n in start_names(p) {
        ui.say(&n);
    }
    if let Some(t) = start_12(p) {
        ui.say("");
        ui.say(&t);
    }
    // K7.1: a sitting's Start screen warns when the steel rows are listed and
    // picotool cannot be used (never in a practice, which runs no picotool).
    if st_pr_08.is_none() && ram && crate::steps::has_plate_row(p) {
        if let Err(why) = crate::picotool::Runner::current().usable() {
            ui.say(&format!(
                "warning: picotool, the program that writes the SeedHammer, cannot be used: {why}. The steel plates step after the wallet check needs it: install picotool 2.0 or later before then, or make the steel plates by typing their words on the SeedHammer"
            ));
            ui.say("");
        }
    }
    ui.say(net::UI_GO_ON);
}

/// ST-T-12 (§T9.1).
const ST_T_12: &str = "read the warning above before any seed is made: for real funds, quit now (Ctrl-Q) and run mr-sitting from the mr-sitting-stick on an offline computer";

/// ST-START-12 (§T9.1), iff the plan has a `record-seed` block.
fn start_12(p: &Plan) -> Option<String> {
    let mut seats: Vec<(u32, &str, &str)> = p
        .records
        .iter()
        .flat_map(|r| {
            r.seats
                .iter()
                .map(|s| (s.seat, r.person.as_str(), r.role.as_str()))
        })
        .collect();
    if seats.is_empty() {
        return None;
    }
    seats.sort_by_key(|s| s.0);
    let list: Vec<String> = seats
        .iter()
        .map(|(j, n, r)| format!("seat @{j} ({n}, {r})"))
        .collect();
    Some(format!(
        "not seen here: {}. Each is filled from a key record typed in mr-gui, so its seed never comes to this sitting: no plate is made for it here, and the wallet check cannot prove it. Filling a seat from a key record is less well tested and is not recommended. Its holder backs up its words and passphrase, checks the fingerprint on their Coldcard and registers the wallet there with Skip Checks off before any deposit, as mr-gui listed when the record was typed. To make one of these seeds here instead, quit now (Ctrl-C) and choose another way to make it in mr-gui.",
        list.join(", ")
    ))
}

/// The ST-NAME lines of ST-START-06, in §8.1 order: brought keys first.
pub fn start_names(p: &Plan) -> Vec<String> {
    let mut v = Vec::new();
    for k in p.keys.iter().filter(|k| k.make == Make::Existing) {
        v.push(format!("Brought seed ({}, {})", k.person, k.role));
    }
    for r in &p.roots {
        v.push(format!("Root {} ({}, {})", r.number, r.person, r.role));
    }
    for k in &p.keys {
        let l = k.letter.map(String::from).unwrap_or_default();
        match k.make {
            Make::Existing => {}
            Make::Draws => v.push(format!("Seed {l} ({}, {})", k.person, k.role)),
            Make::GrownRoot(n) => v.push(format!(
                "Seed {l} ({}, {}), grown from root {n}",
                k.person, k.role
            )),
        }
    }
    if let Some(h) = &p.hot {
        match &h.parent {
            plan::HotParent::Letter { letter, .. } => {
                v.push(format!(
                    "Phone wallet seed ({}), from seed {letter}",
                    h.holder
                ));
            }
            plan::HotParent::Brought { person, role } => {
                // E-SIT-6: the parent's letter is read later.
                v.push(format!(
                    "Phone wallet seed ({}), from brought seed ({person}, {role})",
                    h.holder
                ));
            }
        }
    }
    v
}

fn say(text: &str) {
    use std::io::Write;
    let _ = writeln!(std::io::stderr(), "{text}");
}

/// `practice [<case>] [--dir <folder>]` (§T12.1); the exit code.
pub fn practice(a: &crate::cli::PracticeArgs) -> u8 {
    use std::io::Write as _;
    let Some(name) = &a.case else {
        let _ = write!(std::io::stdout(), "{}", crate::practice::list_text());
        return 0;
    };
    let (run, folder) = match crate::practice::start(name, a.dir.as_deref()) {
        Ok(r) => r,
        Err(Refusal(text, code)) => {
            say(&text);
            return code;
        }
    };
    let args = SitArgs {
        plan: folder.join(run.file_name("plan")),
        hand_back: folder.join(run.file_name("handback")),
        closing_in: Some(folder.join(run.file_name("closing-in"))),
        closing_out: Some(folder.join(run.file_name("closing-out"))),
    };
    match sit_start(&args, Some(&run)) {
        Ok(code) => code,
        Err(Refusal(text, code)) => {
            say(&text);
            code
        }
    }
}

/// Runs `sit` as far as the start screen; the exit code.
pub fn sit(a: &SitArgs) -> u8 {
    match sit_start(a, None) {
        Ok(code) => code,
        Err(Refusal(text, code)) => {
            say(&text);
            code
        }
    }
}

fn sit_start(a: &SitArgs, pr: Option<&crate::practice::Run>) -> Result<u8, Refusal> {
    // Step 3: the lock (only with a usable RAM folder).
    wipe::install_signals();
    // E-SIT-45: ST-LINK-01 for each link or file removed at step 3.
    let mut found: Vec<String> = Vec::new();
    let lock = match wipe::runtime_dir() {
        Some(dir) => {
            let lock_path = dir.join("refugium-sitting.lock");
            match wipe::remove_link(&lock_path) {
                Ok(Some(w)) => found.push(w),
                Ok(None) => {}
                Err(e) => {
                    return Err(Refusal(
                        format!(
                            "mr-sitting: the session lock {} cannot be taken: {e}",
                            lock_path.display()
                        ),
                        2,
                    ));
                }
            }
            match wipe::Lock::take(&dir) {
                Ok(l) => {
                    wipe::register_lock(Some(l.path().to_owned()));
                    // The stale wipe (§3.5), with the lock held, before any
                    // input file is read.
                    let stale = dir.join(wipe::Ram::NAME);
                    match wipe::wipe_stale(&stale, &mut say) {
                        wipe::Stale::None => {}
                        wipe::Stale::Folder => say(
                            "a session that did not finish left its plates file: it is now wiped (overwritten, then deleted); that session cannot be resumed: its plan is run again with new draws",
                        ),
                        wipe::Stale::Removed(w) => found.push(w),
                    }
                    Some(l)
                }
                Err(wipe::LockError::Held) => {
                    return Err(Refusal(
                        "mr-sitting: another mr-sitting session is running on this computer: finish or stop it first".into(),
                        2,
                    ));
                }
                Err(wipe::LockError::Io(e)) => {
                    return Err(Refusal(
                        format!(
                            "mr-sitting: the session lock {} cannot be taken: {e}",
                            lock_path.display()
                        ),
                        2,
                    ));
                }
            }
        }
        None => None,
    };
    // E-SIT-45: the texts, then ST-UI-01 and one line in either mode; the
    // end of input there is the stop (§3.7), before any input file is read.
    let acked = found.is_empty() || {
        for w in &found {
            say(w);
        }
        say(net::UI_GO_ON);
        net::ask_line().is_some()
    };
    let result = if acked {
        sit_after_lock(a, pr)
    } else {
        Err(Refusal(wipe::ST_END_03.into(), 1))
    };
    wipe::register_lock(None);
    if let Some(l) = lock {
        l.unlink();
    }
    result
}

fn sit_after_lock(a: &SitArgs, pr: Option<&crate::practice::Run>) -> Result<u8, Refusal> {
    // Step 4: the plan, then the refusals about the paths.
    let (p, plan_sha256) = read_plan(&a.plan)?;
    if let Some(n) = p.key_a_line {
        // §4.3 item 4: ST-PLAN-W1, then go on.
        say(&format!(
            "warning: plan {} line {n}: key A: letter A is a root's by convention; this seed's plate is titled SEED A, a root's KEEP; DO NOT LOAD",
            a.plan.display()
        ));
    }
    // §T10.3: both closing paths are optional for every plan; the defaults
    // are the hand-back's path with its last component replaced.
    let closing_in = a.closing_in.clone().unwrap_or_else(|| {
        a.hand_back
            .with_file_name(format!("refugium-closing-in-{}.txt", p.plan_id))
    });
    let closing_out = a.closing_out.clone().unwrap_or_else(|| {
        a.hand_back
            .with_file_name(format!("refugium-closing-out-{}.txt", p.plan_id))
    });
    if std::fs::symlink_metadata(&a.hand_back).is_ok() {
        return Err(Refusal(
            format!(
                "mr-sitting: the hand-back {} already exists: mr-sitting never overwrites one; give a new path",
                a.hand_back.display()
            ),
            2,
        ));
    }
    let dir = match a.hand_back.parent() {
        Some(d) if !d.as_os_str().is_empty() => d,
        _ => Path::new("."),
    };
    if !dir.is_dir() {
        return Err(Refusal(
            format!(
                "mr-sitting: the hand-back's folder {} does not exist",
                dir.display()
            ),
            2,
        ));
    }
    if std::fs::symlink_metadata(&closing_out).is_ok() {
        let out = &closing_out;
        return Err(Refusal(
            format!(
                "mr-sitting: {} already exists: give a new --closing-out path",
                out.display()
            ),
            2,
        ));
    }
    // Steps 5 and 6: the network test, the logging terminal.
    let mut ui = net::LineUi;
    // §3.7 and §T9.1: the TUI when stdin and stderr are both terminals, else
    // line mode; decided before step 4 so the TUI keeps ST-HARD-01.
    let tui_mode = std::io::stdin().is_terminal() && std::io::stderr().is_terminal();
    if tui_mode {
        crate::hardening::keep_for_tui();
    }
    let checked = match start::host_checks_sit(&p.network, &mut ui) {
        Ok(c) => c,
        Err(start::Stop::Refused) => return Err(Refusal(net::NET_STOPPED.into(), 1)),
        Err(start::Stop::EndOfInput) => return Err(Refusal(wipe::ST_END_03.into(), 1)),
    };
    // Step 7 (§3.7): `tui_mode` was decided before step 4.
    if !tui_mode && std::io::stdin().is_terminal() {
        say(mr_codec::error::HISTORY_OFF_LINE);
    }
    // Step 8: the RAM folder (ST-RAM-01 when there is none), the start
    // screen.
    let runtime = wipe::runtime_dir();
    let go = |ui: &mut dyn net::Ui| -> u8 {
        let mut pui;
        let ui: &mut dyn net::Ui = match pr {
            Some(r) => {
                pui = crate::practice_ui::PracticeUi::new(ui, r);
                if net::Ui::is_tui(&pui) {
                    let f = crate::practice_ui::fill(r, &crate::practice_ui::Hint::Start);
                    net::Ui::fill(&mut pui, f);
                }
                &mut pui
            }
            None => ui,
        };
        if runtime.is_none() {
            let why = match std::env::var_os("XDG_RUNTIME_DIR") {
                None => "is not set",
                // SAFETY: `geteuid` has no preconditions.
                Some(x) if wipe::foreign_folder(Path::new(&x), unsafe { libc::geteuid() }) => {
                    "holds refugium-sitting, a folder of another user"
                }
                Some(_) => "is not on tmpfs or ramfs",
            };
            ui.say(&format!(
                "warning: no RAM-only folder was found (XDG_RUNTIME_DIR {why}): no plates file is written; engrave or write each plate from the screen"
            ));
        }
        let warnings = if tui_mode {
            crate::hardening::kept()
        } else {
            Vec::new()
        };
        let pr08 = pr.map(crate::practice::Run::st_pr_08);
        start_screen_p(ui, &p, runtime.is_some(), &warnings, pr08.as_deref());
        if ui.ask().is_none() {
            return end_of_input_stop(ui);
        }
        let inp = crate::session::Inputs {
            plan: &p,
            plan_sha256,
            hand_back: &a.hand_back,
            networked: checked.networked,
            retest: checked.retest,
            network: p.network.clone(),
            runtime: runtime.clone(),
            closing_in: Some(closing_in.as_path()),
            closing_out: Some(closing_out.as_path()),
            rng: if pr.is_some() {
                crate::practice::rng
            } else {
                crate::session::os_rng
            },
            start_warnings: &warnings,
            locked: !warnings
                .iter()
                .any(|w| w.contains("lock its memory in RAM")),
            swaps: Path::new("/proc/swaps"),
            rename: &crate::session::os_rename,
            #[cfg(test)]
            hold: None,
        };
        crate::session::run(inp, ui)
    };
    if tui_mode {
        let mut tui = crate::tui::Tui::start(false);
        net::Ui::screen(&mut tui);
        let code = go(&mut tui);
        // Dropping the TUI leaves it, then prints the final texts.
        drop(tui);
        return Ok(code);
    }
    Ok(go(&mut ui))
}

/// `verify`'s start: I1, then I2, the pairing (§12.1), the selector, the
/// network test and the logger check, then the plate (§12).
pub fn verify(a: &VerifyArgs) -> u8 {
    use crate::verify::Selector;
    let run = || -> Result<u8, Refusal> {
        let (p, sha) = read_plan(&a.plan)?;
        let bytes = std::fs::read(&a.hand_back).map_err(|e| {
            Refusal(
                format!(
                    "mr-sitting: hand-back {}: cannot read the file: {e}",
                    a.hand_back.display()
                ),
                2,
            )
        })?;
        let h = handback::parse(&bytes).map_err(|e| file_refusal("hand-back", &a.hand_back, &e))?;
        // ST-HB-02: the first of plan-id, plan-sha256, network that differs.
        let differs = if h.plan_id != p.plan_id {
            Some("plan-id")
        } else if h.plan_sha256 != sha {
            Some("plan-sha256")
        } else if h.network != p.network {
            Some("network")
        } else {
            None
        };
        if let Some(what) = differs {
            return Err(Refusal(
                format!(
                    "mr-sitting: the hand-back {} is not this plan's: its {what} differs",
                    a.hand_back.display()
                ),
                2,
            ));
        }
        let sel = match (&a.key, a.root, a.hot) {
            (Some(k), _, _) => k.chars().next().map(Selector::Key),
            (_, Some(n), _) => Some(Selector::Root(n)),
            (_, _, true) => Some(Selector::Hot),
            _ => None,
        };
        crate::verify::check_selector(&h, sel).map_err(|s| Refusal(s.0, s.1))?;
        // Steps 5 and 6: the network test, the logging terminal.
        let mut ui = net::LineUi;
        if start::host_checks(&p.network, &mut ui).is_err() {
            return Err(Refusal(net::NET_STOPPED.into(), 1));
        }
        // Step 7: the mode (§3.7, E-SIT-38): the TUI's results and refusals
        // print after it is left.
        let finish = |r: Result<(u8, String), crate::verify::Stop>| match r {
            Ok((code, out)) => {
                print!("{out}");
                Ok(code)
            }
            Err(s) => Err(Refusal(s.0, s.1)),
        };
        if std::io::stdin().is_terminal() && std::io::stderr().is_terminal() {
            let mut tui = crate::tui::Tui::start(true);
            net::Ui::screen(&mut tui);
            let r = crate::verify::run(&p, &h, sel, &mut tui);
            drop(tui);
            return finish(r);
        }
        if std::io::stdin().is_terminal() {
            say(mr_codec::error::HISTORY_OFF_LINE);
        }
        finish(crate::verify::run(&p, &h, sel, &mut ui))
    };
    match run() {
        Ok(c) => c,
        Err(Refusal(text, code)) => {
            say(&text);
            code
        }
    }
}
