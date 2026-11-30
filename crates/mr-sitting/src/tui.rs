//! The TUI (spec §3.7, §9.2; E-SIT-29, E-SIT-33, E-SIT-36, E-SIT-39..41): raw
//! termios, the alternate screen, mouse reports on, one screen at a time
//! redrawn whole, and every exit path restoring the terminal. Built on
//! `libc` and ANSI sequences only.

use crate::net::Ui;
use std::io::Write;
use std::sync::Mutex;
use zeroize::{Zeroize, Zeroizing};

pub mod keys;
mod model;
use keys::Key;
#[allow(unused_imports)]
pub use model::{BodyLine, Fd2Writer, Input, Look, Model, StepRow, frame};

/// ST-UI-01.
const ST_UI_01: &str = "press Enter to go on";
/// ST-UI-03.
const ST_UI_03: &str = "Ctrl-C stops the session and wipes its plates file";
/// ST-T-04.
const ST_T_04: &str = "Up/Down: choose a step  Enter: go to it  Esc: back to this screen";
/// ST-T-07.
const ST_T_07: &str = "that step comes later: finish the ones before it first";
/// ST-T-10.
const ST_Q_01: &str = "quit the sitting? Nothing is kept: mr-sitting wipes every seed it made or read from its memory and deletes the plates file; the seeds it made are never used (a brought seed stays as it was). Destroy any plate or paper copy made in this sitting";
/// ST-T-13.
const ST_T_13: &str = "locked: the hand-back is written for mr-gui. You can go back once the wallet check has a result, passed or failed.";
/// ST-T-08.
const ST_T_08: &str = "s: skip the check  Esc: steps  Ctrl-G: glossary  Ctrl-Q: quit";
/// ST-SH-21 (S3 K11): the going back's erase-first question for row `row`.
fn st_sh_21(row: &str, practice: bool) -> String {
    let (device, how) = if practice {
        (
            "the SeedHammer emulator file",
            "press the emulator's Erase sealed region button when asked",
        )
    } else {
        (
            "the SeedHammer",
            "connect the SeedHammer to this computer in BOOTSEL when asked",
        )
    };
    format!(
        "go back to {row}? First mr-sitting erases this sitting's sealed payload from {device}, which may still hold it: {how}. A plate already cut on steel from a seed you then change must be cut again. Erase it and go back?"
    )
}
const ST_T_09: &str = "y: yes  n or Esc: no";
/// ST-BK-06b's key line (STOP-S32-B, coordinator 2026-11-19: ST-T-09 without its `y` part).
const ST_BK_06B_KEYS: &str = "n or Esc: no";
const ST_T_05: &str = "  PgUp/PgDn: scroll";
const ST_T_10: &str = "Up/Down, PgUp/PgDn: scroll  Esc: close";
/// ST-G-03.
/// What starts the TUI (§3.7).
const ENTER_SEQ: &str = "\x1b[?1049h\x1b[?1000h\x1b[?1006h\x1b[2J";
/// What every exit path writes before restoring termios (§3.7).
const LEAVE_SEQ: &str = "\x1b[2J\x1b[3J\x1b[?1000l\x1b[?1006l\x1b[?1049l";

/// The termios to put back; `Some` while the TUI is up.
static SAVED: Mutex<Option<libc::termios>> = Mutex::new(None);

fn write_err(s: &str) {
    let mut e = std::io::stderr().lock();
    let _ = e.write_all(s.as_bytes());
    let _ = e.flush();
}

/// Leaves the TUI if it is up: the leaving sequence, then termios back.
/// Safe to call twice, from a signal's thread or a panic hook.
pub fn restore_terminal() {
    let saved = SAVED
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .take();
    if let Some(t) = saved {
        write_err(LEAVE_SEQ);
        // SAFETY: fd 0 and a valid termios.
        unsafe {
            libc::tcsetattr(0, libc::TCSAFLUSH, &t);
        }
    }
}

/// What a port hands the TUI.
pub enum Event {
    /// A key.
    Key(Key),
    /// Nothing came within 500 ms (§T3.2's poll), or the size changed.
    Tick,
    /// The end of input.
    Eof,
}

/// Where the TUI reads keys and writes frames: the terminal, or the test
/// driver's injected keys, size and clock.
pub trait Port {
    /// The terminal's columns and rows.
    fn size(&mut self) -> (u16, u16);
    /// One whole frame.
    fn write(&mut self, frame: &Zeroizing<String>);
    /// The next event; blocks.
    fn event(&mut self) -> Event;
    /// The TUI is left: restore the terminal and print the final texts.
    fn leave(&mut self, _finals: Vec<String>) {}
    /// A closing check's run starts (`true`) or ends (`false`); the test
    /// driver's clock needs to know.
    fn in_flight(&mut self, _on: bool) {}
    /// What the run's worker calls to wake [`Port::event`].
    fn waker(&self) -> Box<dyn Fn() + Send> {
        Box::new(|| {})
    }
}

/// The real terminal: fd 0 read through `read(2)` into zeroized buffers
/// (§T2 (e)), frames written through the fd-2 writer (§T2 (d)).
pub struct FdPort {
    /// Bytes read and not yet made keys.
    buf: Zeroizing<Vec<u8>>,
    queue: std::collections::VecDeque<Key>,
    idle: u32,
}

fn poll0(wait_ms: i32) -> Result<bool, ()> {
    loop {
        // fd 0 and the stop pipe (a negative fd is ignored by `poll`): a
        // signal wakes the wait; `event` then sees the stop flag.
        let mut p = [
            libc::pollfd {
                fd: 0,
                events: libc::POLLIN,
                revents: 0,
            },
            libc::pollfd {
                fd: crate::wipe::stop_fd(),
                events: libc::POLLIN,
                revents: 0,
            },
        ];
        // SAFETY: two valid pollfds.
        let r = unsafe { libc::poll(p.as_mut_ptr(), 2, wait_ms) };
        if r >= 0 {
            return Ok(r > 0);
        }
        if std::io::Error::last_os_error().kind() != std::io::ErrorKind::Interrupted {
            return Err(());
        }
    }
}

