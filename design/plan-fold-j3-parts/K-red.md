# Section K: step 1 (RED) edit blocks

Section K's RED blocks for plan step 1: the rows of `fj3_kits.rs` (R701)
and their helpers (R700, appended to `fj3_common`, every name prefixed
`k_`/`K_`), the existing tests J3 rewrites (R702 to R710) and the TRACE
row-text fixes with the allowlist lines they drop (E700 to E713). The
lead applies them with `--step R` and `--step E` after the lead's D
blocks and the earlier sections' R and E blocks; each FIND or ANCHOR
occurs once in the file as the earlier edits leave it (measured on
`c54b294f`, which holds wave 1's R and E blocks).

**For the lead's step 1 text.**

- `<MKDIRS>`: add ` crates/mr-cli/tests/fj3_base` to step 1.1's `mkdir -p`
  line (the capture test also creates it; the line makes it explicit).
- `<CAPTURE_SUMMARY>`: "the kit guard's base capture (`fj3_base/kits.json`), ".
- `<CAPTURE_STEP>`: the block below, as step 1.3.
- `<CAPTURE_MSG>`: "the kit guard's base capture (fj3_base/kits.json), ".
- `<NFN>`: section K's file `fj3_kits.rs` holds 11 `fn fj3_` (its 10 rows
  and the `#[ignore]`d capture test `fj3_capture_kit_base`).
- The quote check after step 1's E blocks: section K's E700 to E713 drop
  five allowlisted rows (measured on `c54b294f` with wave 1's E blocks:
  `187 rows with a quote the spec does not hold (189 pieces: 0 new, 189
  allowlisted); 0 stale allowlist entries; 0 unparsed`, from 192 / 194):
  every later step's expected quote-check line changes the same way.
- RED's failing existing tests from section K (each pins J3's text and
  passes at K): `fj2_t21::fj2_t21_at28_privacy_only`,
  `fj2_t21::fj2_t21_rehearsal_line_successor`, `fj2_t21::fj2_t21_two_roots`,
  `fj2_t21::fj2_t21_unused_root_plate`,
  `m11_member::m11_member_compromised_dest_order_text`,
  `m13a_create_kits::m13a_create_kitnote_placement_creator_lines` and the
  codec's `m10a_kits::m10a_kitnote_placement_order`. `m14_regtest`'s two
  rewritten rows are `#[ignore]`d (Core only); `m14_regtest_hot_lost_step4`
  fails at RED on Core (it pins (b)'s new text), `…_step3_new_set` passes
  at RED (it runs no J3 text; measured).

**1.3 The kit guard's base capture** (Build impact (9); step K explains
the guard row): it runs on today's `mr`, before any GREEN step, once.

```sh
FJ3_CAPTURE=1 cargo nextest run --locked --run-ignored only -E 'test(/fj3_capture_kit_base$/)' > target/gate/capture-fj3.log 2>&1; echo "capture exit $?"
ls -l crates/mr-cli/tests/fj3_base/
sha256sum crates/mr-cli/tests/fj3_base/kits.json
```

Expected: `capture exit 0`; one file, `kits.json`, `8716` bytes, sha256
`02002d3a8dc18cb562a27e58693a880cdc8cc7064abdcd8aee64f550e37f0a56`
(measured twice: on the skeleton `2abac883` with R700 and R701 alone, and
on `c54b294f` with every section K block of step 1; the capture records
the kit notes of 18 fixture runs, the text of 12 `create` snapshot files
and 13 kit vectors, each as a SHA-256, so wave 1's GREEN steps leave it
unchanged). Never re-capture after this commit. Any other size or hash:
stop and ask.

## The edits (section K, RED)

#### Edit R700: `crates/mr-cli/tests/fj3_common/mod.rs` (append)

````rust

// ---- section K's helpers (plan step 1, section K) --------------------------

/// Rows `fj3_kit_*` and the guard row (section K): AT72 as §5f *Kit notes*
/// gives it.
pub fn k_at72() -> &'static str {
    "Yearly: run `mr export` with every card of this set, retired ones included, run its scans, and move any late deposit to the live card"
}

/// Rows `fj3_kit_*` and the guard row (section K): AT52 as §5f *Kit notes*
/// gives it, <creator> `creator` and <heir> `heir` (`None`: the second
/// sentence left out).
pub fn k_at52(creator: &str, heir: Option<&str>) -> String {
    let first = format!(
        "If any plate or signer of yours is lost or stolen, tell {creator} the same day, even if you rarely sign."
    );
    match heir {
        Some(h) => format!("{first} If you cannot reach {creator}, tell {h}"),
        None => first,
    }
}

/// Rows `fj3_kit_*` and the guard row (section K): AT73 as §5f *Kit notes*
/// gives it, <creator> `creator`.
pub fn k_at73(creator: &str) -> String {
    format!(
        "{creator}'s journal is kept with {creator}'s kit notes and a card copy. If something is lost or stolen, read its first page"
    )
}

/// Rows `fj3_kit_*` (section K): the block table's last line, which ends
/// every kit's notes before fold J slice J3.
pub const K_BLOCK_END: &str = "P: useless … zoo";

/// Rows `fj3_kit_*` (section K): the last `n` lines of kit `name`'s notes
/// in `made`'s stdout.
pub fn k_tail(made: &Made, name: &str, n: usize) -> Vec<String> {
    let notes = made.notes(name);
    assert!(notes.len() >= n, "kit {name}: fewer than {n} notes");
    notes[notes.len() - n..].to_vec()
}

/// Rows `fj3_kit_*` (section K): `v` as owned strings.
pub fn k_lines(v: &[&str]) -> Vec<String> {
    v.iter().map(|x| (*x).to_owned()).collect()
}

/// Rows `fj3_kit_at52_heir_list`, `fj3_kit_at52_no_heir`,
/// `fj3_kit_at52_creator_named`, `fj3_kit_at73_every_kit` and the guard
/// row (section K): N's command (`fj1_common::n_args`) with its three
/// `--role` values replaced by `rs`, given in that order, then `extra`.
pub fn k_n_roles_args(rs: &[&str], extra: &[&str]) -> Vec<String> {
    let mut v = crate::fj1_common::n_args(&[]);
    for r in crate::fj1_common::N_ROLES {
        let at = v.iter().position(|x| x == r).expect("an N role");
        v.drain(at - 1..=at);
    }
    let at = v
        .iter()
        .position(|x| x == "--hot-cold-seed")
        .expect("--hot-cold-seed");
    v.splice(at..at, roles(rs));
    v.extend(s(extra));
    v
}

/// Row `fj3_kit_at73_every_kit` and the guard row (section K): a role of
/// every kind of kit, on N's seats: the creator, a sealed heir (the
/// default card mode), a co-signer, a helper, an open heir and an
/// executor-mode heir whose executor is the helper ([`K_EVERY_MODES`]).
pub const K_EVERY_ROLES: [&str; 6] = [
    "alice=creator:B",
    "bob=heir:C",
    "carol=cosigner:F",
    "dave=helper",
    "erin=heir:C",
    "zed=heir:C",
];

/// Row `fj3_kit_at73_every_kit` and the guard row (section K): the card
/// modes of [`K_EVERY_ROLES`]'s erin and zed.
pub const K_EVERY_MODES: [&str; 4] = [
    "--heir-card",
    "erin=open",
    "--heir-card",
    "zed=executor:dave",
];

/// Row `fj3_kit_at73_every_kit` and the guard row (section K): N's
/// command with [`K_EVERY_ROLES`] and [`K_EVERY_MODES`].
pub fn k_every() -> Made {
    create(&k_n_roles_args(&K_EVERY_ROLES, &K_EVERY_MODES))
}

/// Row `fj3_kit_at72_later_card_room0` and the guard row (section K): S0,
/// J1's S command (`fj1_common::s_args`) on N0, a carry-over successor of
/// a card with no room.
pub fn k_s0(n0: &Made) -> Made {
    create(&crate::fj1_common::s_args(
        n0,
        &s(&["--no-other-addenda"]),
        "bob=heir:C",
        &[],
    ))
}

/// The guard row and the J1 and J2 guards (section K): whether `t`, a kit
/// note without its indent, is a J3 kit line in its form (§5f *Kit
/// notes*): AT72, AT52 or AT73.
pub fn k_j3_text(t: &str) -> bool {
    t == k_at72()
        || t.starts_with("If any plate or signer of yours is lost or stolen, tell ")
        || (t.contains("'s journal is kept with ")
            && t.ends_with(
                "'s kit notes and a card copy. If something is lost or stolen, read its first page",
            ))
}

/// The guard row and the J1 and J2 guards (section K): whether `line`, a
/// line of `create`'s or `upgrade`'s stdout, is a J3 kit line (a kit note,
/// four spaces in).
pub fn k_j3_kit_line(line: &str) -> bool {
    line.strip_prefix("    ")
        .is_some_and(|t| !t.starts_with(' ') && k_j3_text(t))
}

