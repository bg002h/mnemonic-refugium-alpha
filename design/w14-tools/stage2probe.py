# W-14 stage 2 spec: the measurement behind spec §11's and TRACE's lists of
# the tests stage 2 changes. It patches a checkout of `dd7cf5c7` (origin/master
# when the stage 2 spec was written) with one of its probes; the whole suite
# run on the patched copy names every test that pins what the probe marks. A
# probe changes printed text only (a marker), never a computed value, except
# `d` (a constant), `c2` and `c3` (an exit).
#
# Usage, from the root of a scratch clone at dd7cf5c7 (never under /tmp):
#   python3 -I <this repo>/design/w14-tools/stage2probe.py d    # the default Δ 65,536 -> 52,560
#   python3 -I <this repo>/design/w14-tools/stage2probe.py b    # every date from a height, and Δ's duration, marked "~band"
#   python3 -I <this repo>/design/w14-tools/stage2probe.py k    # the kit-notes line "W14S2 refuges block" and stdout line "W14S2 tables"
#   python3 -I <this repo>/design/w14-tools/stage2probe.py t    # each changed text suffixed " ~S2"
#   python3 -I <this repo>/design/w14-tools/stage2probe.py t2   # only the texts stage 2 changes, each suffixed " ~S2" (a subset of t's sites; RoleLettersMandatory for creator only)
#   python3 -I <this repo>/design/w14-tools/stage2probe.py c    # "warning: W14S2 creator-free refuge <k>"
#   python3 -I <this repo>/design/w14-tools/stage2probe.py c2   # the same, refused (exit 1) for a shape no root made either
#   python3 -I <this repo>/design/w14-tools/stage2probe.py c3   # the full W-LOUD rule, refused (exit 1): no slot-0 path of the creator's seats plus root-made non-hot seats
#   python3 -I <this repo>/design/w14-tools/stage2probe.py b2   # each of the 20 sites of spec §11.2 *The date band, site by site* in its new form, the band "estimated between E~ and ~L" (fold r1)
#   python3 -I <this repo>/design/w14-tools/stage2probe.py p    # TEMPLATE_PRESETS gains the four gift presets; PRESET_PRIVACY takes §7's printed text (fold r1)
#   python3 -I <this repo>/design/w14-tools/stage2probe.py base # no change (the control)
#   CARGO_TARGET_DIR=<off /tmp> cargo nextest run --locked --workspace --no-fail-fast > run.log 2>&1
#   grep -E '^\s+FAIL \[' run.log | sed -E 's/.*\) //; s/^mr-[a-z]*::[a-z_]* //' | sort -u
# Measured counts: see design/agent-reports/w14-stage2-probe.md (d, b, k, t,
# t2, c, c2, c3) and design/agent-reports/w14-stage2-spec-fold-r1.md (P1: base,
# d, b2, k, t2, c2, c3, p, each run with `--run-ignored all`).
#
# The old `b` cannot see a test that builds its expected text with
# `tip::height_date` (it marks `height_date` itself, so both sides change) or
# one that matches the "(≈ 20" prefix (its "~band" suffix leaves the prefix
# whole); `b2` changes each site, never `tip::height_date` or
# `tip::height_when`, and drops the "≈" where the site does.
#
# What it does not cover: a marker probe sees only a test that pins the marked
# text or value. (1) Probe d changes the constants and the texts that print
# them; the vector generators' own 65,536 inputs (corpus_m5, corpus_m6,
# corpus_m10a) are left alone, as are `older(65535)` (heir 1's lock, not Δ) and
# any doc comment. (2) Probe b marks dates (height_date, axis_date, the
# earliest-deadline date, the sweep date in kits.rs) and Δ's two lines; it does
# not mark a duration other than Δ's (`days_text` of a block count, `wait_text`,
# `years_text`, a lead), a time-lock date or the tip's own date. (3) Probe k
# marks where the lines go in `kit_notes` and `role_table` only; it builds no
# refuge block and no table: a test that changes only once the real blocks exist
# is not in its list. (4) Probe t marks the quoted texts where the code prints
# them (clap help, error text, kit notes, closing checklist); a text whose
# frozen code form is not one of those is not marked (`mr-cli/tests/
# synopses.txt` is test data and untouched). (5) Probes c and c2 build the
# warning/refusal condition by the brief's rule from the roles, letters and
# root masks in scope at the kit build; they do not model the stage's other
# refusals or the text of the real warning. A test failing for a probe's own
# artefact would be listed too; each failure was read against its probe.
import re, sys


def sub(path, old, new, count=1):
    s = open(path, encoding='utf-8').read()
    n = s.count(old)
    if n != count:
        sys.exit('%s: %r found %d times, want %d' % (path, old[:60], n, count))
    open(path, 'w', encoding='utf-8').write(s.replace(old, new))


CODEC = 'crates/mr-codec/src/'
CLI = 'crates/mr-cli/src/'


def probe_base():
    pass