impl Port for FdPort {
    fn size(&mut self) -> (u16, u16) {
        for fd in [2, 0] {
            // SAFETY: a zeroed winsize is a valid out-value for the ioctl.
            let mut ws: libc::winsize = unsafe { std::mem::zeroed() };
            // SAFETY: fd and a valid pointer.
            if unsafe { libc::ioctl(fd, libc::TIOCGWINSZ, &mut ws) } == 0 && ws.ws_col > 0 {
                return (ws.ws_col, ws.ws_row);
            }
        }
        (80, 24)
    }

    fn write(&mut self, frame: &Zeroizing<String>) {
        Fd2Writer.write_frame(frame);
    }

    fn event(&mut self) -> Event {
        loop {
            // A signal asked the session to stop: end of input, before any
            // queued key.
            if crate::wipe::stop_requested() {
                return Event::Eof;
            }
            if let Some(k) = self.queue.pop_front() {
                return Event::Key(k);
            }
            let (ks, used) = keys::parse(&self.buf, self.idle);
            for b in &mut self.buf[..used] {
                *b = 0;
            }
            self.buf.drain(..used);
            self.queue.extend(ks);
            if !self.queue.is_empty() {
                continue;
            }
            if used == 0 && !self.buf.is_empty() && self.idle >= keys::ESC_MS {
                // An unfinished sequence: dropped.
                self.buf.zeroize();
                self.buf.clear();
            }
            let wait = if self.buf.is_empty() {
                500
            } else {
                keys::ESC_MS.saturating_sub(self.idle).max(1) as i32
            };
            match poll0(wait) {
                Err(()) => return Event::Eof,
                Ok(false) => {
                    if self.buf.is_empty() {
                        return Event::Tick;
                    }
                    self.idle = keys::ESC_MS;
                }
                Ok(true) => {
                    if crate::wipe::stop_requested() {
                        return Event::Eof;
                    }
                    let mut b = Zeroizing::new([0u8; 64]);
                    // SAFETY: reads into a valid buffer of 64 bytes.
                    let n = unsafe { libc::read(0, b.as_mut_ptr().cast(), b.len()) };
                    if n > 0 {
                        self.buf.extend_from_slice(&b[..n as usize]);
                        self.idle = 0;
                    } else if n < 0
                        && std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted
                    {
                        continue;
                    } else {
                        return Event::Eof;
                    }
                }
            }
        }
    }

    fn leave(&mut self, finals: Vec<String>) {
        restore_terminal();
        for t in finals {
            let mut e = std::io::stderr().lock();
            let _ = writeln!(e, "{t}");
        }
    }
}

struct Toggle {
    lines: Vec<String>,
    at: usize,
    shown: bool,
}

/// The TUI. Dropping it leaves the TUI, then prints the final texts.
pub struct Tui<P: Port = FdPort> {
    port: P,
    model: Model,
    size: (u16, u16),
    finals: Vec<String>,
    toggle: Option<Toggle>,
    block_at: Option<usize>,
    /// The step the holder chose in the list (§T6).
    goto: Option<crate::steps::Id>,
    /// The next answer line starts as this (§T7.1).
    prefill: Option<Zeroizing<Vec<u8>>>,
    /// `verify`'s screens end at the input line (E-SIT-38) and keep base
    /// §3.7's layout: no banner, step list or key line (§T3.1).
    verify: bool,
    /// The waiting screen reads ticks (§T10.3): `next_key` returns them.
    tick_ok: bool,
    /// The key line the screen has when no overlay or list changes it.
    base_key: Option<String>,
    /// A closing check's run is in flight (ST-Q-02's `<running>`).
    flight: bool,
    /// The quit overlay is open and stays so across the end of a run (§T8).
    quit_open: bool,
    /// A practice: ST-SH-21's practice fill (K11).
    practice_steel: bool,
}

impl Tui<FdPort> {
    /// Starts the TUI: termios raw (no echo, no canonical input, no `ISIG`),
    /// the alternate screen, mouse reports, a clear.
    pub fn start(verify: bool) -> Tui {
        // SAFETY: a zeroed termios is a valid out-value for tcgetattr.
        let mut t: libc::termios = unsafe { std::mem::zeroed() };
        // SAFETY: fd 0, a valid pointer.
        if unsafe { libc::tcgetattr(0, &mut t) } == 0 {
            *SAVED
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(t);
            let mut raw = t;
            raw.c_lflag &= !(libc::ECHO | libc::ICANON | libc::ISIG | libc::IEXTEN);
            raw.c_iflag &= !(libc::ICRNL | libc::INLCR | libc::IXON);
            raw.c_cc[libc::VMIN] = 1;
            raw.c_cc[libc::VTIME] = 0;
            // SAFETY: fd 0, a valid termios.
            unsafe {
                libc::tcsetattr(0, libc::TCSAFLUSH, &raw);
            }
        }
        // The panic hook leaves the TUI first (§3.7).
        let prev = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            restore_terminal();
            prev(info);
        }));
        write_err(ENTER_SEQ);
        let mut tui = Tui::with_port(
            FdPort {
                buf: Zeroizing::new(Vec::new()),
                queue: std::collections::VecDeque::new(),
                idle: 0,
            },
            verify,
        );
        // The frame's characters and colour follow the environment (§T3.5).
        tui.model.look = Look::from_env();
        tui
    }
}

impl<P: Port> Tui<P> {
    /// A TUI on `port`.
    pub fn with_port(mut port: P, verify: bool) -> Tui<P> {
        let size = port.size();
        Tui {
            port,
            model: Model::default(),
            size,
            finals: Vec::new(),
            toggle: None,
            block_at: None,
            goto: None,
            prefill: None,
            verify,
            tick_ok: false,
            base_key: None,
            flight: false,
            quit_open: false,
            practice_steel: false,
        }
    }