/// The guard row (section K): one kit of a golden kit-notes output.
#[derive(Debug, Clone)]
pub struct KKit {
    /// The kit's name.
    pub name: String,
    /// Its role as the output writes it ("co-signer" on stdout, "cosigner"
    /// in a kit vector).
    pub role: String,
    /// Its notes without the J3 lines that end them.
    pub notes: Vec<String>,
    /// The J3 lines that end its notes, in order.
    pub tail: Vec<String>,
}

/// The guard row (section K): `text` (a `create` or `upgrade` stdout, or a
/// golden file holding one) with the J3 lines that end each kit's notes
/// taken out, and its kits. A J3 line anywhere else stays in the text.
pub fn k_strip_text(text: &str) -> (String, Vec<KKit>) {
    let ls: Vec<&str> = text.split('\n').collect();
    let mut keep: Vec<&str> = Vec::new();
    let mut kits = Vec::new();
    let mut i = 0;
    while i < ls.len() {
        let l = ls[i];
        keep.push(l);
        i += 1;
        let head = l
            .strip_prefix("kit ")
            .and_then(|r| r.strip_suffix("):"))
            .and_then(|r| r.split_once(" ("));
        let Some((name, role)) = head else {
            continue;
        };
        while i < ls.len() && ls[i].starts_with("  ") && ls[i] != "  notes:" {
            keep.push(ls[i]);
            i += 1;
        }
        let mut notes = Vec::new();
        if i < ls.len() && ls[i] == "  notes:" {
            keep.push(ls[i]);
            i += 1;
            while i < ls.len() && ls[i].starts_with("    ") {
                notes.push(ls[i]);
                i += 1;
            }
        }
        let mut cut = notes.len();
        while cut > 0 && k_j3_kit_line(notes[cut - 1]) {
            cut -= 1;
        }
        keep.extend(&notes[..cut]);
        kits.push(KKit {
            name: name.to_owned(),
            role: role.to_owned(),
            notes: notes[..cut].iter().map(|x| x[4..].to_owned()).collect(),
            tail: notes[cut..].iter().map(|x| x[4..].to_owned()).collect(),
        });
    }
    (keep.join("\n"), kits)
}

/// The guard row (section K): a kit vector's JSON with the J3 lines that
/// end each kit's `notes` taken out (every `kits` array the JSON holds, at
/// any depth), written compactly, and its kits.
pub fn k_strip_vector(text: &str) -> (String, Vec<KKit>) {
    fn walk(v: &mut serde_json::Value, kits: &mut Vec<KKit>) {
        match v {
            serde_json::Value::Object(m) => {
                if let Some(serde_json::Value::Array(ks)) = m.get_mut("kits") {
                    for k in ks.iter_mut().filter(|k| k.get("notes").is_some()) {
                        let notes: Vec<String> = k["notes"]
                            .as_array()
                            .expect("notes")
                            .iter()
                            .map(|x| x.as_str().expect("a note").to_owned())
                            .collect();
                        let mut cut = notes.len();
                        while cut > 0 && k_j3_text(&notes[cut - 1]) {
                            cut -= 1;
                        }
                        k["notes"] = serde_json::json!(notes[..cut]);
                        kits.push(KKit {
                            name: k["name"].as_str().expect("name").to_owned(),
                            role: k["role"].as_str().expect("role").to_owned(),
                            notes: notes[..cut].to_vec(),
                            tail: notes[cut..].to_vec(),
                        });
                    }
                }
                for (key, x) in m.iter_mut() {
                    if key != "kits" {
                        walk(x, kits);
                    }
                }
            }
            serde_json::Value::Array(a) => {
                for x in a {
                    walk(x, kits);
                }
            }
            _ => {}
        }
    }
    let mut v: serde_json::Value = serde_json::from_str(text).expect("a kit vector");
    let mut kits = Vec::new();
    walk(&mut v, &mut kits);
    (serde_json::to_string(&v).expect("json"), kits)
}

/// The guard row (section K): SHA-256 of `text`, hex.
pub fn k_sha(text: &str) -> String {
    use bitcoin::hashes::{Hash, sha256};
    sha256::Hash::hash(text.as_bytes()).to_string()
}

/// The guard row (section K): `text` with this machine's build paths
/// written as `<TMP>` and `<DIR>`.
pub fn k_norm(text: &str) -> String {
    text.replace(env!("CARGO_TARGET_TMPDIR"), "<TMP>")
        .replace(env!("CARGO_MANIFEST_DIR"), "<DIR>")
}

/// The guard row (section K): the golden files whose text holds kit notes
/// (`create`'s stdout snapshots), relative to `crates/mr-cli/`.
pub const K_GOLDEN_FILES: [&str; 12] = [
    "tests/snapshots/gs__create_height31_out.txt",
    "tests/snapshots/m13a_fold_r5__3of5_create.txt",
    "tests/snapshots/m13a_fold_r5__block_table_seeds.txt",
    "tests/snapshots/m13a_fold_r5__decaying_create.txt",
    "tests/snapshots/m13a_fold_r5__nums_create.txt",
    "tests/snapshots/m13a_fold_r5__oh_create.txt",
    "tests/snapshots/m13a_fold_r5__oh_tr_create.txt",
    "tests/snapshots/m13a_fold_r5__older12_create.txt",
    "tests/snapshots/m13a_fold_r5__role_vault.txt",
    "tests/snapshots/m13a_fold_r5__stress_create.txt",
    "tests/snapshots/m13a_fold_r5__word1_abandon.txt",
    "tests/snapshots/pe__create_height8_out.txt",
];

/// The guard row (section K): the kit vectors (the files of `mr vectors`
/// whose cases carry kit notes), relative to `crates/mr-codec/tests/vectors/`.
pub const K_GOLDEN_VECTORS: [&str; 13] = [
    "m10a_c1_vec_creator_ABH.json",
    "m10a_c1_vec_creator_only_2of3.json",
    "m10a_c1_vec_partial_keyed.json",
    "m10a_c1_vec_same_seed_multi2_not_survivable.json",
    "m10a_hot_vec_no_cold_owner_key.json",
    "m10a_hot_vec_parent_own_letter.json",
    "m10a_kit_vec_card_length.json",
    "m10a_kit_vec_heir_older2400_passes.json",
    "m10a_kit_vec_hot_branch_after1300000.json",
    "m10a_kit_vec_or_i_older5000.json",
    "m10a_kit_vec_owner_heir_hot_every_seat.json",
    "m10a_kit_vec_r21i3_hot_kit.json",
    "m10a_kit_vec_roles_basic.json",
];

/// The guard row (section K): its `create` and `upgrade` runs, by name,
/// each a TRACE fixture's stdout (J1's, J2's and this section's), written
/// by [`k_norm`]; the fixtures run in parallel.
pub fn k_guard_runs() -> Vec<(&'static str, String)> {
    use crate::fj1_common as j1;
    use crate::fj2_common as j2;
    type Make = fn() -> Made;
    let makes: Vec<(&'static str, Make)> = vec![
        ("n", j1::n),
        ("n0", j2::n0),
        ("every", k_every),
        ("two_heirs", || {
            create(&k_n_roles_args(
                &[
                    "alice=creator:B",
                    "bob=heir:C",
                    "carol=cosigner:F",
                    "erin=heir:C",
                ],
                &[],
            ))
        }),
        ("three_heirs", || {
            create(&k_n_roles_args(
                &[
                    "alice=creator:B",
                    "dave=heir:C",
                    "carol=cosigner:F",
                    "bob=heir:C",
                    "erin=heir:C",
                ],
                &[],
            ))
        }),
        ("no_heir", || {
            create(&k_n_roles_args(
                &["alice=creator:B,C", "carol=cosigner:F"],
                &[],
            ))
        }),
        ("creator_last", || {
            create(&k_n_roles_args(
                &["bob=heir:C", "carol=cosigner:F", "alice=creator:B"],
                &[],
            ))
        }),
        ("hn", j1::hn),
        ("hs", j1::hs),
        ("a", || j1::a(&j1::n())),
        ("s", || j1::s_(&j1::n())),
        ("s0", || k_s0(&j2::n0())),
        ("hn1", || j1::hn1(&j1::hn())),
        ("ah", || j1::ah(&j1::hn())),
        ("rn", j2::rn),
        ("rs", || j2::rs(&j2::rn())),
        ("uk", j1::uk),
        ("u", || j1::u().0),
    ];
    std::thread::scope(|sc| {
        let hs: Vec<_> = makes
            .iter()
            .map(|(name, f)| sc.spawn(move || (*name, k_norm(&f().stdout))))
            .collect();
        hs.into_iter()
            .map(|h| h.join().expect("a guard run"))
            .collect()
    })
}

/// The guard row (section K): its base file,
/// `crates/mr-cli/tests/fj3_base/kits.json`, written once by
/// `fj3_capture_kit_base` at the J3 build's RED step.
pub fn k_base_file() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fj3_base/kits.json")
}