def probe_d():
    # The constants.
    sub(CODEC + 'guard.rs', 'pub const SUGGESTED_DELTA_BLOCKS: u32 = 65_536;', 'pub const SUGGESTED_DELTA_BLOCKS: u32 = 52_560;')
    sub(CODEC + 'guard.rs', 'pub const SUGGESTED_DELTA_SECONDS: u32 = 39_321_600;', 'pub const SUGGESTED_DELTA_SECONDS: u32 = 31_536_000;')
    # The suggestion text.
    sub(CODEC + 'app/create/policy.rs', '"the suggested delta is 65,536 blocks (or 39,321,600 s)"',
        '"the suggested delta is 52,560 blocks (or 31,536,000 s)"')
    # The `--delta-blocks` help (create, request; `upgrade`'s help has no default).
    sub(CLI + 'create.rs', "(a preset's default: 65,536)", "(a preset's default: 52,560)")
    sub(CODEC + 'app/request.rs', "(a preset's default: 65,536)", "(a preset's default: 52,560)")
    # The privacy note.
    sub(CODEC + 'app/create.rs', 'plus a multiple of 65,536 (and heir 1', 'plus a multiple of 52,560 (and heir 1')
    # Every preset writes its default Δ through SUGGESTED_DELTA_BLOCKS
    # (app/create.rs `delta_height: db.or(preset.map(..))`, app/create/chainrun.rs),
    # so the constant above is the whole change.


def probe_b():
    M = '~band'
    # tip.rs height_date: every caller (describe, current, handout, kits, upgrade,
    # guard, tip::height_when) takes its height date from here.
    sub(CODEC + 'tip.rs',
        '    format_date_i128(height_time_i128(i128::from(height), tip))\n}',
        '    format!("{}~band", format_date_i128(height_time_i128(i128::from(height), tip)))\n}')
    # guard.rs axis_date: the Height branch (callers: axis_value, deposit and
    # window dates, the handout's lines).
    sub(CODEC + 'guard.rs',
        '        Axis::Height => tip::format_date_i128(tip::height_time_i128(v, tip)),',
        '        Axis::Height => format!("{}~band", tip::format_date_i128(tip::height_time_i128(v, tip))),')
    # guard.rs earliest_deadline_date: the date is marked when the earliest
    # deadline is a height.
    sub(CODEC + 'guard.rs',
        '''                AbsKind::Height => tip::height_time_i128(i128::from(d), tip),
                AbsKind::Time => i128::from(d),
            })
        })
        .min()
        .map(tip::format_date_i128)''',
        '''                AbsKind::Height => (tip::height_time_i128(i128::from(d), tip), true),
                AbsKind::Time => (i128::from(d), false),
            })
        })
        .min()
        .map(|(t, h)| format!("{}{}", tip::format_date_i128(t), if h { "~band" } else { "" }))''')
    # guard.rs delta_duration: the height figure.
    sub(CODEC + 'guard.rs',
        '''    let days = |seconds: i128| {
        let tenths = round_div(seconds, 8_640);
        format!("{}.{}", tip::fmt_int(tenths / 10), tenths % 10)
    };
    let h = axis.delta_height.map(|d| days(i128::from(d) * 540));''',
        '''    let days = |seconds: i128| {
        let tenths = round_div(seconds, 8_640);
        format!("{}.{}", tip::fmt_int(tenths / 10), tenths % 10)
    };
    let h = axis.delta_height.map(|d| format!("{}~band", days(i128::from(d) * 540)));''')
    # kits.rs sweep_00-like line in kit_notes: "at slot 0 from <date> ...", marked
    # when the winning absolute deadline came from a height.
    sub(CODEC + 'kits.rs',
        '''    let mut abs: Option<i128> = None;
    for l in &p.locks {
        let v = i128::from(l.value);
        match l.kind {''',
        '''    let mut abs: Option<i128> = None;
    let mut abs_h: Option<i128> = None;
    for l in &p.locks {
        let v = i128::from(l.value);
        match l.kind {''')
    sub(CODEC + 'kits.rs',
        '''                let a = crate::tip::height_time_i128(v, tip);
                abs = Some(abs.map_or(a, |x| x.max(a)));''',
        '''                let a = crate::tip::height_time_i128(v, tip);
                abs = Some(abs.map_or(a, |x| x.max(a)));
                abs_h = Some(abs_h.map_or(a, |x| x.max(a)));''')
    sub(CODEC + 'kits.rs',
        '''            format!(
                "at slot 0 from {} {tip_text}{paren}",
                crate::tip::format_date_i128(a)
            )''',
        '''            format!(
                "at slot 0 from {}{} {tip_text}{paren}",
                crate::tip::format_date_i128(a),
                if abs_h == Some(a) { "~band" } else { "" }
            )''')
    # app/create.rs: the preset's Δ line.
    sub(CODEC + 'app/create.rs', 'at 9 minutes per block, from the preset",', 'at 9 minutes per block, from the preset~band",')


def probe_k():
    sub(CODEC + 'kits.rs',
        '''    if let Some(c) = roles.iter().find(|x| x.role == Role::Creator) {
        if r.role == Role::Creator && card.newer_card_notes {
            notes.push(crate::lost_text::AT72.to_owned());''',
        '''    // W-14 stage 2 probe k: the refuges block, right before the first of
    // AT72, AT52 and AT73 that prints, else at the end of the notes (both are
    // this place: AT73 prints exactly when a creator role exists).
    notes.push("W14S2 refuges block".to_owned());
    if let Some(c) = roles.iter().find(|x| x.role == Role::Creator) {
        if r.role == Role::Creator && card.newer_card_notes {
            notes.push(crate::lost_text::AT72.to_owned());''')
    # `create`'s and `upgrade`'s stdout: after the last row of the role table
    # (before the stored `--keys` line that closes it).
    sub(CODEC + 'app/create.rs',
        '    let keys: Vec<String> = seats\n        .iter()\n        .enumerate()\n        .map(|(i, s)| {\n            let origin = plates::show_path(&s.path);',
        '    out.push("W14S2 tables".to_owned());\n    let keys: Vec<String> = seats\n        .iter()\n        .enumerate()\n        .map(|(i, s)| {\n            let origin = plates::show_path(&s.path);')