    /// The frame as `verify` and base §3.7 draw it: the body, the input line.
    fn plain(&self) -> Zeroizing<String> {
        let mut s = Zeroizing::new(String::with_capacity(
            usize::from(self.size.0) * usize::from(self.size.1) * 24 + 8192,
        ));
        s.push_str("\x1b[H\x1b[J");
        // One padding column each side, wrapped at spaces (§T3.5 r2 R1); a blank row before the input.
        let width = usize::from(self.size.0).saturating_sub(2).max(10);
        for l in &self.model.body {
            // A line that fits goes straight into the frame, no row copy
            // (§T3.5 D6); a longer one is wrapped into `Zeroizing` rows.
            let bare = model::bare(l);
            if bare.chars().count() <= width {
                s.push(' ');
                s.push_str(bare);
                s.push_str("\r\n");
                continue;
            }
            for r in model::wrap(bare, width, false) {
                s.push(' ');
                s.push_str(&r);
                s.push_str("\r\n");
            }
        }
        if let Some(t) = &self.model.input {
            if self.model.body.last().is_some_and(|l| !l.is_empty()) {
                s.push_str("\r\n");
            }
            s.push(' ');
            if !self.model.hidden {
                s.push_str(&String::from_utf8_lossy(t));
            }
        }
        s
    }

    fn draw(&mut self) {
        if self.quit_open {
            // The open quit overlay is rebuilt at every draw: a run that ended
            // under it shows its result (§T8).
            self.model.overlay = Some(vec![self.quit_text()]);
            "Quit?".clone_into(&mut self.model.overlay_title);
            ST_T_09.clone_into(&mut self.model.overlay_keys);
            self.model.overlay_warn = true;
            let (w, h) = self.size;
            let key = if self.model.overlay_max(w, h) > 0 {
                format!("{ST_T_09}{ST_T_05}")
            } else {
                ST_T_09.to_owned()
            };
            let keep = self.model.key_line.replace(key);
            let f = self.frame_now();
            self.port.write(&f);
            self.model.key_line = keep;
            self.model.overlay = None;
        } else {
            let f = self.frame_now();
            self.port.write(&f);
        }
    }

    fn frame_now(&self) -> Zeroizing<String> {
        if self.verify {
            self.plain()
        } else {
            frame(&self.model, self.size.0, self.size.1)
        }
    }

    /// The quit question's text: ST-Q-01 before the hand-back is written,
    /// ST-Q-02 after (§T8).
    fn quit_text(&self) -> String {
        let Some((hb, check)) = crate::wipe::written_state() else {
            return format!("{ST_Q_01}{}", crate::wipe::replaced_clause());
        };
        let check = match check {
            crate::wipe::Check::NotRun => {
                "The wallet check is not done: run it before any deposit, as mr-gui lists it"
            }
            crate::wipe::Check::Passed => "The wallet check passed",
            crate::wipe::Check::Failed => {
                "The wallet check failed: mr-gui will not take deposits to this wallet"
            }
        };
        let running = if self.flight {
            "; the check now running stops, and no result of it is written"
        } else {
            ""
        };
        format!(
            "quit the sitting? The hand-back {} stays, for mr-gui; mr-sitting wipes your secrets from its memory and deletes the plates file. {check}{running}{}",
            hb.display(),
            crate::wipe::device_q02()
        )
    }

    /// A key while the quit overlay is kept open across a run's end:
    /// `Some(true)` is `y`, `Some(false)` closes it, `None` leaves it open.
    fn open_quit_key(&mut self, k: Key) -> Option<bool> {
        let (w, h) = self.size;
        let page = self.model.overlay_rows(w, h).saturating_sub(1).max(1);
        self.model.overlay = Some(vec![self.quit_text()]);
        let max = self.model.overlay_max(w, h);
        self.model.overlay = None;
        let at = self.model.overlay_scroll;
        match k {
            Key::Byte(b'y') => Some(true),
            Key::Byte(b'n') | Key::Esc | Key::CtrlC | Key::CtrlQ => Some(false),
            Key::Up => {
                self.model.overlay_scroll = at.saturating_sub(1);
                None
            }
            Key::Down => {
                self.model.overlay_scroll = (at + 1).min(max);
                None
            }
            Key::PgUp => {
                self.model.overlay_scroll = at.saturating_sub(page);
                None
            }
            Key::PgDn => {
                self.model.overlay_scroll = (at + page).min(max);
                None
            }
            _ => None,
        }
    }

    /// Reads the keys of an open quit overlay until it closes; `false`: `y`
    /// (stop) or the end of input.
    fn finish_open_quit(&mut self) -> bool {
        while self.quit_open {
            let Some(k) = self.next_key() else {
                return false;
            };
            match self.open_quit_key(k) {
                Some(true) => return false,
                Some(false) => {
                    self.quit_open = false;
                    self.draw();
                }
                None => self.draw(),
            }
        }
        true
    }

    /// The size is read before each redraw (§T3.2): a change redraws, with the
    /// body at its last rows again.
    fn refresh_size(&mut self) {
        let n = self.port.size();
        if n != self.size {
            self.size = n;
            self.model.scroll = 0;
            self.draw();
        }
    }

    /// PgUp, PgDn: the body moves by its height less one row (§T3.3 item 5).
    fn page(&mut self, up: bool) {
        let (w, h) = self.size;
        let step = self.model.body_rows_m(w, h).saturating_sub(1).max(1);
        let max = self.model.max_scroll(w, h);
        self.model.scroll = if up {
            (self.model.scroll + step).min(max)
        } else {
            self.model.scroll.saturating_sub(step)
        };
        self.draw();
    }