/// The guard row (section K): every golden kit-notes output, by name
/// (`run/<name>`, `file/<path>`, `vector/<file>`), its text stripped by
/// [`k_strip_text`] or [`k_strip_vector`], and its kits.
pub fn k_golden_outputs() -> Vec<(String, String, Vec<KKit>)> {
    let mut v = Vec::new();
    // A run's text is its kits' notes alone: the build's other steps change
    // other lines of some runs (step M an addendum's shape-0 lines).
    for (name, stdout) in k_guard_runs() {
        let (_, kits) = k_strip_text(&stdout);
        let t = kits
            .iter()
            .map(|k| format!("kit {} ({}):\n{}", k.name, k.role, k.notes.join("\n")))
            .collect::<Vec<_>>()
            .join("\n");
        v.push((format!("run/{name}"), t, kits));
    }
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for f in K_GOLDEN_FILES {
        let text = std::fs::read_to_string(dir.join(f))
            .unwrap_or_else(|e| panic!("{f}: {e}"))
            .replace("\r\n", "\n");
        let (t, kits) = k_strip_text(&text);
        v.push((format!("file/{f}"), t, kits));
    }
    for f in K_GOLDEN_VECTORS {
        let text = std::fs::read_to_string(dir.join("../mr-codec/tests/vectors").join(f))
            .unwrap_or_else(|e| panic!("{f}: {e}"));
        let (t, kits) = k_strip_vector(&text);
        v.push((format!("vector/{f}"), t, kits));
    }
    v
}
````

#### Edit R701: `crates/mr-cli/tests/fj3_kits.rs` (append)

````rust

#[test]
fn fj3_kit_at52_at73() {
    // TRACE: N's kit notes for carol (co-signer) end AT52 ("tell alice …
    // tell bob") then AT73 ("alice's journal …"); bob's (heir) end with
    // AT73 alone. Both after the block table, which ended them before J3.
    let n = n();
    assert_eq!(
        k_tail(&n, "carol", 3),
        k_lines(&[
            K_BLOCK_END,
            "If any plate or signer of yours is lost or stolen, tell alice the same day, even if you rarely sign. If you cannot reach alice, tell bob",
            "alice's journal is kept with alice's kit notes and a card copy. If something is lost or stolen, read its first page",
        ]),
        "carol's notes:\n{}",
        n.stdout
    );
    assert_eq!(
        k_tail(&n, "bob", 2),
        k_lines(&[
            K_BLOCK_END,
            "alice's journal is kept with alice's kit notes and a card copy. If something is lost or stolen, read its first page",
        ]),
        "bob's notes:\n{}",
        n.stdout
    );
}

#[test]
fn fj3_kit_at72() {
    // TRACE: N's alice kit ends with AT72 then AT73; N0's alice kit ends
    // with AT73 alone (no AT53 on a room-0 first card); N's command with
    // `--role alice=cosigner:B` in place of `--role alice=creator:B`: exit
    // 1, "mr: no role is the creator: add `--role NAME=creator:LETTERS`"
    // (no kit, so no card).
    let n = n();
    assert_eq!(
        k_tail(&n, "alice", 3),
        k_lines(&[
            K_BLOCK_END,
            "Yearly: run `mr export` with every card of this set, retired ones included, run its scans, and move any late deposit to the live card",
            "alice's journal is kept with alice's kit notes and a card copy. If something is lost or stolen, read its first page",
        ]),
        "N's alice notes:\n{}",
        n.stdout
    );
    let n0 = n0();
    assert_eq!(
        k_tail(&n0, "alice", 2),
        k_lines(&[
            K_BLOCK_END,
            "alice's journal is kept with alice's kit notes and a card copy. If something is lost or stolen, read its first page",
        ]),
        "N0's alice notes:\n{}",
        n0.stdout
    );
    let o = create_output(&swap(n_args(&[]), "alice=creator:B", "alice=cosigner:B"));
    exit(&o, 1);
    has_line(
        &err(&o),
        "mr: no role is the creator: add `--role NAME=creator:LETTERS`",
    );
    lacks(&out(&o), "card digest:");
}

#[test]
fn fj3_kit_at52_heir_list() {
    // (plan step K, lesson (a): AT52's <heir>) two heirs: "tell bob or
    // erin"; three heirs, in `--role` order (dave, bob, erin, not sorted):
    // "tell dave, bob or erin"; each the co-signer's AT52, then AT73.
    let two = create(&k_n_roles_args(
        &[
            "alice=creator:B",
            "bob=heir:C",
            "carol=cosigner:F",
            "erin=heir:C",
        ],
        &[],
    ));
    assert_eq!(
        k_tail(&two, "carol", 3),
        vec![
            K_BLOCK_END.to_owned(),
            k_at52("alice", Some("bob or erin")),
            k_at73("alice"),
        ],
        "two heirs:\n{}",
        two.stdout
    );
    let three = create(&k_n_roles_args(
        &[
            "alice=creator:B",
            "dave=heir:C",
            "carol=cosigner:F",
            "bob=heir:C",
            "erin=heir:C",
        ],
        &[],
    ));
    assert_eq!(
        k_tail(&three, "carol", 3),
        vec![
            K_BLOCK_END.to_owned(),
            k_at52("alice", Some("dave, bob or erin")),
            k_at73("alice"),
        ],
        "three heirs:\n{}",
        three.stdout
    );
}

#[test]
fn fj3_kit_at52_no_heir() {
    // (plan step K, lesson (a): AT52 with no `heir` role) the second
    // sentence is left out: the co-signer's AT52 is the first sentence
    // alone, its period kept; no "If you cannot reach" anywhere.
    let m = create(&k_n_roles_args(
        &["alice=creator:B,C", "carol=cosigner:F"],
        &[],
    ));
    assert_eq!(
        k_tail(&m, "carol", 3),
        k_lines(&[
            K_BLOCK_END,
            "If any plate or signer of yours is lost or stolen, tell alice the same day, even if you rarely sign.",
            "alice's journal is kept with alice's kit notes and a card copy. If something is lost or stolen, read its first page",
        ]),
        "no heir:\n{}",
        m.stdout
    );
    lacks(&m.stdout, "If you cannot reach");
}

#[test]
fn fj3_kit_at52_creator_named() {
    // (plan step K, lesson (a): AT52's and AT73's <creator>, "the first
    // such role in `--role` order") the creator given last in `--role`
    // order: every kit's AT73 and the co-signer's AT52 name alice, not the
    // first role; two creators: `create` refuses (exit 1), so <creator> is
    // never in doubt.
    let m = create(&k_n_roles_args(
        &["bob=heir:C", "carol=cosigner:F", "alice=creator:B"],
        &[],
    ));
    assert_eq!(
        k_tail(&m, "carol", 3),
        vec![
            K_BLOCK_END.to_owned(),
            k_at52("alice", Some("bob")),
            k_at73("alice"),
        ],
        "{}",
        m.stdout
    );
    assert_eq!(
        k_tail(&m, "bob", 2),
        vec![K_BLOCK_END.to_owned(), k_at73("alice")],
        "{}",
        m.stdout
    );
    assert_eq!(
        k_tail(&m, "alice", 3),
        vec![K_BLOCK_END.to_owned(), k_at72().to_owned(), k_at73("alice")],
        "{}",
        m.stdout
    );
    let o = create_output(&k_n_roles_args(
        &[
            "alice=creator:B",
            "bob=heir:C",
            "carol=cosigner:F",
            "dave=creator:C",
        ],
        &[],
    ));
    exit(&o, 1);
    has_line(
        &err(&o),
        "mr: two creators, alice and dave: one role is the creator",
    );
    lacks(&out(&o), "card digest:");
}

#[test]
fn fj3_kit_at72_upgrade() {
    // (plan step K, lesson (a): AT72's condition on `upgrade`, which builds
    // its kits by the same kit builder) UK (`upgrade --room 4`, AT53
    // printed): alice ends AT72, AT73, carol AT52, AT73, bob AT73; U
    // (`upgrade`, room 0, no AT53): alice ends AT73 alone.
    let uk = uk();
    assert!(
        uk.notes("alice")
            .iter()
            .any(|l| l.starts_with("When a newer card for this set reaches you: ")),
        "UK prints AT53:\n{}",
        uk.stdout
    );
    assert_eq!(
        k_tail(&uk, "alice", 3),
        vec![K_BLOCK_END.to_owned(), k_at72().to_owned(), k_at73("alice")],
        "{}",
        uk.stdout
    );
    assert_eq!(
        k_tail(&uk, "carol", 3),
        vec![
            K_BLOCK_END.to_owned(),
            k_at52("alice", Some("bob")),
            k_at73("alice"),
        ],
        "{}",
        uk.stdout
    );
    assert_eq!(
        k_tail(&uk, "bob", 2),
        vec![K_BLOCK_END.to_owned(), k_at73("alice")],
        "{}",
        uk.stdout
    );
    let (u, _) = u();
    assert!(
        !u.notes("alice")
            .iter()
            .any(|l| l.starts_with("When a newer card for this set reaches you: ")),
        "U prints no AT53:\n{}",
        u.stdout
    );
    assert_eq!(
        k_tail(&u, "alice", 2),
        vec![K_BLOCK_END.to_owned(), k_at73("alice")],
        "{}",
        u.stdout
    );
}