def probe_t():
    S = ' ~S2'
    # unknown role (two forms)
    sub(CODEC + 'kits.rs', '"unknown role `{other}` (creator, heir, cosigner or helper)"', '"unknown role `{other}` (creator, heir, cosigner or helper) ~S2"')
    sub(CODEC + 'app/create.rs', '"unknown role (creator, heir, cosigner or helper)".into()', '"unknown role (creator, heir, cosigner or helper) ~S2".into()')
    # the helper trailing-colon reason (both files)
    for f in ('kits.rs', 'app/create.rs'):
        sub(CODEC + f, '(a helper lists none: write `{name}=helper`)', '(a helper lists none: write `{name}=helper`) ~S2')
    # RoleLettersMandatory
    sub(CODEC + 'error.rs', 'lists no seed: its letters are mandatory (`{name}={role}:LETTERS`)"', 'lists no seed: its letters are mandatory (`{name}={role}:LETTERS`) ~S2"')
    # NoCreator
    sub(CODEC + 'error.rs', '"no role is the creator: add `--role NAME=creator:LETTERS`"', '"no role is the creator: add `--role NAME=creator:LETTERS` ~S2"')
    # the no-role refusal
    sub(CODEC + 'app/create.rs', 'needs a --role per participant: NAME=creator|heir|cosigner:SEEDS or NAME=helper"', 'needs a --role per participant: NAME=creator|heir|cosigner:SEEDS or NAME=helper ~S2"')
    # two --role values for one name
    sub(CODEC + 'kits.rs', '"two `--role` values for {}: one per participant"', '"two `--role` values for {}: one per participant ~S2"')
    # the --role help (create, upgrade, request)
    sub(CLI + 'create.rs', '    /// `<name>=helper`; one per participant.\n', '    /// `<name>=helper`; one per participant. ~S2\n')
    sub(CODEC + 'app/request.rs', '    /// `<name>=helper`; one per participant.\n', '    /// `<name>=helper`; one per participant. ~S2\n')
    sub(CLI + 'upgrade.rs', '    /// `<letter>#<fingerprint>`).\n    #[arg(long, value_name = "name=role:seeds")]', '    /// `<letter>#<fingerprint>`). ~S2\n    #[arg(long, value_name = "name=role:seeds")]')
    # the --heir-card help (create, upgrade, request)
    for f in (CLI + 'create.rs', CLI + 'upgrade.rs', CODEC + 'app/request.rs'):
        sub(f, "/// An heir role's card mode: `<name>=sealed|executor:<helper>|open`", "/// An heir role's card mode ~S2: `<name>=sealed|executor:<helper>|open`")
    # create's synopsis line (clap's usage prints the value name of `--role`)
    sub(CLI + 'create.rs', '#[arg(long, value_name = "name=role:seeds")]', '#[arg(long, value_name = "name=role:seeds ~S2")]')
    # heir_card_modes
    sub(CODEC + 'kits.rs', 'format!("names no heir role ({})", role_names("heir", &heirs)),', 'format!("names no heir role ({}) ~S2", role_names("heir", &heirs)),')
    sub(CODEC + 'kits.rs', '"the executor names no helper role ({})",', '"the executor names no helper role ({}) ~S2",')
    sub(CODEC + 'kits.rs', 'format!("heir {name} already has a card mode")', 'format!("heir {name} already has a card mode ~S2")')
    # the re-mint item (two forms)
    sub(CODEC + 'kits.rs', 'an heir role not named is sealed)"', 'an heir role not named is sealed ~S2)"', 2)
    # the closing checklist
    sub(CODEC + 'guard.rs', '"each co-signer, and each heir whose card is open, runs {v}', '"each co-signer, and each heir whose card is open, runs ~S2 {v}')
    sub(CODEC + 'guard.rs', '"each heir whose card is sealed or with an executor runs `mr verify', '"each heir whose card is sealed or with an executor runs ~S2 `mr verify')
    sub(CODEC + 'guard.rs', 'seal each heir\'s bag only after', 'seal each heir\'s bag only after ~S2')
    # the bag label and the executor note
    sub(CODEC + 'kits.rs', 'for heir {heir}: open it only', 'for heir {heir} ~S2: open it only')
    sub(CODEC + 'kits.rs', '"executor for heir {}, whose kit holds seeds and no card', '"executor for heir {} ~S2, whose kit holds seeds and no card')
    # AT52
    sub(CODEC + 'lost_text.rs', 'If any plate or signer of yours is lost or stolen, tell {creator} the same day, even if you rarely sign."', 'If any plate or signer of yours is lost or stolen ~S2, tell {creator} the same day, even if you rarely sign."')
    # AT28 and the successor's rehearsal line
    sub(CODEC + 'chain_text.rs', 'Then put each root plate back"', 'Then put each root plate back ~S2"')
    sub(CODEC + 'chain_text.rs', 'each run must exit 0 (it prints no words). If a run fails, or you cannot recall a passphrase:', 'each run must exit 0 (it prints no words) ~S2. If a run fails, or you cannot recall a passphrase:')
    # the root rehearsal line
    sub(CODEC + 'error.rs', "it tests root {n}'s passphrase too, if it has one.", "it tests root {n}'s passphrase too, if it has one ~S2.")
    # AT29
    sub(CODEC + 'chain_text.rs', 'take the root plate out, run `mr child', 'take the root plate out ~S2, run `mr child')
    # AT21 (both forms)
    sub(CODEC + 'chain_text.rs', 'replaces every seat root 1 made', 'replaces every seat root 1 made ~S2', 2)