    /// The next key: size changes are handled here; below 80 x 24 only Ctrl-Q
    /// and Ctrl-C are read (§T3.2). `None` at the end of input.
    fn next_key(&mut self) -> Option<Key> {
        loop {
            match self.port.event() {
                Event::Eof => return None,
                Event::Tick => {
                    if !self.verify {
                        self.refresh_size();
                    }
                    if self.tick_ok {
                        return Some(Key::Tick);
                    }
                }
                Event::Key(k) => {
                    if self.verify {
                        return Some(k);
                    }
                    self.refresh_size();
                    if Model::too_small(self.size.0, self.size.1)
                        && !matches!(k, Key::CtrlC | Key::CtrlQ)
                    {
                        continue;
                    }
                    return Some(k);
                }
            }
        }
    }

    /// PgUp, PgDn and Ctrl-G are handled here (§T4).
    fn read_key(&mut self) -> Option<Key> {
        if !self.finish_open_quit() {
            return None;
        }
        loop {
            match self.next_key()? {
                Key::PgUp if !self.verify => self.page(true),
                Key::PgDn if !self.verify => self.page(false),
                Key::CtrlG if !self.verify => self.glossary()?,
                Key::CtrlC | Key::CtrlQ if !self.verify => {
                    // ST-Q-01 (§T8): `y` stops, anything else closes it.
                    if self.quit_question()? {
                        return None;
                    }
                }
                k => return Some(k),
            }
        }
    }

    /// The next key a screen reads; `None` at the end of input or when the
    /// holder went to another step. Esc opens the step list (§T4).
    fn key(&mut self) -> Option<Key> {
        loop {
            match self.read_key()? {
                Key::Esc if !self.verify && !self.model.steps.is_empty() => self.steps_focus()?,
                k => return Some(k),
            }
        }
    }

    /// The step list has the focus (§T4, §T5.2, §T6): `Some` when the holder
    /// goes back to the screen; `None` on a goto or the end of input.
    fn steps_focus(&mut self) -> Option<()> {
        let t = std::mem::take(&mut self.tick_ok);
        let out = self.steps_focus_inner();
        self.tick_ok = t;
        out
    }

    fn steps_focus_inner(&mut self) -> Option<()> {
        let n = self.model.steps.len();
        let cur = self.model.steps.iter().rposition(|r| r.cur);
        let mut at = cur.unwrap_or(0);
        self.model.chosen = Some(at);
        self.model.key_line = Some(ST_T_04.to_owned());
        self.draw();
        let mut notice = false;
        let mut t13 = false;
        let out = loop {
            let Some(k) = self.read_key() else {
                break None;
            };
            if t13 {
                // The key after ST-T-13 closes it and is read here (§T5.3).
                t13 = false;
                self.model.overlay = None;
            }
            if notice {
                // The key after ST-T-07 puts ST-T-04 back and is read here.
                notice = false;
                self.model.key_line = Some(ST_T_04.to_owned());
            }
            match k {
                Key::Esc => break Some(()),
                Key::CtrlC => break None,
                Key::Up => at = at.saturating_sub(1),
                Key::Down => at = (at + 1).min(n.saturating_sub(1)),
                Key::Enter if self.model.steps[at].locked => {
                    t13 = true;
                    self.model.overlay = Some(vec![ST_T_13.to_owned()]);
                    self.model.overlay_scroll = 0;
                    "Locked".clone_into(&mut self.model.overlay_title);
                    "any key: close".clone_into(&mut self.model.overlay_keys);
                    self.model.overlay_warn = true;
                }
                Key::Enter => match self.model.steps[at].go {
                    Some(t) => {
                        if cur.is_some_and(|c| self.model.steps[c].id == t) {
                            if self.model.steps[at].drops {
                                // K7.6: Enter on `Steel plates` drops the pending going back.
                                self.goto = Some(t);
                                break None;
                            }
                            break Some(());
                        }
                        if self.model.steps[at].erase {
                            // K7.6: ST-SH-21, an overlay titled `Erase first`.
                            let text = st_sh_21(&self.step_label(at), self.practice_steel);
                            match self.confirm_with(vec![text], true, "Erase first") {
                                None => break None,
                                Some(false) => {
                                    self.model.chosen = Some(at);
                                    self.model.key_line = Some(ST_T_04.to_owned());
                                    self.draw();
                                    continue;
                                }
                                Some(true) => {}
                            }
                        }
                        self.goto = Some(t);
                        break None;
                    }
                    None => {
                        notice = true;
                        self.model.key_line = Some(ST_T_07.to_owned());
                    }
                },
                _ => {}
            }
            self.model.chosen = Some(at);
            self.draw();
        };
        self.model.chosen = None;
        self.model.overlay = None;
        self.model.key_line = self.base_key.clone();
        self.draw();
        out
    }

    /// ST-BK-01's `<row>` form of step row `at`: a sub-step as `<step>, <sub-step>`.
    fn step_label(&self, at: usize) -> String {
        let r = &self.model.steps[at];
        if r.sub {
            if let Some(p) = self.model.steps[..at].iter().rev().find(|p| !p.sub) {
                return format!("{}, {}", p.label, r.label);
            }
        }
        r.label.clone()
    }

    /// The quit question (§T8): ST-Q-01 while no hand-back is written, ST-Q-02
    /// after. Ctrl-C and Ctrl-Q inside it are `n`. `None` at the end of input.
    fn quit_question(&mut self) -> Option<bool> {
        let text = self.quit_text();
        self.confirm_with(vec![text], true, "Quit?")
    }

    fn confirm_with(&mut self, lines: Vec<String>, ctrl_is_no: bool, title: &str) -> Option<bool> {
        let t = std::mem::take(&mut self.tick_ok);
        let out = self.confirm_inner(lines, ctrl_is_no, true, title);
        self.tick_ok = t;
        out
    }

