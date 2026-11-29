//! What every run does after its arguments (spec §3.3 steps 5 and 6): stick
//! detection and the network test, then the logging-terminal check.

use crate::{logger, net};
use std::path::Path;

/// What steps 5 and 6 found.
pub struct Checked {
    /// Whether any test found a network.
    pub networked: bool,
    /// The re-test rule (§3.4 "When") with the names accepted so far; `None`
    /// on the stick, where no test runs.
    pub retest: Option<net::Retest>,
}

/// Steps 5 and 6 on the host (`/`), in line mode. `Err(Refused)` after
/// ST-NET-06 is to be printed.
pub fn host_checks(network: &str, ui: &mut dyn net::Ui) -> Result<Checked, net::Refused> {
    // §3.3 step 4 (E-SIT-48): after every refusal that reads no secret, before
    // the first step that can; `--help` and usage errors never get here.
    crate::hardening::harden();
    let root = Path::new("/");
    let mut networked = false;
    let mut retest = None;
    if !net::is_stick(root) {
        let names = net::netnames(root);
        if !names.is_empty() {
            networked = true;
            net::fire(network, &names.join(", "), ui)?;
        }
        retest = Some(net::Retest::new(&names));
    }
    logger_check(ui);
    Ok(Checked { networked, retest })
}

/// Step 6: ST-LOG-01 once, then ST-UI-01 (line mode: one line read).
pub fn logger_check(ui: &mut dyn net::Ui) {
    // SAFETY: getppid has no arguments and cannot fail.
    let parent = u32::try_from(unsafe { libc::getppid() }).unwrap_or(0);
    let env = |k: &str| std::env::var(k).ok();
    if let Some(what) = logger::detect(&env, Path::new("/proc"), parent) {
        ui.say(&logger::warning(what));
        ui.say(net::UI_GO_ON);
        let _ = ui.ask();
    }
}

/// How `sit`'s start checks end early.
pub enum Stop {
    /// ST-NET-06.
    Refused,
    /// End of input at an ST-UI-01: the stop of §3.5 (E-SIT-12).
    EndOfInput,
}

/// Steps 5 and 6 for `sit`: end of input at ST-UI-01 is the stop (§3.7).
pub fn host_checks_sit(network: &str, ui: &mut dyn net::Ui) -> Result<Checked, Stop> {
    /// A `Ui` that notes an end of input.
    struct Watch<'a>(&'a mut dyn net::Ui, bool);
    impl net::Ui for Watch<'_> {
        fn say(&mut self, t: &str) {
            self.0.say(t);
        }
        fn ask(&mut self) -> Option<String> {
            let a = self.0.ask();
            if a.is_none() {
                self.1 = true;
            }
            a
        }
    }
    let mut w = Watch(ui, false);
    match host_checks(network, &mut w) {
        Err(net::Refused) => Err(Stop::Refused),
        Ok(_) if w.1 => Err(Stop::EndOfInput),
        Ok(c) => Ok(c),
    }
}
