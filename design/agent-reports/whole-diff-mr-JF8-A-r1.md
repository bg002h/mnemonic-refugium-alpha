C=1 I=0 M=3 N=3

# Whole-diff review: JF8 Part A (R8-1, R8-11), round 1

Scope: refugium 3d30e1e3..3a2036ea (RED e2ba061a, GREEN df1ded6d, docs 399f105c, report 3a2036ea) and toolkit cf6284af (`45-mr.md`). Reviewed in worktree `mnemonic-refugium-review-jf8a`, detached at 3a2036ea. Every probe ran in a `git archive` copy under a scratch target dir. All of it has been deleted. The worktree is clean (`git status` shows 0 lines).

## Critical

### C-1. With seeds and no `--seat-map`, `mr`'s own kit plates bound by their stored number are told to re-mint "where bound". That is the branch swap. The right rebind is forbidden by name, and the resulting card mints and passes `verify`.

- **Where:**
  - `crates/mr-cli/src/create/platelead.rs:243-251`: the `bound_here` and `not_rebind` arm, taken whenever no seat map names the seed's letter.
  - `platelead.rs:92-98` and `:255-261`: when every plate is seed-named, the lead drops the kit cause altogether (`text::seeded`).
  - The manual, toolkit cf6284af `45-mr.md:2570` ("with no seat map, at the typed number it is bound to … a kit rebind … is refused by name").
- **The input.** This is R7-18's case, J2 r7 N2: the creator binds `mr`'s kit plates by the stored number their kit line leads with. The creator also gives every holder's seed, as J2's workflow does (`repro8.sh` passes `--seeds "$(cat seedsc.txt)"`). There is no seat map.
- **Reproduced** with a throwaway row appended to a copy of `jf8_items.rs`. It used the file's own `j2()`, `j2_plates()` and `with_keys()`; the full card and kit come from `j2().seeds_of(&[0,1,2,3,4])`, then `seat_map_off = true`.
  - Step 1: bind each kit plate `@i=` by its stored seat i. `create` exits 1. Every line asserts the wrong seat, and every line forbids the right fix. For example:
    > typed @4 (stored @3): plate 5 is at m/270028'/1'/4', not at this seat's path m/270028'/1'/3'; it is the plate of heidi (letter D), whose seed is given, which seats heidi at typed @4 as bound: re-mint it at m/270028'/1'/3'; not `@3=`: that would seat heidi (letter D) at typed @3, the seat bound to the plate of victor (letter E)
    - Heidi's seat is typed @3, `after(1300000)`. The `@3=` that the line forbids is exactly R7-18's correct rebind.
    - The lead reads "a given seed names each plate's holder, and each line says where that seats them". It no longer mentions the kit cause.
  - Step 2: follow the printed instruction. Each holder's plate is re-minted at the stored path of the seat it was bound to and bound the same way. `create` exits 0 with a different card (set id `cac263d342fde5c9`, not the right card). Heidi now sits alone after `older(52560)`, and victor holds `after(1300000)`. All three co-signers are permuted as well.
  - Step 3: `mr verify <that card> --seeds <all five>` exits 0 and prints "verify: passed". It shows `seed 4 → seat @3` (heidi in stored @3, the `older` branch), with every seat "confirmed by the Fingerprints TLV".
- **Partial seeds give the same result.**
  - With only the heirs' seeds (`seeds_of(&[3,4])`): the lead still names the kit cause ("if they are the kit plates `mr` printed … bind each by the typed number its line names"). Both heir lines contradict it with "which seats heidi at typed @4 as bound: re-mint …; not `@3=` …".
  - With only heidi's seed: heidi's line prescribes the swap, and victor's line gives the correct kit clause.
- **Why it is Critical.**
  - `mr`'s own text prescribes a wrong-branch card, and that card then passes `verify`.
  - It is a regression this diff introduced. Before df1ded6d, R7-18's lead was correct for exactly this input, seeds or not. FIXLIST rated R8-1 Important for the mirror case, a lead that merely offered the wrong rebind. This text goes further: it asserts the wrong seat as fact ("which seats heidi at typed @4") and refuses the right binding by name.
- **The implementer flagged the risk** (build report "Limit of (a) without a seat map"; E58 L12610ff). But:
  - E58 calls it a "limit" that "the creator can see".
  - FOLLOWUPS L858 marks R8-1 "resolved".
  - No row covers kit plates with seeds and no seat map. Every kit row in `jf8_items.rs` gives `--seat-map`. R7-18's re-pinned row gives no seeds.