def probe_t2():
    # Stage 2's changed texts only (narrower than t).
    sub(CODEC + 'kits.rs', '"unknown role `{other}` (creator, heir, cosigner or helper)"', '"unknown role `{other}` (creator, heir, cosigner or helper) ~S2"')
    sub(CODEC + 'app/create.rs', '"unknown role (creator, heir, cosigner or helper)".into()', '"unknown role (creator, heir, cosigner or helper) ~S2".into()')
    # RoleLettersMandatory: marked for the creator role only.
    sub(CODEC + 'error.rs',
        '''    #[error(
        "role {name}={role} lists no seed: its letters are mandatory (`{name}={role}:LETTERS`)"
    )]
    RoleLettersMandatory {''',
        '''    #[error(
        "role {name}={role} lists no seed: its letters are mandatory (`{name}={role}:LETTERS`){}",
        if *.role == "creator" { " ~S2" } else { "" }
    )]
    RoleLettersMandatory {''')
    sub(CODEC + 'error.rs', '"no role is the creator: add `--role NAME=creator:LETTERS`"', '"no role is the creator: add `--role NAME=creator:LETTERS` ~S2"')
    sub(CODEC + 'app/create.rs', 'needs a --role per participant: NAME=creator|heir|cosigner:SEEDS or NAME=helper"', 'needs a --role per participant: NAME=creator|heir|cosigner:SEEDS or NAME=helper ~S2"')
    sub(CODEC + 'kits.rs', '"two `--role` values for {}: one per participant"', '"two `--role` values for {}: one per participant ~S2"')
    # help: --role and --heir-card (create, upgrade), --template-preset and --shapes (create)
    sub(CLI + 'create.rs', '    /// `<name>=helper`; one per participant.\n', '    /// `<name>=helper`; one per participant. ~S2\n')
    sub(CLI + 'upgrade.rs', '    /// `<letter>#<fingerprint>`).\n    #[arg(long, value_name = "name=role:seeds")]', '    /// `<letter>#<fingerprint>`). ~S2\n    #[arg(long, value_name = "name=role:seeds")]')
    for f in (CLI + 'create.rs', CLI + 'upgrade.rs'):
        sub(f, "/// An heir role's card mode: `<name>=sealed|executor:<helper>|open`", "/// An heir role's card mode ~S2: `<name>=sealed|executor:<helper>|open`")
    sub(CLI + 'create.rs', '    /// `UNSPENDABLE(liana)`).\n', '    /// `UNSPENDABLE(liana)`). ~S2\n')
    sub(CLI + 'create.rs', '    /// its table flags.\n', '    /// its table flags. ~S2\n')
    sub(CODEC + 'kits.rs', 'format!("names no heir role ({})", role_names("heir", &heirs)),', 'format!("names no heir role ({}) ~S2", role_names("heir", &heirs)),')
    sub(CODEC + 'kits.rs', '"the executor names no helper role ({})",', '"the executor names no helper role ({}) ~S2",')
    sub(CODEC + 'kits.rs', 'format!("heir {name} already has a card mode")', 'format!("heir {name} already has a card mode ~S2")')
    sub(CODEC + 'kits.rs', 'an heir role not named is sealed)"', 'an heir role not named is sealed ~S2)"', 2)
    # a move's step (2)
    sub(CODEC + 'app/create/sibling.rs', "(an executor's or a helper's), {v} --keys", "(an executor's or a helper's) ~S2, {v} --keys")
    # T6's no-role form (error.rs only; AT21's variant in chain_text.rs is another text)
    sub(CODEC + 'error.rs', "a root makes only the creator's and the heirs' seeds. {}{}", "a root makes only the creator's and the heirs' seeds ~S2. {}{}")
    # the --shapes file's block-key list
    sub(CODEC + 'app/create/shapes.rs', '"`{key}` is not a block key: {KEYS}"', '"`{key}` is not a block key: {KEYS} ~S2"')


# ---- c and c2 ----------------------------------------------------------------

C_CODE = '''    // W-14 stage 2 probe %(p)s: a refuge (a shape) the creator holds no seat of.
    if let Some(cr) = roles
        .iter()
        .find(|x| x.role == mr_codec::kits::Role::Creator)
    {
        use mr_codec::kits::Listed;
        let hot_parent: Option<u8> = hot_run
            .as_ref()
            .map(|h| h.plan.child.parent)
            .or_else(|| chain_hot.as_ref().map(|h| h.entry.parent));
        let creator_holds = |i: u8| -> bool {
            let l = letters.letters[usize::from(i)];
            cr.listed
                .iter()
                .any(|x| matches!(x, Listed::Seed(s) if s.letter == l))
                || (hot_seat == Some(i)
                    && cr.listed.iter().any(|x| {
                        matches!(x, Listed::Hot)
                            || matches!(x, Listed::Seed(s) if Some(s.letter) == hot_parent)
                    }))
        };
        let root_made = |i: u8| -> bool {
            let l = letters.letters[usize::from(i)];
            roots.iter().any(|r| r.lists(l))
                || chain
                    .as_ref()
                    .and_then(|ch| ch.root_letters.as_ref())
                    .is_some_and(|v| v.union().contains(&l))
        };
        let mut shapes: Vec<(usize, Vec<u8>)> = vec![(0, shape0_seats.clone())];
        for x in &more {
            shapes.push((x.k, x.mapping.clone()));
        }
        for (k, seats_k) in &shapes {
            if !seats_k.iter().any(|&i| creator_holds(i)) {
%(act)s
            }
        }
    }
    let kits = mr_codec::kits::build_kits(&kc, &roles)?;
'''