    fn confirm_inner(
        &mut self,
        lines: Vec<String>,
        ctrl_is_no: bool,
        y_ok: bool,
        title: &str,
    ) -> Option<bool> {
        let keep = self.model.key_line.take();
        self.model.overlay = Some(lines);
        self.model.overlay_scroll = 0;
        title.clone_into(&mut self.model.overlay_title);
        self.model.overlay_warn = ctrl_is_no;
        let out = loop {
            // ST-T-09, followed by ST-T-05 when the overlay is taller (§T3.3 item 7).
            let (w, h) = self.size;
            let tall = self.model.overlay_max(w, h) > 0;
            let keys = if y_ok { ST_T_09 } else { ST_BK_06B_KEYS };
            keys.clone_into(&mut self.model.overlay_keys);
            self.model.key_line = Some(if tall {
                format!("{keys}{ST_T_05}")
            } else {
                keys.to_owned()
            });
            self.draw();
            let Some(k) = self.next_key() else {
                break None;
            };
            let page = self.model.overlay_rows(w, h).saturating_sub(1).max(1);
            let max = self.model.overlay_max(w, h);
            let at = self.model.overlay_scroll;
            match k {
                Key::Byte(b'y') if y_ok => break Some(true),
                Key::Byte(b'n') => break Some(false),
                Key::Esc => break Some(false),
                Key::CtrlC | Key::CtrlQ if ctrl_is_no => break Some(false),
                Key::Up => self.model.overlay_scroll = at.saturating_sub(1),
                Key::Down => self.model.overlay_scroll = (at + 1).min(max),
                Key::PgUp => self.model.overlay_scroll = at.saturating_sub(page),
                Key::PgDn => self.model.overlay_scroll = (at + page).min(max),
                _ => {}
            }
        };
        self.model.overlay = None;
        self.model.key_line = keep;
        self.draw();
        out
    }

    /// Ctrl-G: the glossary overlay (§T13.3).
    fn glossary(&mut self) -> Option<()> {
        let t = std::mem::take(&mut self.tick_ok);
        let out = self.glossary_inner();
        self.tick_ok = t;
        out
    }

    fn glossary_inner(&mut self) -> Option<()> {
        let keep = self.model.key_line.replace(ST_T_10.to_owned());
        let body = Zeroizing::new(
            self.model
                .body
                .iter()
                .map(|l| model::bare(l))
                .collect::<Vec<_>>()
                .join("\n"),
        );
        self.model.overlay = Some(crate::glossary::overlay_lines(&body));
        self.model.overlay_scroll = 0;
        "Glossary".clone_into(&mut self.model.overlay_title);
        ST_T_10.clone_into(&mut self.model.overlay_keys);
        self.model.overlay_warn = false;
        self.draw();
        let out = loop {
            let Some(k) = self.next_key() else {
                break None;
            };
            let (w, h) = self.size;
            let page = self.model.overlay_rows(w, h).saturating_sub(1).max(1);
            let max = self.model.overlay_max(w, h);
            let at = self.model.overlay_scroll;
            match k {
                Key::Esc => break Some(()),
                Key::Up => self.model.overlay_scroll = at.saturating_sub(1),
                Key::Down => self.model.overlay_scroll = (at + 1).min(max),
                Key::PgUp => self.model.overlay_scroll = at.saturating_sub(page),
                Key::PgDn => self.model.overlay_scroll = (at + page).min(max),
                _ => {}
            }
            self.draw();
        };
        self.model.overlay = None;
        self.model.key_line = keep;
        self.draw();
        out
    }

    fn push_body(&mut self, line: Zeroizing<String>, hang: bool) {
        self.model.body.push(line);
        self.model.hang.push(hang);
    }

    fn truncate_body(&mut self, at: usize) {
        self.model.body.truncate(at);
        self.model.hang.truncate(at);
    }

    /// A screen starts: cleared, line 1 its name if it has one.
    fn begin(&mut self, name: Option<&str>) {
        self.truncate_body(0);
        self.toggle = None;
        self.block_at = None;
        self.model.input = None;
        self.model.hidden = false;
        self.model.scroll = 0;
        self.model.key_line = None;
        self.base_key = None;
        self.model.heading = name.is_some();
        if let Some(n) = name {
            self.push_body(Zeroizing::new(n.to_owned()), false);
        }
        self.draw();
    }

    /// One blank body row between paragraphs (§T3.5 r2 R1).
    fn para(&mut self, next: &str) {
        // Data rows said one per call (the words grid, the ms1 string's rows, ST-END-05's
        // reversed rows) stay together: no blank between two of them.
        let data = |l: &str| {
            let t = l.trim_start_matches(model::REV);
            let ws: Vec<&str> = t.split_whitespace().collect();
            ws.len() >= 2
                && ws.iter().all(|w| {
                    w.chars().count() <= 12
                        && !w.ends_with(['.', ',', ':', ';', '?', '!', ')'])
                        && !w.starts_with('(')
                })
        };
        let run = (next.starts_with(model::REV)
            && self
                .model
                .body
                .last()
                .is_some_and(|l| l.starts_with(model::REV)))
            || (data(next)
                && self
                    .model
                    .body
                    .last()
                    .is_some_and(|l| !l.is_empty() && data(l)));
        // An empty `say` is its own blank row.
        if !run && !next.is_empty() && self.model.body.last().is_some_and(|l| !l.is_empty()) {
            self.push_body(Zeroizing::new(String::new()), false);
        }
    }

    fn push_lines(&mut self, text: &str) {
        for l in text.split('\n') {
            self.push_body(Zeroizing::new(l.to_owned()), false);
        }
        self.model.scroll = 0;
    }