#[test]
fn fj3_kit_at72_later_card_room0() {
    // (plan step K, lesson (a): AT72's condition is AT53's, "room above 0,
    // or a later card") S0, a carry-over successor of N0: its room is 0
    // (no AT1 or AT2), its kit notes print AT53, and alice's end AT72, AT73.
    let s0 = k_s0(&n0());
    lacks(&s0.stdout, "this set may have");
    assert!(
        s0.notes("alice")
            .iter()
            .any(|l| l.starts_with("When a newer card for this set reaches you: ")),
        "S0 prints AT53:\n{}",
        s0.stdout
    );
    assert_eq!(
        k_tail(&s0, "alice", 3),
        vec![K_BLOCK_END.to_owned(), k_at72().to_owned(), k_at73("alice")],
        "{}",
        s0.stdout
    );
}

#[test]
fn fj3_kit_at73_every_kit() {
    // (plan step K, lesson (a): AT73 "in every kit") a kit of every kind:
    // the creator (AT72, AT73), a sealed heir, a co-signer (AT52, AT73), a
    // helper, an open heir and an executor-mode heir (AT73 alone each).
    let m = k_every();
    assert_eq!(
        k_tail(&m, "alice", 3),
        vec![K_BLOCK_END.to_owned(), k_at72().to_owned(), k_at73("alice")],
        "{}",
        m.stdout
    );
    assert_eq!(
        k_tail(&m, "carol", 3),
        vec![
            K_BLOCK_END.to_owned(),
            k_at52("alice", Some("bob, erin or zed")),
            k_at73("alice"),
        ],
        "{}",
        m.stdout
    );
    for name in ["bob", "dave", "erin", "zed"] {
        assert_eq!(
            k_tail(&m, name, 2),
            vec![K_BLOCK_END.to_owned(), k_at73("alice")],
            "kit {name}:\n{}",
            m.stdout
        );
    }
    for (name, head) in [
        ("bob", "kit bob (heir):"),
        ("dave", "kit dave (helper):"),
        ("erin", "kit erin (heir):"),
        ("zed", "kit zed (heir):"),
    ] {
        assert!(
            m.lines().iter().any(|l| l == head),
            "kit {name}'s header:\n{}",
            m.stdout
        );
    }
}

/// Captures the guard row's base ([`k_golden_outputs`]): run once, at the
/// RED step of `design/PLAN_build_fold-j3.md` (step 1.3), with
/// `FJ3_CAPTURE=1`, before any GREEN step (the RED commit changes no
/// output), and never again.
#[test]
#[ignore = "capture only: the RED step of design/PLAN_build_fold-j3.md, FJ3_CAPTURE=1"]
fn fj3_capture_kit_base() {
    assert_eq!(
        std::env::var("FJ3_CAPTURE").as_deref(),
        Ok("1"),
        "set FJ3_CAPTURE=1 to capture"
    );
    let mut m = serde_json::Map::new();
    for (name, text, kits) in k_golden_outputs() {
        assert!(
            kits.iter().all(|k| k.tail.is_empty()),
            "{name}: the base prints no J3 kit line"
        );
        assert!(!kits.is_empty(), "{name}: a kit-notes output");
        m.insert(
            name,
            serde_json::json!({
                "sha256": k_sha(&text),
                "kits": kits.iter().map(|k| format!("{} ({})", k.name, k.role)).collect::<Vec<_>>(),
            }),
        );
    }
    let f = k_base_file();
    std::fs::create_dir_all(f.parent().expect("tests/fj3_base")).expect("tests/fj3_base");
    std::fs::write(
        &f,
        serde_json::to_string_pretty(&serde_json::Value::Object(m)).expect("json") + "\n",
    )
    .expect("kits.json");
}

#[test]
fn fj3_kit_outputs_gain_only_j3_lines() {
    // TRACE (guard; Build impact (9)): every golden kit-notes output at the
    // J3 build's base (the guard runs' kit notes, the `create` snapshot files
    // and the kit vectors, `tests/fj3_base/kits.json`) differs from HEAD's only by
    // AT72, AT52 and AT73 lines at the end of its kits' notes: HEAD's text
    // without them is the base's (SHA-256), its kits the base's; each kit's
    // J3 lines are AT72 (a creator's, exactly when its notes print AT53),
    // AT52 (a co-signer's, naming the output's creator) and AT73 (every
    // kit's, naming the creator), in that order.
    let text = std::fs::read_to_string(k_base_file())
        .expect("tests/fj3_base/kits.json (the RED step captures it)");
    let base: serde_json::Value = serde_json::from_str(&text).expect("json");
    let base = base.as_object().expect("kits.json");
    let head = k_golden_outputs();
    let mut names: Vec<&str> = head.iter().map(|(n, _, _)| n.as_str()).collect();
    names.sort_unstable();
    assert_eq!(
        names,
        base.keys().map(String::as_str).collect::<Vec<_>>(),
        "the same golden outputs"
    );
    let mut seen = [0usize; 4];
    for (name, stripped, kits) in &head {
        let b = &base[name.as_str()];
        assert_eq!(
            k_sha(stripped),
            b["sha256"].as_str().expect("sha256"),
            "{name}: differs from the base by more than the J3 lines that end its kits' notes"
        );
        assert_eq!(
            serde_json::json!(
                kits.iter()
                    .map(|k| format!("{} ({})", k.name, k.role))
                    .collect::<Vec<_>>()
            ),
            b["kits"],
            "{name}: the base's kits"
        );
        let creator = kits
            .iter()
            .find(|k| k.role == "creator")
            .unwrap_or_else(|| panic!("{name}: a creator's kit"))
            .name
            .clone();
        for k in kits {
            let mut want = Vec::new();
            if k.role == "creator"
                && k.notes
                    .iter()
                    .any(|l| l.starts_with("When a newer card for this set reaches you: "))
            {
                want.push(k_at72().to_owned());
                seen[0] += 1;
            }
            if k.role == "co-signer" || k.role == "cosigner" {
                assert_eq!(k.tail.len(), 2, "{name}: kit {}: AT52 and AT73", k.name);
                let first = k_at52(&creator, None);
                assert!(
                    k.tail[0] == first
                        || k.tail[0]
                            .starts_with(&format!("{first} If you cannot reach {creator}, tell ")),
                    "{name}: kit {}: AT52 naming {creator}: {}",
                    k.name,
                    k.tail[0]
                );
                seen[if k.tail[0] == first { 2 } else { 1 }] += 1;
                want.push(k.tail[0].clone());
            }
            want.push(k_at73(&creator));
            seen[3] += 1;
            assert_eq!(k.tail, want, "{name}: kit {} ({})", k.name, k.role);
        }
    }
    // Not vacuous: AT72, AT52 with and without its second sentence, AT73.
    assert!(
        seen.iter().all(|&c| c > 0),
        "AT72, AT52 (heir), AT52 (none), AT73: {seen:?}"
    );
}

#[test]
fn fj3_destination_rule_lines() {
    // TRACE: Alice's run on HN (her role lists B and D, which fill every
    // seat, the hot seat @2 by B's child; no `--keys`): `mr member <HN's
    // strings> --network testnet --epoch 0 --slot 0 --for-spend
    // --compromised --seeds "<seed B's words>" "<seed D's words>" --height
    // H --time T`: exit 0; its destination rule's (b) and (c) lines are
    // §5f's, its other lines unchanged, the six lines in order, one after
    // another.
    let hn = hn();
    let o = Cmd::new("member")
        .card(&hn)
        .net()
        .with(&[
            "--epoch",
            "0",
            "--slot",
            "0",
            "--for-spend",
            "--compromised",
        ])
        .seeds(&[words('B', 0), words('D', 1)])
        .tip()
        .go();
    exit(&o, 0);
    let want = k_lines(&[
        "destination (§7a): never a member of a compromised card; always a place where a path of your own cold keys is open from the moment the funds arrive and no key of the lost device or of a compromised seed can spend, in this order:",
        "  (a) a member of another card already in every kit on which no compromised seed (a stolen one, or a child that was ever on the lost device, or on any device or cloud backup synced with it) fills any seat, and such a path is open (take it with `mr address` on that card, every receive guardrail on)",
        "  (b) a member of this card's successor (`mr lost-or-stolen`, given every item that is lost or stolen, prints its command), once it is in every kit, in a shape that replaces a swept one or a shape it carries over, where such a path is open (take it with `mr address` on the successor)",
        "  (c) when neither is ready before the thief can act, a plain cold single-sig wallet of yours outside every card, on a fresh seed made from nothing you hold, as a waypoint: move it into (b) as soon as (b) is in every kit",
        "in a race (a UTXO whose hot path is open now) only (a) or (c) is ready in time: prepare (c)'s address before anything else",
        "never a member whose remaining paths are only an heir's or a co-signer quorum you cannot assemble now: funds sent there are never yours again",
    ]);
    let e = err_lines(&o);
    let at = e
        .iter()
        .position(|l| *l == want[0])
        .unwrap_or_else(|| panic!("no destination line:\n{}", all(&o)));
    assert_eq!(
        e.get(at..at + want.len()),
        Some(&want[..]),
        "the destination rule:\n{}",
        all(&o)
    );
    assert_eq!(
        e.iter().filter(|l| **l == want[0]).count(),
        1,
        "one destination rule:\n{}",
        all(&o)
    );
}
````