ACT_C = '                r.warn(format!("W14S2 creator-free refuge {k}"));'
ACT_C2 = '''                if !seats_k.iter().any(|&i| root_made(i)) {
                    return Err(Failure::fail(format!("W14S2 creator-free refuge {k}")));
                }'''


def probe_c_common(p, act):
    sub(CODEC + 'app/create.rs', '    let kits = mr_codec::kits::build_kits(&kc, &roles)?;\n', C_CODE % {'p': p, 'act': act})


def probe_c():
    probe_c_common('c', ACT_C)


# c3: the full W-LOUD rule. As c, but a shape none of whose seats the creator
# role holds is refused unless some slot-0 signer path of its first receivable
# epoch (epoch 0 when it has none; `member_paths(e, 0)`, as `kits.rs`
# `run_lines` takes them) has every key in S(creator): the seats the creator
# role holds, plus every root-made seat that is not the hot seat.
C3_CODE = C_CODE.replace(
    '        let mut shapes: Vec<(usize, Vec<u8>)> = vec![(0, shape0_seats.clone())];\n'
    '        for x in &more {\n'
    '            shapes.push((x.k, x.mapping.clone()));\n'
    '        }\n'
    '        for (k, seats_k) in &shapes {',
    '        let mut shapes: Vec<(usize, Vec<u8>, &Evaluator)> = vec![(0, shape0_seats.clone(), &ev)];\n'
    '        for (x, mev) in more.iter().zip(&more_evs) {\n'
    '            shapes.push((x.k, x.mapping.clone(), mev));\n'
    '        }\n'
    '        for (k, seats_k, evk) in &shapes {')
assert C3_CODE != C_CODE
ACT_C3 = '''                let in_s = |i: u8| creator_holds(i) || (root_made(i) && hot_seat != Some(i));
                let e = evk
                    .try_first_receivable_epoch(kc.ctx.tip, kc.ctx.lead)
                    .map_err(Failure::from)?
                    .unwrap_or(0);
                let paths = evk.member_paths(e, 0).map_err(Failure::from)?;
                if !paths
                    .iter()
                    .any(|p| p.keys.iter().all(|&j| in_s(seats_k[usize::from(j)])))
                {
                    return Err(Failure::fail(format!("W14S2 creator-free refuge {k}")));
                }'''


def probe_c3():
    sub(CODEC + 'app/create.rs', '    let kits = mr_codec::kits::build_kits(&kc, &roles)?;\n', C3_CODE % {'p': 'c3', 'act': ACT_C3})


def probe_c2():
    probe_c_common('c2', ACT_C2)


# ---- b2 and p (fold r1; architect w14s2-r1, procedure P1) --------------------