    /// One answer line. `hold`: ST-UI-01's Enter, kept off the screen.
    fn line(&mut self, hidden: bool, hold: bool) -> Option<Zeroizing<String>> {
        if self.toggle.is_some() {
            // ST-PL-17's words screen: single keys (E-SIT-41).
            loop {
                match self.key()? {
                    Key::Enter => break,
                    Key::Byte(b'b') => {
                        self.flip();
                        self.model.scroll = 0;
                        self.draw();
                    }
                    Key::CtrlC => return None,
                    _ => {}
                }
            }
            self.toggle = None;
            return Some(Zeroizing::new(String::new()));
        }
        self.model.input = Some(self.prefill.take().unwrap_or_default());
        self.model.hidden = hidden;
        self.draw();
        loop {
            match self.key() {
                None | Some(Key::CtrlC) => {
                    self.model.input = None;
                    return None;
                }
                Some(Key::Enter) => break,
                Some(Key::Backspace) => {
                    if let Some(t) = self.model.input.as_mut() {
                        // One character: its continuation bytes, then its first.
                        while t.last().is_some_and(|b| (0x80..0xc0).contains(b)) {
                            t.pop();
                        }
                        t.pop();
                    }
                }
                Some(Key::Byte(b)) => {
                    if let Some(t) = self.model.input.as_mut() {
                        // A full buffer is replaced by a larger `Zeroizing`
                        // one, so its old bytes are wiped, not freed as they were.
                        if t.len() == t.capacity() {
                            let mut bigger =
                                Zeroizing::new(Vec::with_capacity(t.capacity() * 2 + 512));
                            bigger.extend_from_slice(t);
                            *t = bigger;
                        }
                        t.push(b);
                    }
                }
                Some(_) => continue,
            }
            self.model.scroll = 0;
            self.draw();
        }
        let inp = self.model.input.take()?;
        let t = Zeroizing::new(String::from_utf8_lossy(&inp).into_owned());
        self.model.hidden = false;
        if !hold {
            self.push_body(
                if hidden {
                    Zeroizing::new(String::new())
                } else {
                    t.clone()
                },
                false,
            );
        }
        self.model.scroll = 0;
        self.draw();
        Some(t)
    }

    fn flip(&mut self) {
        let Some(t) = self.toggle.as_mut() else {
            return;
        };
        let (at, n, shown) = (t.at, t.lines.len(), t.shown);
        let lines = t.lines.clone();
        t.shown = !shown;
        if shown {
            self.model.body.drain(at..at + n);
            self.model.hang.drain(at..at + n);
        } else {
            for (i, l) in lines.into_iter().enumerate() {
                self.model.body.insert(at + i, Zeroizing::new(l));
                self.model.hang.insert(at + i, true);
            }
        }
    }
}

impl<P: Port> Drop for Tui<P> {
    fn drop(&mut self) {
        let finals = std::mem::take(&mut self.finals);
        self.port.leave(finals);
    }
}

impl<P: Port> Ui for Tui<P> {
    fn say(&mut self, text: &str) {
        if let Some(t) = crate::valve::take_report() {
            self.para(&t);
            self.push_lines(&t);
        }
        self.para(text);
        self.push_lines(text);
        self.draw();
    }

    fn ask(&mut self) -> Option<String> {
        self.line(false, false).map(|z| z.to_string())
    }

    fn ask_z(&mut self) -> Option<Zeroizing<String>> {
        self.line(false, false)
    }

    fn ask_hidden(&mut self) -> Option<Zeroizing<String>> {
        self.line(true, false)
    }

    fn named(&mut self, name: &str, text: &str) {
        self.begin(Some(name));
        if !text.is_empty() {
            self.say(text);
        }
    }

    fn screen(&mut self) {
        self.begin(None);
    }

    fn hold(&mut self) -> Option<()> {
        self.say(ST_UI_01);
        self.line(false, true).map(|_| ())
    }

    fn block(&mut self, on: bool) {
        if on {
            self.block_at = Some(self.model.body.len());
        } else if let Some(at) = self.block_at.take() {
            // The lines of a multi-line answer stay until the input ends.
            self.truncate_body(at);
            self.draw();
        }
    }

    fn set_toggle(&mut self, lines: Vec<String>) {
        let at = self.model.body.len();
        for l in &lines {
            self.push_body(Zeroizing::new(l.clone()), true);
        }
        self.toggle = Some(Toggle {
            lines,
            at,
            shown: true,
        });
        self.model.scroll = 0;
        self.draw();
    }

    fn is_tui(&self) -> bool {
        true
    }

    fn take_goto(&mut self) -> Option<crate::steps::Id> {
        let g = self.goto.take()?;
        self.toggle = None;
        self.block_at = None;
        self.model.input = None;
        self.model.hidden = false;
        self.prefill = None;
        Some(g)
    }

    fn prefill(&mut self, text: &str) {
        self.prefill = Some(Zeroizing::new(text.as_bytes().to_vec()));
    }

    fn practice_steel(&mut self, on: bool) {
        self.practice_steel = on;
    }
    fn footer(&mut self, text: Option<&str>) {
        self.model.footer = text.map(str::to_owned);
        self.draw();
    }

    fn offer_kept(&mut self, what: &str) -> Option<bool> {
        self.say(&format!(
            "kept from before: {what}. Press Enter to keep it, or c to change it"
        ));
        loop {
            match self.key()? {
                Key::Enter => return Some(true),
                Key::Byte(b'c') => return Some(false),
                Key::CtrlC => return None,
                _ => {}
            }
        }
    }

    fn confirm(&mut self, lines: Vec<String>) -> Option<bool> {
        self.confirm_with(lines, false, "Change")
    }

    fn confirm_failed(&mut self, lines: Vec<String>, y_ok: bool) -> Option<bool> {
        let t = std::mem::take(&mut self.tick_ok);
        let out = self.confirm_inner(lines, false, y_ok, "Change");
        self.tick_ok = t;
        out
    }

    fn mark(&mut self) -> usize {
        self.model.body.len()
    }

    fn rewind(&mut self, at: usize) {
        self.truncate_body(at);
        self.model.scroll = 0;
        self.draw();
    }

    fn key_line(&mut self, text: Option<&str>) {
        self.base_key = text.map(str::to_owned);
        self.model.key_line = self.base_key.clone();
        self.draw();
    }