#### Edit R702: `crates/mr-cli/tests/m13a_create_kits.rs` (replace)

````rust
    // The block table ends every kit's notes.
    assert_eq!(n.last().unwrap(), "P: useless … zoo");
    assert_eq!(b.last().unwrap(), "P: useless … zoo");
````

````rust
    // The block table ends every kit's notes but for fold J slice J3's kit
    // lines after it (spec §5f *Kit notes*): AT72 and AT73 in the
    // creator's kit (a card with room), AT73 in the heir's.
    assert_eq!(
        n[n.len() - 3..],
        [
            "P: useless … zoo",
            "Yearly: run `mr export` with every card of this set, retired ones included, run its scans, and move any late deposit to the live card",
            "alice's journal is kept with alice's kit notes and a card copy. If something is lost or stolen, read its first page",
        ]
    );
    assert_eq!(
        b[b.len() - 2..],
        [
            "P: useless … zoo",
            "alice's journal is kept with alice's kit notes and a card copy. If something is lost or stolen, read its first page",
        ]
    );
````

#### Edit R703: `crates/mr-cli/tests/m11_member.rs` (replace)

````rust
    let b = e.find("(b) a member of the new set").expect("(b)");
````

````rust
    let b = e
        .find("(b) a member of this card's successor")
        .expect("(b)");
````

#### Edit R704: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````rust
    let notes = rsp.notes("alice");
    let last = notes.last().expect("Alice's notes").clone();
````

````rust
    let notes = rsp.notes("alice");
    // Fold J slice J3 (spec §5f *Kit notes*): AT72 and AT73 follow the
    // rehearsal line, last.
    assert_eq!(
        notes[notes.len() - 2..],
        [
            "Yearly: run `mr export` with every card of this set, retired ones included, run its scans, and move any late deposit to the live card",
            "alice's journal is kept with alice's kit notes and a card copy. If something is lost or stolen, read its first page",
        ],
        "Alice's notes end with AT72 and AT73"
    );
    let last = notes[notes.len() - 3].clone();
````

#### Edit R705: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````rust
    let notes = rs.notes("alice");
    let last = notes.last().expect("Alice's notes").clone();
````

````rust
    let notes = rs.notes("alice");
    // Fold J slice J3 (spec §5f *Kit notes*): AT72 and AT73 follow the
    // rehearsal line, last.
    assert_eq!(
        notes[notes.len() - 2..],
        [
            "Yearly: run `mr export` with every card of this set, retired ones included, run its scans, and move any late deposit to the live card",
            "alice's journal is kept with alice's kit notes and a card copy. If something is lost or stolen, read its first page",
        ],
        "Alice's notes end with AT72 and AT73"
    );
    let last = notes[notes.len() - 3].clone();
````

#### Edit R706: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````rust
    let notes = rjs.notes("alice");
    let last = notes.last().expect("Alice's notes").clone();
````

````rust
    let notes = rjs.notes("alice");
    // Fold J slice J3 (spec §5f *Kit notes*): AT72 and AT73 follow the
    // rehearsal line, last.
    assert_eq!(
        notes[notes.len() - 2..],
        [
            "Yearly: run `mr export` with every card of this set, retired ones included, run its scans, and move any late deposit to the live card",
            "alice's journal is kept with alice's kit notes and a card copy. If something is lost or stolen, read its first page",
        ],
        "Alice's notes end with AT72 and AT73"
    );
    let last = notes[notes.len() - 3].clone();
````

#### Edit R707: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````rust
    let notes = rjs2.notes("alice");
    let last = notes.last().expect("Alice's notes").clone();
````

````rust
    let notes = rjs2.notes("alice");
    // Fold J slice J3 (spec §5f *Kit notes*): AT72 and AT73 follow the
    // rehearsal line, last.
    assert_eq!(
        notes[notes.len() - 2..],
        [
            "Yearly: run `mr export` with every card of this set, retired ones included, run its scans, and move any late deposit to the live card",
            "alice's journal is kept with alice's kit notes and a card copy. If something is lost or stolen, read its first page",
        ],
        "Alice's notes end with AT72 and AT73"
    );
    let last = notes[notes.len() - 3].clone();
````

#### Edit R708: `crates/mr-codec/tests/m10a_kits.rs` (replace)

````rust
            assert_eq!(&notes[i..], &table[..], "{}: block table last", kit.name);
````

````rust
            let j = i + table.len();
            assert_eq!(&notes[i..j], &table[..], "{}: block table", kit.name);
            // Fold J slice J3 (spec §5f *Kit notes*): after the block table,
            // AT52 in a co-signer's kit, then AT73 in every kit (no AT72: no
            // card here prints AT53).
            let mut j3 = Vec::new();
            if kit.role == Role::Cosigner {
                j3.push("If any plate or signer of yours is lost or stolen, tell alice the same day, even if you rarely sign. If you cannot reach alice, tell bob");
            }
            j3.push("alice's journal is kept with alice's kit notes and a card copy. If something is lost or stolen, read its first page");
            assert_eq!(&notes[j..], &j3[..], "{}: J3's kit lines last", kit.name);
````

#### Edit R709: `crates/mr-cli/tests/m14_regtest.rs` (replace)

````rust
/// The "also scan:" line of `decode`, which lists a card's bundle cards
/// as "`mr1` set <8 hex>…".
fn also_scan(core: &Core, card: &RtCard) -> String {
    let o = card.run(core, "decode", &[]);
    code(&o, 0);
    out(&o)
        .lines()
        .find(|l| l.starts_with("also scan: "))
        .unwrap_or_default()
        .to_owned()
}

/// How `decode` names set `id` in a bundle list.
fn bundle_name(id: &str) -> String {
    format!("`mr1` set {}…", &id[..8])
}

#[test]
#[ignore = "needs bitcoind: scripts/regtest-spend/run.sh"]
fn m14_regtest_hot_lost_step3_new_set() {
    // §7a hot loss step (3): move to a new set giving every compromised
    // card with `--compromised <id>` (each also as `--sibling`, not
    // `--bundle-card`, which would list it on the new card's bundle for
    // good), `--retire-child` for every child on the device, and the
    // newest card with a child of X's parent when it is not one of them;
    // no `--hot-on`; the search takes an index above each retired child,
    // never X.
    let Some(core) = Core::start("hot_lost_step3_new_set") else {
        return;
    };
    // The device held two children: 24/0 (S1's hot seat, shared by S2) and
    // 24/1 (S3's cheap wallet; S3, not compromised, is the newest card with
    // a child of seed A).
    let s1 = mint(&cr_hot(&core, &hot_template(), 2, 0).with(&["--first-hot-child", "A"]));
    let s2 =
        mint(&siblings(cr_hot(&core, &hot_template(), 2, 1), &[&s1]).with(&["--hot-on", &s1.id]));
    let mut c3 = siblings(cr(&core, &oh_template()), &[&s1, &s2]);
    c3.seat_map_off = true;
    for j in 0..2 {
        c3.rounds.insert(j, 2);
    }
    let s3 = mint(&c3.seeds_of(&[0, 1]).with(&["--hot-child", "A:24"]));
    let (x0, x1) = (s1.child.unwrap(), s3.child.unwrap());
    assert_eq!((s2.child, x0, x1), (Some(0), 0, 1));
    let replacement = |c: Cr| {
        c.with(&[
            "--compromised",
            &s1.id,
            "--compromised",
            &s2.id,
            "--retire-child",
            &format!("A/24/{x0}"),
            "--retire-child",
            &format!("A/24/{x1}"),
        ])
    };
    let base = || {
        replacement(siblings(
            cr_hot(&core, &hot_template(), 2, 3),
            &[&s1, &s2, &s3],
        ))
    };
    // `create` asks whether S3, whose child fills no seat, is the owner's
    // own card: yes.
    let own = format!("yes\n{DEVICE}");
    let n = mint_in(&base(), &own);
    let xn = n.child.unwrap();
    assert!(xn > x1, "an index above every retired child");
    for id in [&s1.id, &s2.id] {
        has(
            &n.out,
            &format!("set {id} is compromised: never pass `--hot-on {id}`"),
        );
    }
    // Siblings, not bundle cards: the new card's bundle lists none of them.
    let also = also_scan(&core, &n.card);
    for id in [&s1.id, &s2.id, &s3.id] {
        assert!(!also.contains(&bundle_name(id)), "{also}");
    }
    // The control: given as `--bundle-card`, a compromised card is listed
    // for good.
    let mut bc = cr_hot(&core, &hot_template(), 2, 4);
    bc.sibling = vec![
        "--bundle-card".into(),
        s1.card.joined(),
        "--bundle-card".into(),
        s2.card.joined(),
        "--sibling".into(),
        s3.card.joined(),
    ];
    let listed = mint_in(&replacement(bc), &own);
    let also = also_scan(&core, &listed.card);
    for id in [&s1.id, &s2.id] {
        assert!(also.contains(&bundle_name(id)), "{also}");
    }
    // ... and no hint to pass `--hot-on` for any of them.
    lacks(&n.out, "to keep set");
    // `--hot-on` a compromised card is refused.
    let o = base().with(&["--hot-on", &s1.id]).run_in(&own);
    code(&o, 1);
    has(
        &o,
        &format!(
            "set {} is compromised: its hot child is the thief's key",
            s1.id
        ),
    );
    // On Core the new card's hot key is neither child of the device: they
    // fill no seat there, its own child fills the hot seat.
    let a = n.card.addr(&core, 0, 0, 0, &[]);
    core.fund(&a, 1.0);
    let (m, _) = n.card.for_spend(&core, 0, 0, &[]);
    watch(&core, "new", &[&m]);
    assert_eq!(
        signer(&core, "x", &[&m], &[child_of_a(x0), child_of_a(x1)]),
        0,
        "no child of the device fills a seat"
    );
    assert_eq!(
        signer(&core, "xn", &[&m], &[child_of_a(xn)]),
        2,
        "X′ fills the hot seat"
    );
}
````