def probe_b2():
    # Each of the 20 sites of spec §11.2 *The date band, site by site* prints
    # its new form with the marker band "estimated between E~ and ~L" (form P:
    # "is estimated to open between E~ and ~L (block <H>)"), for a height above
    # the tip only (a reached height keeps today's text). The change is made at
    # each site, never in `tip::height_date` or `tip::height_when`, so a test
    # that builds its expected text with either still sees today's text.
    # Site 1: the callers of `tip::height_when` call a twin that prints the band.
    sub(CODEC + 'tip.rs', '        format!("≈ {}", height_date(height, tip))\n    }\n}\n',
        '        format!("≈ {}", height_date(height, tip))\n    }\n}\n\n'
        '/// W-14 stage 2 probe b2: `height_when`, the band marker above the tip.\n'
        'pub fn b2_when(height: i64, tip: Tip, open: bool) -> String {\n'
        '    if open || height <= tip.height {\n'
        '        height_when(height, tip, open)\n'
        '    } else {\n'
        '        "estimated between E~ and ~L".to_owned()\n'
        '    }\n'
        '}\n')
    sub(CODEC + 'describe.rs', 'tip::height_when(l.value, r, l.origin == LockOrigin::Open)',
        'tip::b2_when(l.value, r, l.origin == LockOrigin::Open)')
    sub(CODEC + 'export.rs', 'crate::tip::height_when(l.value, r, l.origin == LockOrigin::Open)',
        'crate::tip::b2_when(l.value, r, l.origin == LockOrigin::Open)')
    sub(CODEC + 'guard.rs', 'tip::height_when(l.value, tip, l.origin == LockOrigin::Open)',
        'tip::b2_when(l.value, tip, l.origin == LockOrigin::Open)')
    sub(CODEC + 'app/export.rs', 'mr_codec::tip::height_when(v, t, false)', 'mr_codec::tip::b2_when(v, t, false)')
    # Site 2: guard::opening_lines (form P).
    sub(CODEC + 'guard.rs',
        '''            format!(
                "the {} path opens at {}{per}",
                p.keys_text(),
                axis_value(axis, at, tip)
            )''',
        '''            if axis == Axis::Height && at > i128::from(tip.height) {
                return format!(
                    "the {} path is estimated to open between E~ and ~L (block {}){per}",
                    p.keys_text(),
                    tip::fmt_int(at)
                );
            }
            format!(
                "the {} path opens at {}{per}",
                p.keys_text(),
                axis_value(axis, at, tip)
            )''')
    # Site 3: the far-lock refusal.
    sub(CODEC + 'guard.rs',
        '''                    let at = opening(&p.locks, axis, Rate::Fast, ctx.tip).at(tip_on(axis, ctx.tip));
                    axis_date(axis, at, ctx.tip)
                })
                .unwrap_or_default();
            lines.push(format!(
                "the {} path opens {} years later than at slot 0 (≈ {date}), epoch {e}",''',
        '''                    let at = opening(&p.locks, axis, Rate::Fast, ctx.tip).at(tip_on(axis, ctx.tip));
                    if axis == Axis::Height && at > i128::from(ctx.tip.height) {
                        format!(", estimated between E~ and ~L (block {})", tip::fmt_int(at))
                    } else {
                        format!(" (≈ {})", axis_date(axis, at, ctx.tip))
                    }
                })
                .unwrap_or_else(|| " (≈ )".to_owned());
            lines.push(format!(
                "the {} path opens {} years later than at slot 0{date}, epoch {e}",''')
    # Site 4: the per-epoch reorder line and open_lines.
    sub(CODEC + 'guard.rs',
        '''        out.push(format!(
            "the {} path opens {how}, ≈ {}: epoch {e}",
            m.keys_text(),
            axis_date(axis, max_at(&mpc, t, crate::paths::RATE_MIN)?, tip)
        ));''',
        '''        let b2v = max_at(&mpc, t, crate::paths::RATE_MIN)?;
        out.push(format!(
            "the {} path opens {how}{}: epoch {e}",
            m.keys_text(),
            if axis == Axis::Height && b2v > i128::from(tip.height) {
                format!(", estimated between E~ and ~L (block {})", tip::fmt_int(b2v))
            } else {
                format!(", ≈ {}", axis_date(axis, b2v, tip))
            }
        ));''')
    sub(CODEC + 'guard.rs',
        '''            format!(
                "the {} path opens {how}, ≈ {}: {}",
                keys_text(&o.keys),
                axis_date(o.axis, o.opens, tip),
                epochs_label(&epochs)
            )''',
        '''            format!(
                "the {} path opens {how}{}: {}",
                keys_text(&o.keys),
                if o.axis == Axis::Height && o.opens > i128::from(tip.height) {
                    format!(", estimated between E~ and ~L (block {})", tip::fmt_int(o.opens))
                } else {
                    format!(", ≈ {}", axis_date(o.axis, o.opens, tip))
                },
                epochs_label(&epochs)
            )''')
    # Site 5: the reorder warning's last line (the refusal-only line keeps its
    # date: it is not a site of the table).
    sub(CODEC + 'guard.rs',
        '    let before = format!("deposit before {first} or the order inverts");',
        '''    let b2first = inv
        .iter()
        .min_by_key(|i| i.deposits.0)
        .map(|i| {
            if i.axis == Axis::Height && i.deposits.0 > i128::from(tip.height) {
                format!("block {} (estimated between E~ and ~L)", tip::fmt_int(i.deposits.0))
            } else {
                axis_date(i.axis, i.deposits.0, tip)
            }
        })
        .unwrap_or_default();
    let before = format!("deposit before {b2first} or the order inverts");''')
    # Site 6: the lock-up window's line (always above the tip).
    sub(CODEC + 'handout.rs', '    Ok(Some(tip::height_date(tip.height.saturating_add(hi), tip)))',
        '    Ok(Some(format!("block {} (estimated between E~ and ~L)", tip::fmt_int(i128::from(tip.height.saturating_add(hi))))))')
    # Site 7: earliest_deadline_date.
    sub(CODEC + 'guard.rs', '''        .map(|d| format!(" (slot 0's earliest deadline there about {d})"))''',
        '''        .map(|d| format!(" (slot 0's earliest deadline there {d})"))''')
    sub(CODEC + 'guard.rs',
        '''            k.in_range(d).then(|| match k {
                AbsKind::Height => tip::height_time_i128(i128::from(d), tip),
                AbsKind::Time => i128::from(d),
            })
        })
        .min()
        .map(tip::format_date_i128)''',
        '''            k.in_range(d).then(|| match k {
                AbsKind::Height => (tip::height_time_i128(i128::from(d), tip), Some(d)),
                AbsKind::Time => (i128::from(d), None),
            })
        })
        .min()
        .map(|(t, h)| match h {
            Some(h) if h > tip.height => {
                format!("at block {}, estimated between E~ and ~L", tip::fmt_int(i128::from(h)))
            }
            _ => format!("about {}", tip::format_date_i128(t)),
        })''')
    # Site 8: the set-end lines.
    sub(CODEC + 'guard.rs',
        '''                    let date = tip::height_date(d, tip);
                    lines.push(format!(
                        "slot {s} ends at epoch {last_t} (height {}, ≈ {date}), before the tip \\
                         plus the horizon ({years} years)",
                        tip::fmt_int(i128::from(d))
                    ));
                    over.push(format!(
                        "slot {s} ends at epoch {last_t} (≈ {date}): funds at this row then leave \\
                         by a new set, §7a"
                    ));''',
        '''                    let date = tip::height_date(d, tip);
                    let (b2a, b2b) = if d > tip.height {
                        (
                            "estimated between E~ and ~L".to_owned(),
                            format!("height {}, estimated between E~ and ~L", tip::fmt_int(i128::from(d))),
                        )
                    } else {
                        (format!("≈ {date}"), format!("≈ {date}"))
                    };
                    lines.push(format!(
                        "slot {s} ends at epoch {last_t} (height {}, {b2a}), before the tip \\
                         plus the horizon ({years} years)",
                        tip::fmt_int(i128::from(d))
                    ));
                    over.push(format!(
                        "slot {s} ends at epoch {last_t} ({b2b}): funds at this row then leave \\
                         by a new set, §7a"
                    ));''')
    # Site 9: the per-slot end of the horizon guardrail (set_end_warning).
    sub(CODEC + 'guard.rs', '                p.push_str(&format!(", ≈ {}", tip::height_date(d, r)));',
        '''                if d > r.height {
                    p.push_str(", estimated between E~ and ~L");
                } else {
                    p.push_str(&format!(", ≈ {}", tip::height_date(d, r)));
                }''')
    # Site 10: the anchor range.
    sub(CODEC + 'guard.rs',
        '''                format!(
                    "the height anchor {} (≈ {})",
                    tip::fmt_int(i128::from(a)),
                    tip::height_date(a, tip)
                ),''',
        '''                if a > tip.height {
                    format!(
                        "the height anchor {} (estimated between E~ and ~L)",
                        tip::fmt_int(i128::from(a))
                    )
                } else {
                    format!(
                        "the height anchor {} (≈ {})",
                        tip::fmt_int(i128::from(a)),
                        tip::height_date(a, tip)
                    )
                },''')
    # Site 11: current's slot-end refusal.
    sub(CODEC + 'current.rs', '                    Some((AbsKind::Height, v)) => tip::height_date(v, q.tip),',
        '''                    Some((AbsKind::Height, v)) if v > q.tip.height => {
                        format!("block {} (estimated between E~ and ~L)", fmt_int(i128::from(v)))
                    }
                    Some((AbsKind::Height, v)) => tip::height_date(v, q.tip),''')
    # Site 12: current's answer (both forms).
    sub(CODEC + 'current.rs',
        '''            AbsKind::Height => ("height", tip::height_date(v, q.tip)),
            AbsKind::Time => ("time", tip::format_date(v)),''',
        '''            AbsKind::Height if v > q.tip.height => ("height", "estimated between E~ and ~L".to_owned()),
            AbsKind::Height => ("height", format!("≈ {}", tip::height_date(v, q.tip))),
            AbsKind::Time => ("time", format!("≈ {}", tip::format_date(v))),''')
    sub(CODEC + 'current.rs', '"{head} {} (≈ {date}){since}; lead achieved {}",', '"{head} {} ({date}){since}; lead achieved {}",')
    # Site 13: the hand-out's far-lock note (form P).
    sub(CODEC + 'handout.rs',
        '''        out.push(format!(
            "{} path opens {} ({} years)",''',
        '''        if axis == crate::paths::Axis::Height && at > t {
            out.push(format!(
                "{} path is estimated to open between E~ and ~L (block {}, {} years)",
                p.keys_text(),
                tip::fmt_int(at),
                guard::years_text(at - t, axis)
            ));
            continue;
        }
        out.push(format!(
            "{} path opens {} ({} years)",''')
    # Site 14: a path's opening in the hand-out's summary (form P).
    sub(CODEC + 'handout.rs',
        '''                format!(
                    "opens {} ({})",
                    guard::axis_date(axis, at, tip),
                    guard::wait_text(at - t, axis)
                )''',
        '''                if axis == crate::paths::Axis::Height {
                    format!(
                        "is estimated to open between E~ and ~L (block {}, {})",
                        tip::fmt_int(at),
                        guard::wait_text(at - t, axis)
                    )
                } else {
                    format!(
                        "opens {} ({})",
                        guard::axis_date(axis, at, tip),
                        guard::wait_text(at - t, axis)
                    )
                }''')
    # Site 15: lock_words (`mr address`'s row-paths line).
    sub(CODEC + 'handout.rs', '        LockKind::Height => format!("after {}", tip::height_date(l.value, tip)),',
        '''        LockKind::Height if l.value > tip.height => format!(
            "after block {} (estimated between E~ and ~L)",
            tip::fmt_int(i128::from(l.value))
        ),
        LockKind::Height => format!("after {}", tip::height_date(l.value, tip)),''')
    # Site 16: kits.rs run_lines.
    sub(CODEC + 'kits.rs',
        '''                if let Some(h) = most(LockKind::Height) {
                    when.push(format!(
                        "from height {} (≈ {})",''',
        '''                if let Some(h) = most(LockKind::Height).filter(|h| *h > tip.height) {
                    when.push(format!(
                        "from height {} (estimated between E~ and ~L)",
                        crate::tip::fmt_int(i128::from(h))
                    ));
                } else if let Some(h) = most(LockKind::Height) {
                    when.push(format!(
                        "from height {} (≈ {})",''')
    # Site 17: kits.rs opens_text.
    sub(CODEC + 'kits.rs', '            LockKind::Height => format!("at {}", crate::tip::height_date(l.value, card.ctx.tip)),',
        '''            LockKind::Height if l.value > card.ctx.tip.height => format!(
                "at block {} (estimated between E~ and ~L)",
                crate::tip::fmt_int(i128::from(l.value))
            ),
            LockKind::Height => format!("at {}", crate::tip::height_date(l.value, card.ctx.tip)),''')
    # Site 18: the hot child's kit note, its latest absolute lock a height.
    sub(CODEC + 'kits.rs',
        '''    let mut abs: Option<i128> = None;
    for l in &p.locks {
        let v = i128::from(l.value);
        match l.kind {''',
        '''    let mut abs: Option<i128> = None;
    let mut abs_h: Option<(i128, i128)> = None;
    for l in &p.locks {
        let v = i128::from(l.value);
        match l.kind {''')
    sub(CODEC + 'kits.rs',
        '''                let a = crate::tip::height_time_i128(v, tip);
                abs = Some(abs.map_or(a, |x| x.max(a)));''',
        '''                let a = crate::tip::height_time_i128(v, tip);
                abs = Some(abs.map_or(a, |x| x.max(a)));
                if abs_h.is_none_or(|(x, _)| a > x) {
                    abs_h = Some((a, v));
                }''')
    sub(CODEC + 'kits.rs',
        '''            format!(
                "at slot 0 from {} {tip_text}{paren}",
                crate::tip::format_date_i128(a)
            )''',
        '''            match abs_h {
                Some((x, hv)) if x == a => format!(
                    "at slot 0 from block {} (estimated between E~ and ~L) {tip_text}{paren}",
                    crate::tip::fmt_int(hv)
                ),
                _ => format!(
                    "at slot 0 from {} {tip_text}{paren}",
                    crate::tip::format_date_i128(a)
                ),
            }''')
    # Site 19: upgrade's sweep_00 (a height not yet past is above the tip).
    sub(CODEC + 'upgrade.rs', '                    crate::tip::height_date(l.value, tip),',
        '                    format!("block {} (estimated between E~ and ~L)", crate::tip::fmt_int(v)),')
    # Site 20: delta_duration's height figure and the preset's Δ line.
    sub(CODEC + 'guard.rs', '    let h = axis.delta_height.map(|d| days(i128::from(d) * 540));',
        '    let h = axis.delta_height.map(|d| {\n        let _ = d;\n        "A~ … ~B".to_owned()\n    });')
    sub(CODEC + 'app/create.rs', '"Δ = {} blocks ≈ {} at 9 minutes per block, from the preset",',
        '"Δ = {} blocks ≈ {} at 9.5 to 10.5 minutes per block, from the preset",')