    fn wake(&mut self, found: bool) -> Option<crate::net::Wake> {
        use crate::net::Wake;
        self.tick_ok = true;
        let k = if found { self.read_key() } else { self.key() };
        let out = k.map(|k| match k {
            Key::Enter => Wake::Enter,
            Key::Byte(b's') => Wake::Skip,
            // Every other key is read and dropped; after each key, a poll (§T10.3).
            _ => Wake::Tick,
        });
        self.tick_ok = false;
        out
    }

    fn say_rev(&mut self, text: &str) {
        self.say(&format!("{}{text}", model::REV));
    }

    fn run_wait(
        &mut self,
        rx: &std::sync::mpsc::Receiver<crate::session::RunDone>,
    ) -> Option<crate::session::RunDone> {
        self.port.in_flight(true);
        self.flight = true;
        self.tick_ok = true;
        let out = loop {
            if let Ok(d) = rx.try_recv() {
                // An open quit overlay stays open: the session writes the I9
                // under it and the next key read services it (§T8).
                break Some(d);
            }
            if self.quit_open {
                // `y` stops at once; the run's result is dropped, no I9.
                let Some(k) = self.next_key() else {
                    break None;
                };
                match self.open_quit_key(k) {
                    Some(true) => break None,
                    Some(false) => self.quit_open = false,
                    None => {}
                }
                self.draw();
                continue;
            }
            // Ctrl-Q, Ctrl-C, Ctrl-G, PgUp and PgDn act; Esc, `s`, Enter and
            // every other key are read and dropped (§T10.3).
            let Some(k) = self.next_key() else {
                break None;
            };
            match k {
                Key::CtrlC | Key::CtrlQ if !self.verify => {
                    self.quit_open = true;
                    self.model.overlay_scroll = 0;
                    self.draw();
                }
                Key::PgUp if !self.verify => self.page(true),
                Key::PgDn if !self.verify => self.page(false),
                Key::CtrlG if !self.verify => {
                    if self.glossary().is_none() {
                        break None;
                    }
                }
                _ => {}
            }
        };
        self.flight = false;
        self.tick_ok = false;
        self.port.in_flight(false);
        out
    }

    fn run_waker(&self) -> Box<dyn Fn() + Send> {
        self.port.waker()
    }

    fn say_final(&mut self, text: &str) {
        // A valve report not yet shown is printed first, never lost.
        if let Some(t) = crate::valve::take_report() {
            self.finals.push(t);
        }
        self.finals.push(text.to_owned());
    }

    fn banner(&mut self, text: &str) {
        text.clone_into(&mut self.model.banner);
        self.draw();
    }

    fn steps(&mut self, rows: Vec<StepRow>) {
        self.model.steps = rows;
        self.draw();
    }

    fn dice_live(
        &mut self,
        name: &str,
        intro: &str,
        n: usize,
        status0: &str,
    ) -> Option<Zeroizing<String>> {
        self.begin(if name.is_empty() { None } else { Some(name) });
        self.push_body(Zeroizing::new(intro.to_owned()), false);
        // A practice pre-fill's rolls are counted as if typed (§T12.2 item 2).
        // Sized once (a roll counts at least one bit): it never reallocates.
        let mut rolls: Zeroizing<String> = Zeroizing::new(String::with_capacity(2 * n + 64));
        if let Some(p) = self.prefill.take() {
            rolls.push_str(&String::from_utf8_lossy(&p));
        }
        let mut status = status0.to_owned();
        let width = |c: char| if matches!(c, '5' | '6') { 1 } else { 2 };
        loop {
            let total: usize = rolls.chars().map(width).sum();
            // The last ten rolls are secret: written straight into one
            // `Zeroizing` buffer, with no per-roll or joined copy.
            let mut d02 = Zeroizing::new(String::with_capacity(96));
            let _ = std::fmt::Write::write_fmt(
                &mut *d02,
                format_args!("bits: {} of {n}; last rolls: ", total.min(n)),
            );
            let skip = rolls.chars().count().saturating_sub(10);
            for (i, c) in rolls.chars().skip(skip).enumerate() {
                if i > 0 {
                    d02.push(' ');
                }
                d02.push(c);
            }
            self.truncate_body(2);
            self.push_body(Zeroizing::new(d02.trim_end().to_owned()), false);
            self.push_body(Zeroizing::new(status.clone()), false);
            self.model.scroll = 0;
            self.draw();
            match self.key()? {
                Key::CtrlC => return None,
                Key::Enter => {
                    if total >= n {
                        return Some(rolls);
                    }
                    status = format!("{total} of {n} bits so far: keep rolling");
                }
                Key::Backspace => {
                    if rolls.pop().is_some() {
                        status = String::new();
                    }
                }
                Key::Byte(c @ b'1'..=b'6') => {
                    let c = char::from(c);
                    if total >= n {
                        status = format!("no more rolls count: {n} bits are reached");
                    } else {
                        rolls.push(c);
                        let total = total + width(c);
                        status = if total >= n {
                            format!(
                                "stop: {n} bits reached. Press Enter to go on, or Backspace to take back the last roll"
                            )
                        } else {
                            String::new()
                        };
                    }
                }
                Key::Byte(b' ') => {}
                Key::Byte(_) => {
                    status = "only the digits 1 to 6 count: that key was not counted".to_owned();
                }
                _ => {}
            }
        }
    }
}