````rust
#[test]
#[ignore = "needs bitcoind: scripts/regtest-spend/run.sh"]
fn m14_regtest_hot_lost_step3_new_set() {
    // §7a hot loss step (3), per shape (fold J slice J3): a successor of the
    // compromised card (`--supersedes`) replaces the hot seat with the next
    // child of the same parent (H-K: `--replace @2 --hot-child A:24`),
    // giving `--retire-child` for every other child on the lost device's
    // line and every card of another set that holds a child of the parent
    // as `--sibling`; the search takes an index strictly above each and
    // never takes X; a successor takes no `--hot-on`, and `create` refuses
    // `--hot-on` to a compromised card. (The command `mr lost-or-stolen`
    // prints for this, AT47, is run by `fj3_at47_hk_runs`; here the
    // successor's parts are §5d's, written out.)
    let Some(core) = Core::start("hot_lost_step3_new_set") else {
        return;
    };
    // The device held two children: 24/0 (S1's hot seat, X) and 24/1 (S3's
    // cheap wallet; S3, another set, is not compromised).
    let s1 = mint(&cr_hot(&core, &hot_template(), 2, 0).with(&["--first-hot-child", "A"]));
    let mut c3 = siblings(cr(&core, &oh_template()), &[&s1]);
    c3.seat_map_off = true;
    for j in 0..2 {
        c3.rounds.insert(j, 2);
    }
    let s3 = mint(&c3.seeds_of(&[0, 1]).with(&["--hot-child", "A:24"]));
    let (x0, x1) = (s1.child.unwrap(), s3.child.unwrap());
    assert_eq!((x0, x1), (0, 1));
    // The successor: S1's seats @0 and @1 carried at round 0 (their keys as
    // S1 was made with them), S1's consent flag `--small-delta`.
    let keys = cr_hot(&core, &hot_template(), 2, 0);
    let successor = |extra: &[&str]| {
        let mut a: Vec<String> = [
            "create",
            "--supersedes",
            &s1.card.joined(),
            "--no-other-addenda",
            "--replace",
            "@2",
            "--hot-child",
            "A:24",
            "--retire-child",
            &format!("A/24/{x1}"),
            "--sibling",
            &s3.card.joined(),
            "--network",
            "regtest",
        ]
        .iter()
        .map(|x| (*x).to_owned())
        .collect();
        a.extend(core.tip_args());
        a.push("--keys".into());
        a.push(format!("@0={}", keys.record(0)));
        a.push(format!("@1={}", keys.record(1)));
        a.extend(s1.card.seeds_args());
        a.extend(
            [
                "--role",
                "alice=creator:A",
                "--role",
                "bob=heir:B",
                "--small-delta",
            ]
            .iter()
            .map(|x| (*x).to_owned()),
        );
        a.extend(extra.iter().map(|x| (*x).to_owned()));
        a
    };
    // `create` asks whether S3, whose child fills no seat, is the owner's
    // own card: yes.
    let own = format!("yes\n{DEVICE}");
    let o = m13a_common::run_with_stdin(&successor(&[]), &own);
    code(&o, 0);
    let d1 = line_starting_out(&s1.out, "card digest: ");
    assert!(
        out(&o).lines().any(|l| l.starts_with("shape 0 (id ")
            && l.ends_with(&format!(": replaces shape 0 of card {d1}: sweep its funds"))),
        "AT9: the successor's shape 0 replaces S1's:\n{}",
        out(&o)
    );
    let xn: u32 = out(&o)
        .lines()
        .find_map(|l| {
            l.strip_prefix("hot child: child 24/")
                .and_then(|r| r.split(' ').next())
                .and_then(|n| n.parse().ok())
        })
        .expect("the successor's hot child");
    assert!(
        xn > x1 && xn != x0,
        "an index above every retired child, never X: {xn}"
    );
    let dn = line_starting_out(&o, "card digest: ");
    let n = RtCard::minted(&o, s1.card.seeds.clone());
    // A successor takes no `--hot-on`.
    let o = m13a_common::run_with_stdin(&successor(&["--hot-on", &s3.id]), &own);
    code(&o, 2);
    has(
        &o,
        "error: the argument '--supersedes <mr1>' cannot be used with '--hot-on <set-id>'",
    );
    lacks(&o, "card digest:");
    // `create` refuses `--hot-on` to a compromised card.
    let o = siblings(cr_hot(&core, &hot_template(), 2, 3), &[&s1, &s3])
        .with(&["--compromised", &s1.id, "--hot-on", &s1.id])
        .run_in(&own);
    code(&o, 1);
    has(
        &o,
        &format!(
            "set {} is compromised: its hot child is the thief's key",
            s1.id
        ),
    );
    // On Core the successor's hot key is neither child of the device: they
    // fill no seat there, its own child fills the hot seat.
    let a = n.addr(&core, 0, 0, 0, &["--kits-updated", &dn]);
    core.fund(&a, 1.0);
    let (m, _) = n.for_spend(&core, 0, 0, &[]);
    watch(&core, "new", &[&m]);
    assert_eq!(
        signer(&core, "x", &[&m], &[child_of_a(x0), child_of_a(x1)]),
        0,
        "no child of the device fills a seat"
    );
    assert_eq!(
        signer(&core, "xn", &[&m], &[child_of_a(xn)]),
        2,
        "X′ fills the hot seat"
    );
}
````

#### Edit R710: `crates/mr-cli/tests/m14_regtest.rs` (replace)

````rust
#[test]
#[ignore = "needs bitcoind: scripts/regtest-spend/run.sh"]
fn m14_regtest_hot_lost_step4() {
    // §7a hot loss step (4): sweep the rest of each compromised card into
    // the new set by the destination rule (destinations from `address` on
    // the new card), and keep the old card labelled compromised: its
    // `export` still scans X's accounts.
    let Some(core) = Core::start("hot_lost_step4") else {
        return;
    };
    let s1 = mint(&cr_hot(&core, &hot_template(), 2, 0).with(&["--first-hot-child", "A"]));
    let x = s1.child.unwrap();
    let a = s1.card.addr(&core, 0, 0, 0, &[]);
    let b = s1.card.addr(&core, 0, 0, 1, &["--change"]);
    core.fund(&a, 1.0);
    core.fund(&b, 1.0);
    let n = mint(
        &siblings(cr_hot(&core, &hot_template(), 2, 1), &[&s1]).with(&[
            "--compromised",
            &s1.id,
            "--retire-child",
            &format!("A/24/{x}"),
        ]),
    );
    // The destination: a member of the new set where a cold path is open.
    let dest = n.card.addr(&core, 0, 0, 0, &[]);
    let (m, o) = s1.card.for_spend(&core, 0, 0, &["--compromised"]);
    for l in mr_codec::handout::destination_rule() {
        has(&o, &l);
    }
    watch(&core, "relict", &[&m]);
    signer(&core, "owner_a", &[&m], &s1.card.seeds[..1]);
    sweep(
        &core,
        "relict",
        &[&m],
        &dest,
        &["owner_a"],
        Locks {
            fee_rate: Some(20.0),
            ..Locks::default()
        },
    )
    .expect("the rest of the compromised card");
    core.mine(1);
    assert!(core.balance_of(&dest) > 1.9);
    // The old card is kept: its export still scans X's accounts, and finds
    // nothing.
    let ex = s1.card.run(&core, "export", &["--no-child-discovery"]);
    code(&ex, 0);
    has(&ex, &format!("entry A/24/{x}:86:0"));
    assert_eq!(scan(&core, &export_descs(&ex)), 0.0);
}
````

