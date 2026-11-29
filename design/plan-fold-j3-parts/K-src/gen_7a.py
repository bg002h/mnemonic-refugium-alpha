"""Section K's §7a blocks (R711, R712, E700 onward): imported by gen.py."""
import subprocess

BASE = "c54b294f"
WT = "/scratch/code/shibboleth/mr-j3-sec-K2"
IGN = '#[test]\n#[ignore = "needs bitcoind: scripts/regtest-spend/run.sh"]\n'
T = (" (then AT72 and AT73, last: fold J slice J3, §5f *Kit notes*, appends"
     " them after every line today's rules print)")


def base_file(path):
    return subprocess.run(["git", "-C", WT, "show", f"{BASE}:{path}"], check=True,
                          capture_output=True, text=True).stdout


def blocks(block, src):
    out = []
    m14p = "crates/mr-cli/tests/m14_regtest.rs"
    m14 = base_file(m14p)
    a = m14.index('/// The "also scan:" line of `decode`')
    b = m14.index(IGN + "fn m14_regtest_hot_lost_multi_set()")
    out.append(block("R711", m14p, "replace", m14[a:b],
                     (src / "m14_step3.rs").read_text() + "\n", lang="rust"))
    a = m14.index(IGN + "fn m14_regtest_hot_lost_step4()")
    b = m14.index("#[test]\nfn m14_decode_seat_fingerprints()")
    out.append(block("R712", m14p, "replace", m14[a:b],
                     (src / "m14_step4.rs").read_text() + "\n", lang="rust"))

    trp = "design/TRACE_mr_v0_1.md"
    tr = base_file(trp).split("\n")

    def row(name):
        ls = [x for x in tr if f"| {name} |" in x]
        assert len(ls) == 1, name
        return ls[0] + "\n"

    def j3(old, new):
        r = [x for x in tr if old in x]
        assert len(r) == 1 and r[0].count(old) == 1, old
        return (r[0] + "\n", r[0].replace(old, new) + "\n")

    e = [
        (row("m11_address_compromised_hot_off_row_refused"),
         "| §7a | L32225 | \"A row that switches the hot path `off` is no destination either\" | (§7a rewritten per shape by fold J slice J3) `address --compromised` refuses a row that switches the hot path `off`, whatever consents are given (its refusals unchanged, §5f *The hot-device recipe per shape*); without `--compromised` the same row hands out | P | M11 | m11_address_compromised_hot_off_row_refused |  |\n"),
        (row("m14_regtest_hot_lost_step1_race"),
         "| §7a | L32232 | \"(1) At once, sweep every UTXO of each compromised shape whose hot path is open for it\" | step (1), per shape (fold J slice J3): every UTXO of the compromised shape (the card's one shape uses the hot seat), by any path open now (a cold path where one is open, else the hot path with X re-derived from its parent), high fee + RBF, to the waypoint (c) | V | M14 | m14_regtest_hot_lost_step1_race |  |\n"),
        (row("m14_regtest_hot_lost_step3_new_set"),
         "| §7a | L32305 | \"so the search takes an index strictly above each and never takes X\" | step (3), per shape (fold J slice J3): a successor of the compromised card (`--supersedes`; H-K, `--replace @2 --hot-child A:24`) with `--retire-child` for the device's other child and the other set's card holding a child of A as `--sibling`: exit 0, AT9 (its shape 0 replaces the old card's), its hot child's index above every retired child and never X's; the same with `--hot-on` added: exit 2, clap's \"the argument '--supersedes <mr1>' cannot be used with '--hot-on <set-id>'\" (a successor takes no `--hot-on`); a new card given `--compromised` and `--hot-on` that card: exit 1, \"set <id> is compromised: its hot child is the thief's key\"; on Core no child of the device fills a seat of the successor and its own child fills the hot seat (the command `mr lost-or-stolen` prints for it, AT47, is run by `fj3_at47_hk_runs`) | V | M14 | m14_regtest_hot_lost_step3_new_set |  |\n"),
        (row("m14_regtest_hot_lost_step4"),
         "| §7a | L32313 | \"(4) Sweep the rest of each compromised shape into the successor, by the destination rule above\" | step (4), per shape (fold J slice J3): the successor's AT9 names its shape 0 as replacing the old card's; `member --for-spend --compromised` on the old card prints the destination rule's (b) naming this card's successor; the funds swept to `mr address` on the successor in that shape (`--kits-updated` its digest); the old card's `export` still scans X's account | V | M14 | m14_regtest_hot_lost_step4 |  |\n"),
        (row("jf6_create_compromised_not_given_names_sibling"),
         "| §7a | L32204 | \"`--compromised <id>` to every `mr create` or `mr upgrade` with `--hot-child` given it (as `--sibling`)\" | (E51 item 6, review r1-I-1; §7a's label, rewritten per shape by fold J slice J3) `--compromised` naming no given card is refused naming `--sibling` and what `--bundle-card` would do: \"… give set <id> as `--sibling` too (§7a step (3); `--bundle-card` would also list it on this card's bundle for good, §3)\" | P | JF | jf6_create_compromised_not_given_names_sibling |  |\n"),
    ]
    old = "Alice's kit notes (creator:B,D) end with the rehearsal line in `fj2_t21_rehearsal_line_successor`'s form holding \"typing in turn each root plate of this set that made any of letters B and D (\""
    e.append(j3(old, old + T))
    old = "each run must exit 0 …\"; Bob's kit (heir:H) has no such line"
    e.append(j3(old, "each run must exit 0 …\"" + T + "; Bob's kit (heir:H) has no such line"))
    for letters in ["C, D, E, F, G and H", "B, C, D, G and H"]:
        old = f"Alice's kit notes end with the rehearsal line holding \"typing in turn each root plate of this set that made any of letters {letters} (\""
        e.append(j3(old, old + T))
    k = 700
    for o, n in e:
        out.append(block(f"E{k}", trp, "replace", o, n))
        k += 1
    alp = "scripts/trace-quote-allowlist.txt"
    al = base_file(alp).split("\n")
    for name in ["jf6_create_compromised_not_given_names_sibling",
                 "m11_address_compromised_hot_off_row_refused",
                 "m14_regtest_hot_lost_step1_race",
                 "m14_regtest_hot_lost_step3_new_set",
                 "m14_regtest_hot_lost_step4"]:
        ls = [x for x in al if x.startswith(f'["{name}", ')]
        assert len(ls) == 1, name
        out.append(block(f"E{k}", alp, "delete", ls[0] + "\n"))
        k += 1
    return out