/// ST-PL-17's lines (E-SIT-41) for a seed drawn by dice, hand-checkable:
/// the entropy's 256 bits are the letter's 4, for a root the mask's 15, and
/// the rolls' bits; word 24's last 8 bits are the checksum.
pub fn pl17_lines(entropy: &[u8], rolls: &str, letter: char, root: bool) -> Option<Vec<String>> {
    use sha2::{Digest, Sha256};
    if entropy.len() != 32 {
        return None;
    }
    let pre = if root { 19 } else { 4 };
    let mut bits = String::new();
    for b in entropy {
        bits.push_str(&format!("{b:08b}"));
    }
    bits.push_str(&format!("{:08b}", Sha256::digest(entropy)[0]));
    // For each roll bit: its roll's number and whether it is the 2nd bit.
    let mut at: Vec<(usize, bool)> = Vec::new();
    for (i, c) in rolls
        .chars()
        .filter(|c| ('1'..='6').contains(c))
        .enumerate()
    {
        let w = if matches!(c, '5' | '6') { 1 } else { 2 };
        for k in 0..w {
            if at.len() < 256 - pre {
                at.push((i + 1, k == 1));
            }
        }
    }
    if at.len() != 256 - pre {
        return None;
    }
    let mut out = Vec::new();
    for w in 1..=24usize {
        let (s, e) = (11 * (w - 1), 11 * w);
        let mut parts: Vec<String> = Vec::new();
        if s < 4 {
            parts.push(format!("letter {letter}"));
        }
        if root && s < 19 && e > 4 {
            parts.push("the mask".to_owned());
        }
        let (rs, re) = (s.max(pre), e.min(256));
        if rs < re {
            let (first, f2) = at[rs - pre];
            let (last, _) = at[re - 1 - pre];
            parts.push(if f2 {
                format!("rolls {first} (2nd bit)-{last}")
            } else {
                format!("rolls {first}-{last}")
            });
        }
        if e > 256 {
            parts.push("the checksum".to_owned());
        }
        out.push(format!(
            "word {w}: {} from {}",
            &bits[s..e],
            parts.join(" and ")
        ));
    }
    Some(out)
}

#[cfg(test)]
mod plain_frame_tests {
    use super::*;

    struct Null;
    impl Port for Null {
        fn size(&mut self) -> (u16, u16) {
            (80, 24)
        }
        fn write(&mut self, _frame: &Zeroizing<String>) {}
        fn event(&mut self) -> Event {
            Event::Eof
        }
    }

    /// §T3.5 R4: `verify`'s plain frame pads one column left, wraps at spaces to W-2,
    /// puts a blank row before the input line.
    #[test]
    fn ms_w1t_verify_plain_frame() {
        let mut t = Tui::with_port(Null, true);
        let long = "word ".repeat(30);
        t.model.body = vec![
            Zeroizing::new("first line".to_owned()),
            Zeroizing::new(long.trim_end().to_owned()),
        ];
        t.model.input = Some(Zeroizing::new(b"ab".to_vec()));
        let f = t.plain();
        let rows: Vec<&str> = f.trim_start_matches("\x1b[H\x1b[J").split("\r\n").collect();
        assert_eq!(rows[0], " first line");
        assert!(rows.len() >= 5, "{rows:?}");
        for r in &rows[1..rows.len() - 2] {
            assert!(r.starts_with(' ') && r.chars().count() <= 79, "{r:?}");
        }
        assert_eq!(
            rows[rows.len() - 2],
            "",
            "no blank row before the input: {rows:?}"
        );
        assert!(rows[rows.len() - 1].starts_with(" ab"), "{rows:?}");
    }
}

#[cfg(test)]
mod signal_stop_tests {
    use super::*;

    /// SPEC_mr_sitting.md:195-196, SPEC_w1t:496: a SIGTERM wakes the TUI's
    /// blocked event wait with `Eof` (the session's own stop).
    #[test]
    fn ms_sig_term_ends_tui_event() {
        let mut fds = [0i32; 2];
        // SAFETY: a valid two-int out-buffer.
        assert_eq!(unsafe { libc::pipe(fds.as_mut_ptr()) }, 0);
        // SAFETY: fd 0 becomes the pipe's read end; the write end is held.
        assert!(unsafe { libc::dup2(fds[0], 0) } >= 0);
        let mut port = FdPort {
            buf: Zeroizing::new(Vec::new()),
            queue: std::collections::VecDeque::new(),
            idle: 0,
        };
        crate::wipe::install_signals();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            loop {
                if matches!(port.event(), Event::Eof) {
                    let _ = tx.send(());
                    return;
                }
            }
        });
        std::thread::sleep(std::time::Duration::from_millis(100));
        // SAFETY: a signal to this process, whose handlers are installed.
        unsafe { libc::kill(libc::getpid(), libc::SIGTERM) };
        let got = rx.recv_timeout(std::time::Duration::from_secs(2));
        assert!(
            got.is_ok(),
            "the event wait is still blocked 2 s after SIGTERM"
        );
        // SAFETY: the write end is ours and unused.
        unsafe { libc::close(fds[1]) };
    }
}

#[cfg(test)]
mod final_report_tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    struct Keep(Arc<Mutex<Vec<String>>>);
    impl Port for Keep {
        fn size(&mut self) -> (u16, u16) {
            (80, 24)
        }
        fn write(&mut self, _frame: &Zeroizing<String>) {}
        fn event(&mut self) -> Event {
            Event::Eof
        }
        fn leave(&mut self, finals: Vec<String>) {
            *self.0.lock().expect("lock") = finals;
        }
    }

    /// FOLLOWUPS r4-memlock-valve-report-lost: a valve report not yet shown
    /// is not lost when the only text left is a final status line; it is
    /// printed on leaving the TUI, before that line.
    #[test]
    fn ms_hard_valve_report_final_line() {
        let got = Arc::new(Mutex::new(Vec::new()));
        let mut t = Tui::with_port(Keep(Arc::clone(&got)), true);
        crate::valve::fire_for_test(12);
        t.say_final("the stop text");
        drop(t);
        let f = got.lock().expect("lock").clone();
        assert_eq!(f.len(), 2, "{f:?}");
        assert!(f[0].contains("lock its memory in RAM"), "{f:?}");
        assert_eq!(f[1], "the stop text");
    }
}