````rust
#[test]
#[ignore = "needs bitcoind: scripts/regtest-spend/run.sh"]
fn m14_regtest_hot_lost_step4() {
    // §7a hot loss step (4), per shape (fold J slice J3): sweep the rest of
    // each compromised shape into the successor, by the destination rule
    // (its (b) names this card's successor), taking each destination from
    // `mr address` on the successor in the shape the successor reports as
    // replacing it (AT9), and keep the old card, still labelled
    // compromised: its `export` still scans X's accounts.
    let Some(core) = Core::start("hot_lost_step4") else {
        return;
    };
    let s1 = mint(&cr_hot(&core, &hot_template(), 2, 0).with(&["--first-hot-child", "A"]));
    let x = s1.child.unwrap();
    let a = s1.card.addr(&core, 0, 0, 0, &[]);
    let b = s1.card.addr(&core, 0, 0, 1, &["--change"]);
    core.fund(&a, 1.0);
    core.fund(&b, 1.0);
    // The successor (H-K, as step (3)'s; no other child was on the device).
    let made_with = cr_hot(&core, &hot_template(), 2, 0);
    let mut c: Vec<String> = [
        "create",
        "--supersedes",
        &s1.card.joined(),
        "--no-other-addenda",
        "--replace",
        "@2",
        "--hot-child",
        "A:24",
        "--no-other-cards-on-these-paths",
        "--network",
        "regtest",
    ]
    .iter()
    .map(|x| (*x).to_owned())
    .collect();
    c.extend(core.tip_args());
    c.push("--keys".into());
    c.push(format!("@0={}", made_with.record(0)));
    c.push(format!("@1={}", made_with.record(1)));
    c.extend(s1.card.seeds_args());
    c.extend(
        [
            "--role",
            "alice=creator:A",
            "--role",
            "bob=heir:B",
            "--small-delta",
        ]
        .iter()
        .map(|x| (*x).to_owned()),
    );
    let o = m13a_common::run_with_stdin(&c, DEVICE);
    code(&o, 0);
    let d1 = line_starting_out(&s1.out, "card digest: ");
    let at9 = out(&o)
        .lines()
        .find(|l| l.starts_with("shape 0 (id "))
        .expect("AT9")
        .to_owned();
    assert!(
        at9.ends_with(&format!(": replaces shape 0 of card {d1}: sweep its funds")),
        "AT9: {at9}"
    );
    let dn = line_starting_out(&o, "card digest: ");
    let n = RtCard::minted(&o, s1.card.seeds.clone());
    // The destination: `mr address` on the successor, in its shape 0 (the
    // shape AT9 says replaces S1's), its kits updated.
    let dest = n.addr(&core, 0, 0, 0, &["--shape", "0", "--kits-updated", &dn]);
    let (m, o) = s1.card.for_spend(&core, 0, 0, &["--compromised"]);
    has(
        &o,
        "  (b) a member of this card's successor (`mr lost-or-stolen`, given every item that is lost or stolen, prints its command), once it is in every kit, in a shape that replaces a swept one or a shape it carries over, where such a path is open (take it with `mr address` on the successor)",
    );
    watch(&core, "relict", &[&m]);
    signer(&core, "owner_a", &[&m], &s1.card.seeds[..1]);
    sweep(
        &core,
        "relict",
        &[&m],
        &dest,
        &["owner_a"],
        Locks {
            fee_rate: Some(20.0),
            ..Locks::default()
        },
    )
    .expect("the rest of the compromised shape");
    core.mine(1);
    assert!(core.balance_of(&dest) > 1.9);
    // The old card is kept: its export still scans X's accounts, and finds
    // nothing.
    let ex = s1.card.run(&core, "export", &["--no-child-discovery"]);
    code(&ex, 0);
    has(&ex, &format!("entry A/24/{x}:86:0"));
    assert_eq!(scan(&core, &export_descs(&ex)), 0.0);
}
````

#### Edit E700: `design/TRACE_mr_v0_1.md` (replace)

````
| §7a | L9100 | "**No row of a compromised card is a destination**" | incl. hot-off rows | P | M11 | m11_address_compromised_hot_off_row_refused |  |
````

````
| §7a | L32225 | "A row that switches the hot path `off` is no destination either" | (§7a rewritten per shape by fold J slice J3) `address --compromised` refuses a row that switches the hot path `off`, whatever consents are given (its refusals unchanged, §5f *The hot-device recipe per shape*); without `--compromised` the same row hands out | P | M11 | m11_address_compromised_hot_off_row_refused |  |
````

#### Edit E701: `design/TRACE_mr_v0_1.md` (replace)

````
| §7a | L9112 | "(1) At once, sweep every UTXO of each compromised card whose hot path is open for it" | step (1): any open path, X re-derived, high fee + RBF | V | M14 | m14_regtest_hot_lost_step1_race |  |
````