- **Nothing in the run tells the two causes apart without a seat map.** Roles give name → letter and a kind, and both heirs are `heir`. The plates carry the same stub. So the seed proves whose key a plate is, never whose seat.
- **Fix direction:**
  - Without `--seat-map` (or `--word1`), a seed-named line must not claim a seat or forbid a rebind.
  - Either name both readings with the holder ("if heidi's seat is typed @3, … bind it `@3=`; if it is typed @4, re-mint it at …"), or refuse with "give `--seat-map` to seat seed-named plates".
  - Keep the kit cause in the lead whenever no map ties letters to seats.
  - Add a row: kit plates bound by stored number, all seeds, no map. It should assert no swap is prescribed and that `not \`@3=\`` is absent.

## Important

None.

## Minor

### M-1. The claim that `far_delays`' swap "cannot be killed by any row" is false. The site has no row.

- **Where the claim is made:** build report `jf8-A-build.md:72`, `:140`, `:176`; E58 L12660-12665; FOLLOWUPS L858 ("unreachable past E_0 at `create`").
- **The claim holds only at `create`.** `writer_policy` (guard.rs:651-664) refuses `SlotEndsBeforeReceivable` before `policy::guards` runs `far_lock_verdict`, and that function visits only epoch 0 and the first receivable epoch. I confirmed this by reading the code.
- **But `guard::far_delays` is `pub`,** and a codec row already calls it directly (`m9_guard_far_lock_tstar`). So a library row kills the mutant.
- **Probe:** a codec row on jf8_codec's `TIME_CARD` with row `keep keep off` calls `guard::far_delays(&ev, e0 + 1, 1, tip, lead, false)` (e0 = 6).
  - GREEN gives `Ok([])`.
  - With guard.rs:2090 reverted to `member_paths(e, 0)`, it gives `Err(InvalidMember { epoch: 7, slot: 0 })`.
- **Fix:** add that row and correct the three texts.

### M-2. The lock-up window past E_0 is pinned only by "not `Err`".

- **The only row that kills the `lockup_window` mutant** (guard.rs:1909; I re-ran it: 1 of 72 filtered rows fails) is `pe_sweep_returns_the_first_error_in_epoch_order`.
- **Its re-pin asserts only `r.is_ok()`** for the reorder, open and lock-up sweeps (`crates/mr-codec/tests/pe_items.rs:343`, `:347`, `:356`). The row name still says "first error", and the row now pins no verdict.
- **Failure scenario:** a later change makes `lockup_window` return an empty `Vec` past E_0 (for example, an `is_lockless` misread on an out-of-range reference path). A lock-up row whose short window falls past E_0 would then mint without `--lockup-no-window`, and no row would fail.
- **Fix:** add a row that asserts the lock-up verdict, Pass or Refuse with its epochs, on a lock-up row that outlives slot 0. Also consider renaming the pe row, or noting in TRACE that its name overstates.

### M-3. The manual says the kit rebind into another seed-named holder's seat "is refused by name". That rebind run mints.

- **Where:** toolkit cf6284af `45-mr.md:2570` ("a kit rebind that would seat the holder where another seed-named holder's plate is bound is refused by name"); the same wording appears at E58 L12604 ("is refused, naming both").
- **What actually happens:** the "refusal" is a clause inside a refusal that has already fired. If the user then runs the rebind, every key is on its path and `create` exits 0. I reproduced this with J2's `repro8.sh N1` second run: heidi lands in `older(52560)`, and nothing warns.
- **Mitigation:** the same paragraph later says such a run "carries nothing that tells a swap from a right card", so this is Minor and not a "refusal that does not refuse".
- **Fix:** say "is named as wrong", not "refused".

## Nit

- **N-1.** `platelead.rs:147-152` (`map_elsewhere`): "bind it `@{jx}=`, at that seat's path {path}". The plate is not at that path, so binding it as told leaves it off its path and the run is refused again. It should read "re-mint it at {path} and bind it `@{jx}=`". Found by reading the code; not reproduced.
- **N-2.** The swapped rebind run (J2 N1 run 2) prints its role table by letter only ("@3 (typed @4): letter A, …: alone after `older(52560)`"), even though `--role heidi=heir:A` names the holder. Naming the holder there would make the undetectable swap visible to the creator at no cost. This is about (i). I agree the swap cannot be detected from the run without a seat map: roles give only name, letter and kind; both heirs are `heir`; and the plates share a stub.
- **N-3.** `describe.rs:669-672`: the "(lowered: … at slot 0)" note goes silent past E_0, while the R8-11 ruling makes every other comparison continue. E58 already lists this as a spec-thread item; recorded here only so it is not lost.

