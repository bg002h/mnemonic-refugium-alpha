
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