````
| §7a | L32232 | "(1) At once, sweep every UTXO of each compromised shape whose hot path is open for it" | step (1), per shape (fold J slice J3): every UTXO of the compromised shape (the card's one shape uses the hot seat), by any path open now (a cold path where one is open, else the hot path with X re-derived from its parent), high fee + RBF, to the waypoint (c) | V | M14 | m14_regtest_hot_lost_step1_race |  |
````

#### Edit E702: `design/TRACE_mr_v0_1.md` (replace)

````
| §7a | L9166 | "(3) Move to a new set (above) giving **every compromised card** with `--compromised <id>`" | step (3): `--compromised` + `--sibling`, `--retire-child` every device child, newest card; no `--hot-on` | V | M14 | m14_regtest_hot_lost_step3_new_set |  |
````

````
| §7a | L32305 | "so the search takes an index strictly above each and never takes X" | step (3), per shape (fold J slice J3): a successor of the compromised card (`--supersedes`; H-K, `--replace @2 --hot-child A:24`) with `--retire-child` for the device's other child and the other set's card holding a child of A as `--sibling`: exit 0, AT9 (its shape 0 replaces the old card's), its hot child's index above every retired child and never X's; the same with `--hot-on` added: exit 2, clap's "the argument '--supersedes <mr1>' cannot be used with '--hot-on <set-id>'" (a successor takes no `--hot-on`); a new card given `--compromised` and `--hot-on` that card: exit 1, "set <id> is compromised: its hot child is the thief's key"; on Core no child of the device fills a seat of the successor and its own child fills the hot seat (the command `mr lost-or-stolen` prints for it, AT47, is run by `fj3_at47_hk_runs`) | V | M14 | m14_regtest_hot_lost_step3_new_set |  |
````

#### Edit E703: `design/TRACE_mr_v0_1.md` (replace)

````
| §7a | L9190 | "(4) Sweep the rest of each compromised card into the new set" | step (4) | V | M14 | m14_regtest_hot_lost_step4 |  |
````

````
| §7a | L32313 | "(4) Sweep the rest of each compromised shape into the successor, by the destination rule above" | step (4), per shape (fold J slice J3): the successor's AT9 names its shape 0 as replacing the old card's; `member --for-spend --compromised` on the old card prints the destination rule's (b) naming this card's successor; the funds swept to `mr address` on the successor in that shape (`--kits-updated` its digest); the old card's `export` still scans X's account | V | M14 | m14_regtest_hot_lost_step4 |  |
````

#### Edit E704: `design/TRACE_mr_v0_1.md` (replace)

````
| §7a | L11137 | "(each also as `--sibling`, not `--bundle-card`," | (E51 item 6, review r1-I-1) `--compromised` naming no given card is refused naming `--sibling` and what `--bundle-card` would do: "… give set <id> as `--sibling` too (§7a step (3); `--bundle-card` would also list it on this card's bundle for good, §3)" | P | JF | jf6_create_compromised_not_given_names_sibling |  |
````

````
| §7a | L32204 | "`--compromised <id>` to every `mr create` or `mr upgrade` with `--hot-child` given it (as `--sibling`)" | (E51 item 6, review r1-I-1; §7a's label, rewritten per shape by fold J slice J3) `--compromised` naming no given card is refused naming `--sibling` and what `--bundle-card` would do: "… give set <id> as `--sibling` too (§7a step (3); `--bundle-card` would also list it on this card's bundle for good, §3)" | P | JF | jf6_create_compromised_not_given_names_sibling |  |
````

#### Edit E705: `design/TRACE_mr_v0_1.md` (replace)

````
| §5e | L22163 | "the new card keeps a root-made seat other than `@<h>`" | (produced by §5e *The move check T21 on a later card* and *The successor's root rehearsal line*, every root-made seat privacy-replaced; owner 2026-10-14, r1 open Q1's sibling) RSp: exit 0; stdout holds "seat @0: letter B kept, round 1: a new key from the same seed (privacy replacement)" and "seat @1: letter D kept, round 1: a new key from the same seed (privacy replacement)" (AT77) and, right before "1. Engrave this successor …", AT28 exactly as `fj2_t21_at28_addendum`'s text with `<RSp's strings> --card <RN's strings>` in place of `<RA's strings> --card <RN's strings>` ("any of letters B and D"); (run what you print) that command, stdin FX1: exit 0, "letter B: matched" and "letter D: matched"; Alice's kit notes (creator:B,D) end with the rehearsal line in `fj2_t21_rehearsal_line_successor`'s form holding "typing in turn each root plate of this set that made any of letters B and D ("; Bob's kit (heir:D) has no such line; run with MR1_CARD = RSp's strings, stdin FX1: exit 0 | O | FJ2 | fj2_t21_at28_privacy_only | |
````

````
| §5e | L22163 | "the new card keeps a root-made seat other than `@<h>`" | (produced by §5e *The move check T21 on a later card* and *The successor's root rehearsal line*, every root-made seat privacy-replaced; owner 2026-10-14, r1 open Q1's sibling) RSp: exit 0; stdout holds "seat @0: letter B kept, round 1: a new key from the same seed (privacy replacement)" and "seat @1: letter D kept, round 1: a new key from the same seed (privacy replacement)" (AT77) and, right before "1. Engrave this successor …", AT28 exactly as `fj2_t21_at28_addendum`'s text with `<RSp's strings> --card <RN's strings>` in place of `<RA's strings> --card <RN's strings>` ("any of letters B and D"); (run what you print) that command, stdin FX1: exit 0, "letter B: matched" and "letter D: matched"; Alice's kit notes (creator:B,D) end with the rehearsal line in `fj2_t21_rehearsal_line_successor`'s form holding "typing in turn each root plate of this set that made any of letters B and D (" (then AT72 and AT73, last: fold J slice J3, §5f *Kit notes*, appends them after every line today's rules print); Bob's kit (heir:D) has no such line; run with MR1_CARD = RSp's strings, stdin FX1: exit 0 | O | FJ2 | fj2_t21_at28_privacy_only | |
````

#### Edit E706: `design/TRACE_mr_v0_1.md` (replace)

````
| §5e | L22216 | "typing in turn each root plate of this set that made any of letters <kept root letters> (the lines" | (produced by §5e *The successor's root rehearsal line*; owner 2026-10-14, r1 open Q2 A) RS: Alice's kit notes (creator:B) end with "rehearse yearly, on the offline computer: `mr child --check --network testnet MR1_CARD`, typing in turn each root plate of this set that made letter B (the lines \"root … made letters …\" in the kit notes of the first card and of each successor made with `--root -` say which root made which; one run per plate, each its ms1 string at the prompt and that root's passphrase from memory, none if it has none), each run must exit 0 …"; Bob's kit (heir:H) has no such line; RA's and RBR's kits have none of this form (RBR prints today's first-card line for its root 1); run with MR1_CARD = RS's strings, stdin FX1: exit 0 | O | FJ2 | fj2_t21_rehearsal_line_successor | |
````

````
| §5e | L22216 | "typing in turn each root plate of this set that made any of letters <kept root letters> (the lines" | (produced by §5e *The successor's root rehearsal line*; owner 2026-10-14, r1 open Q2 A) RS: Alice's kit notes (creator:B) end with "rehearse yearly, on the offline computer: `mr child --check --network testnet MR1_CARD`, typing in turn each root plate of this set that made letter B (the lines \"root … made letters …\" in the kit notes of the first card and of each successor made with `--root -` say which root made which; one run per plate, each its ms1 string at the prompt and that root's passphrase from memory, none if it has none), each run must exit 0 …" (then AT72 and AT73, last: fold J slice J3, §5f *Kit notes*, appends them after every line today's rules print); Bob's kit (heir:H) has no such line; RA's and RBR's kits have none of this form (RBR prints today's first-card line for its root 1); run with MR1_CARD = RS's strings, stdin FX1: exit 0 | O | FJ2 | fj2_t21_rehearsal_line_successor | |
````

#### Edit E707: `design/TRACE_mr_v0_1.md` (replace)

````
| §5e | L22163 | "once per such plate, typing that plate at its prompt; each run must pass" | (produced by §5e *The move check T21 on a later card* and *The successor's root rehearsal line*, two roots both kept; review r1 I3; owner 2026-10-14, r1 open Q2 A) RJS: exit 0; its AT28 is exactly `fj2_t21_at28_addendum`'s text with "any of letters C, D, E, F, G and H" (B's seat is seed-replaced) and `<RJS's strings> --card <RJ's strings>`; (run what you print) that command with stdin FX3: exit 0, "letter B: replaced on this card", "letter C: matched", "letter D: matched", "letter G: matched", "letter H: matched"; with stdin FX4: exit 0, "letter E: matched", "letter F: matched"; Alice's kit notes end with the rehearsal line holding "typing in turn each root plate of this set that made any of letters C, D, E, F, G and H ("; run with MR1_CARD RJS's strings, once with stdin FX3 and once with stdin FX4: each exit 0 | O | FJ2 | fj2_t21_two_roots | |
````

````
| §5e | L22163 | "once per such plate, typing that plate at its prompt; each run must pass" | (produced by §5e *The move check T21 on a later card* and *The successor's root rehearsal line*, two roots both kept; review r1 I3; owner 2026-10-14, r1 open Q2 A) RJS: exit 0; its AT28 is exactly `fj2_t21_at28_addendum`'s text with "any of letters C, D, E, F, G and H" (B's seat is seed-replaced) and `<RJS's strings> --card <RJ's strings>`; (run what you print) that command with stdin FX3: exit 0, "letter B: replaced on this card", "letter C: matched", "letter D: matched", "letter G: matched", "letter H: matched"; with stdin FX4: exit 0, "letter E: matched", "letter F: matched"; Alice's kit notes end with the rehearsal line holding "typing in turn each root plate of this set that made any of letters C, D, E, F, G and H (" (then AT72 and AT73, last: fold J slice J3, §5f *Kit notes*, appends them after every line today's rules print); run with MR1_CARD RJS's strings, once with stdin FX3 and once with stdin FX4: each exit 0 | O | FJ2 | fj2_t21_two_roots | |
````

#### Edit E708: `design/TRACE_mr_v0_1.md` (replace)

````
| §5e | L22185 | "none of whose letters is among them is not named" | (produced by §5e *The move check T21 on a later card* and *The successor's root rehearsal line*, one root's seats all seed-replaced; owner 2026-10-14, r1 open Q2 A) RJS2: exit 0; its AT28 is exactly `fj2_t21_at28_addendum`'s text with "any of letters B, C, D, G and H" (E and F are seed-replaced, so root 2's plate is not named) and `<RJS2's strings> --card <RJ's strings>`; (run what you print) that command with stdin FX3: exit 0, "letter B: matched", "letter C: matched", "letter D: matched", "letter G: matched", "letter H: matched"; (why root 2 is not named) the same command with stdin FX4: exit 1, stdout holds "letter E: replaced on this card" and "letter F: replaced on this card", no line ending ": matched", no T23 and no "is on no seat of this card" (AT27 unchanged); Alice's kit notes end with the rehearsal line holding "typing in turn each root plate of this set that made any of letters B, C, D, G and H ("; run with MR1_CARD RJS2's strings, stdin FX3: exit 0 | O | FJ2 | fj2_t21_unused_root_plate | |
````

````
| §5e | L22185 | "none of whose letters is among them is not named" | (produced by §5e *The move check T21 on a later card* and *The successor's root rehearsal line*, one root's seats all seed-replaced; owner 2026-10-14, r1 open Q2 A) RJS2: exit 0; its AT28 is exactly `fj2_t21_at28_addendum`'s text with "any of letters B, C, D, G and H" (E and F are seed-replaced, so root 2's plate is not named) and `<RJS2's strings> --card <RJ's strings>`; (run what you print) that command with stdin FX3: exit 0, "letter B: matched", "letter C: matched", "letter D: matched", "letter G: matched", "letter H: matched"; (why root 2 is not named) the same command with stdin FX4: exit 1, stdout holds "letter E: replaced on this card" and "letter F: replaced on this card", no line ending ": matched", no T23 and no "is on no seat of this card" (AT27 unchanged); Alice's kit notes end with the rehearsal line holding "typing in turn each root plate of this set that made any of letters B, C, D, G and H (" (then AT72 and AT73, last: fold J slice J3, §5f *Kit notes*, appends them after every line today's rules print); run with MR1_CARD RJS2's strings, stdin FX3: exit 0 | O | FJ2 | fj2_t21_unused_root_plate | |
````

#### Edit E709: `scripts/trace-quote-allowlist.txt` (delete)

````
["jf6_create_compromised_not_given_names_sibling", "(each also as --sibling, not --bundle-card"]
````

#### Edit E710: `scripts/trace-quote-allowlist.txt` (delete)

````
["m11_address_compromised_hot_off_row_refused", "No row of a compromised card is a destination"]
````

#### Edit E711: `scripts/trace-quote-allowlist.txt` (delete)

````
["m14_regtest_hot_lost_step1_race", "(1) At once, sweep every UTXO of each compromised card whose hot path is open for it"]
````

#### Edit E712: `scripts/trace-quote-allowlist.txt` (delete)

````
["m14_regtest_hot_lost_step3_new_set", "(3) Move to a new set (above) giving every compromised card with --compromised <id>"]
````

#### Edit E713: `scripts/trace-quote-allowlist.txt` (delete)

````
["m14_regtest_hot_lost_step4", "(4) Sweep the rest of each compromised card into the new set"]
````