## Verified

- **Full suite** (`cargo nextest run --locked`, on 3a2036ea): 3162 run, 3162 passed, 31 skipped. `cargo clippy --locked --all-targets -- -D warnings`: clean. `cargo fmt --check`: clean.
- **TRACE.** The JF8 Part A rows by exact name (`test(/(^|::)ROW$/)`, all 12 OR-ed): 12 run, 12 passed.
  - The 12 row names in TRACE's JF8 section equal the 12 `jf8_r8_*` test fns: `diff` of the sorted lists is empty. That is 11 CLI rows plus 1 codec row, and both files are listed in their `all.rs`.
  - The summary table, checked by script: every row's columns sum to its Rows, and the columns sum to the Total, 2484 (P 880).
- **RED at e2ba061a** (separate `git archive` copy, own target dir): exactly the 8 rows the report names fail. Each fails at its own assertion: the lead texts at jf8_items.rs:116/141/174/203/227, and the R8-11 exit-code and text assertions at :259/:273/:313. `jf7_r7_18_*` and the three re-pinned pe/gs rows pass at RED, as expected.
- **R7-18 re-pin, not weakened.** It drops the old unqualified-lead assertion. It adds the qualified lead and a per-line "re-mint …; if it is `mr`'s kit plate, bind it `@3=`". It keeps `!export each key` and keeps "the rebind mints the same card".
- **R8-1 holder-minted case** (J2 N1 with `MR`/`MK` repointed; mk 0.13.0): with all seeds, every line says re-mint where bound and forbids the swap, which is correct for that case. I also probed heidi only, the heirs only, the co-signers only, and heidi with a map; each was correct for holder-minted plates. With `--seat-map`, kit plates get the correct `bind it @j=`, both with all seeds and with the heirs' seeds only.
- **(b) refuses no correct run.** `PlateLead` is built under the same condition that already refused before (`typed_path.len() == off_path.len() && typed_path_plates`). It is always returned as `Err` after `seedrun::read`, and nothing between reads the partial `cold_inputs`. The `upgrade` path returns `None`.
- **R8-11.**
  - `reference_paths` skips only the `afters_in_range` check. Lock values stay `i64`, unclamped above range (`Skeleton::at`, `after_fields` raises only to the minimum). So an out-of-range slot-0 lock can only be later, never wrapped.
  - `handout_range` takes `min(member, slot0)`, so a huge reference lock cannot widen or shrink the member's range.
  - The swept range is `row_range` → E_s (no slot-0 cap), and `open_somewhere` covers 0..E_s.
  - No `member_paths(e, 0)` is left in the guard or hand-out comparisons. `describe.rs` is the only exception (N-3); `kits.rs` and `upgrade.rs` read epochs ≤ E_0 or 0.
  - `repro8.sh N2` mints with `--check-all-epochs`, and `address` and `member --epoch 7613 --slot 1` hand out. On the r811 time card (via the CLI): `keep keep off` mints with "open: no" twice.
  - The verdicts continue past E_0. `keep keep shift:-1`, `keep off shift:-1` and `keep shift:-2 off` read "open: yes", the same as at epoch 0. `keep keep to-wait:4320` is refused for reorder over "epochs 0-7" (E_0 = 6, E_s = 7). I found nothing accepted that member-validity of slot s would refuse, since `member_paths(e, s)` still range-checks.
  - Per-site mutants re-run: `lockup_window` is killed only by `pe_sweep_…` (M-2), and `early_lines` only by `jf8_r8_11_consented_own_wallet_…`. Both match the report. `far_delays` is killable (M-1).
- **Texts in one place.** All of R8-1's new printed text is in `platelead.rs` `text`. The `head` and `map` strings are the pre-existing seat_keys formats.
- **Manual and binary agree.** The new paragraph's quoted lead and line forms match the binary's output. `make lint` (MR_BIN = this tree's `mr`): markdownlint 0 errors and no `mr` flag-coverage failures. Its only FAILs were `mnemonic` subcommands, because my archive had no toolkit binary.
  - The added lines contain no bare `<x>` in prose.
  - No double-backtick span ends in a backtick without a space. There is one ``… bind it `@4=` `` span, the pre-existing pattern; it renders.
- **E58 / FOLLOWUPS honesty.** R8-11's account is accurate. R8-1's account discloses the no-seat-map limit, but understates it: it does not say that the correct kit rebind is named as wrong (C-1), and it marks R8-1 resolved.