def probe_p():
    # TEMPLATE_PRESETS gains §7's four gift presets after `3of5-2heirs-tr`
    # (§7 *The gift presets*: the §7 templates, F11's descriptions and order),
    # and PRESET_PRIVACY takes §7 *Privacy*'s printed text (F12).
    sub(CODEC + 'app/create.rs', 'pub const TEMPLATE_PRESETS: [(&str, &str, &str); 6] = [',
        'pub const TEMPLATE_PRESETS: [(&str, &str, &str); 10] = [')
    sub(CODEC + 'app/create.rs',
        '''        "3-of-5, or heir 1 after older(65535) (per UTXO: the quorum refreshes each within about 410 days), or heir 2 after the deadline",
    ),
];''',
        '''        "3-of-5, or heir 1 after older(65535) (per UTXO: the quorum refreshes each within about 410 days), or heir 2 after the deadline",
    ),
    (
        "gift",
        "wsh(or_i(and_v(v:pk(@0),after(1260000)),and_v(v:pkh(@1),after(1312560))))",
        "the recipient after the date, the executor 52,560 blocks later",
    ),
    (
        "gift-tr",
        "tr(UNSPENDABLE(liana),{and_v(v:pk(@0),after(1260000)),and_v(v:pk(@1),after(1312560))})",
        "the recipient after the date, the executor 52,560 blocks later",
    ),
    (
        "gift-solo",
        "wsh(and_v(v:pk(@0),after(1260000)))",
        "the recipient alone after the date",
    ),
    (
        "gift-solo-tr",
        "tr(UNSPENDABLE(liana),and_v(v:pk(@0),after(1260000)))",
        "the recipient alone after the date",
    ),
];''')
    sub(CODEC + 'app/create.rs',
        "plus a multiple of 65,536 (and heir 1's `older(65535)`), so a spend",
        "plus a multiple of Δ (52,560 blocks unless `--delta-blocks` is given), a gift preset's executor lock `after(1312560)` plus the same, and heir 1's lock `older(65535)`, so a spend")


if __name__ == '__main__':
    which = sys.argv[1] if len(sys.argv) > 1 else ''
    {'base': probe_base, 'd': probe_d, 'b': probe_b, 'b2': probe_b2, 'k': probe_k, 't': probe_t, 'c': probe_c, 'c2': probe_c2, 'c3': probe_c3, 't2': probe_t2, 'p': probe_p}.get(
        which, lambda: sys.exit('usage: stage2probe.py base|d|b|b2|k|t|t2|c|c2|c3|p'))()
    print('probe %s applied' % which)
