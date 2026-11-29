# REVIEW mr1 r91: re-check of the r90 fix round

**Counts: 0 Critical / 0 Important / 1 Minor / 3 Nit**

Reviewer: independent reviewer (r91). Date 2026-10-04. Subject: the uncommitted
`design/SPEC_refugium_mr1.md` and `FOLD-e50-e52.md` ("Review r90 dispositions").
Build: `origin/claude/project-thread-o0042a` (65f45c0), read with `git show`/`git grep`.

## Verdict

All 12 r90 findings are folded and none introduces an Important. Each fix matches
the build where the spec quotes it. One Minor (step (4)'s `…` placement) and three
Nits remain. The heir-file folder, dangling-link, socket and other-user texts match
`export.rs` `heir_plan` and `heir_check` word for word.

## Re-check of each r90 finding

| Finding | Verdict |
|---|---|
| M-1 | Correct. §7 L9444-9448 lists `create`, `upgrade`, `current`, `address`, `member` without `--for-spend`; `export` warns (build `export.rs` L656 `TipMode::WarnOnly`, `impossible_tip` undates); `member --for-spend` runs no check (`handout.rs` L40). Consistent with L9430-9435 and with "`decode`, `verify` and `member --for-spend` never run it". |
| M-2 | Correct in §5c (b) L6773-6775, `verify` L11060-11062, `member` L11179. §5c's ordered bullet (L7008-7013, hot parent refused before "a letter no seat uses is never refused" L7028) rescues the one unqualified phrase by order; acceptable. |
| M-3 (author decision) | Correct and consistent with the build (details below). |
| M-4 | Correct. `member.rs` L424 `a.card.join(" ")`; `GroupsSplit` exists (`chunked.rs` L457, `error.rs` L2480). Build impact (11) is added and listed in (7)'s lockstep list. |
| M-5 | Correct. Q41 (L13420-13431) now says only "recorded in the errata only after it ... whether the card showed it is not recorded". §5c L7058 and the status say "recorded after the 10:28 ruling". |
| M-6 | Fixed in kind, but see M-1 below (placement). |
| N-1 | Fixed in form, but see N-1 below (still a forward reference). |
| N-2 | Correct (L9367-9368 carries the `--next` stems qualifier; L9372-9374 "therefore ... exactly when the run did"). |
| N-3 | Correct against the build: `main.rs` L43 `default_value = "main"`; `create.rs` L1316 `network.check_mint_allowed()?` first. See N-2 below for one phrase. |
| N-4 | Correct ("the build's way of enforcing §9 Q35's rule", L9337-9340 and status). |
| N-5 | Correct (L9372-9374, L9490-9493, L6940-6946). |
| N-6 | Correct (§7a L12620-12623, Q42 L13439-13441, Build impact (9)). |

### Heir-file passage (L12220-12255), checked against `export.rs`

- Folder text (`heir_plan`, Folder): "the `--heir-file` path is a folder: give a file's path with `--heir-file`" matches.
- Dangling link text (DanglingLink): "the `--heir-file` path is a symbolic link to nothing: give the file's own path with `--heir-file`" matches.
- Socket text matches. Another user's regular file text matches.
- "its path is in no folder that exists ..." (`heir_check`) matches, and is now attributed only to a path whose folder is missing.
- Behaviour: `HeirKind::Special` (FIFO or device) goes to `WriteThrough`, never chmod'ed or truncated; `Replace` only for the user's own regular file; every socket refused. The "no reader waits at the write" restoration is right (`WriteThrough` opens blocking). `/dev/stdout` follows its target (`std::fs::metadata` follows links).
- The only build change in this passage is another user's FIFO (the build writes any FIFO through). Build impact (10) says exactly that.

## Minor

### M-1. §7a step (4): the `…` is not where the build puts the consent flags (and `--compromised`)

L12568-12574 (r90 M-6 fix):

> (4) the `mr member <the card's strings> --network <net> --epoch <e> --slot <s> --for-spend --as policy --height <h> --time <t> …` run for the signers, every value shown filled in by `mr`, the `…` being the run's consent flags and, as in (1), `--keys MK1_PLATES` or `--seeds SEEDS`

In the build, `RecipeCall.head` is `mr member <card> --network N --epoch E --slot S --for-spend[ --compromised][consent flags]`, and `--as policy` is inserted after it, then `tail` = `--height H --time T[ --keys MK1_PLATES][ --seeds SEEDS]` (`member.rs` L409-429, `consent_flags` L479-497; `handout.rs` L803-804, L833; the test at `jf2_items.rs` L3708 shows `... --for-spend --as policy {tip} --seeds SEEDS`). So the consent flags and `--compromised` come between `--for-spend` and `--as policy`, and only the keys flags come after `--time`. As written, `…` after `--time <t>` puts the consent flags in the wrong place, and `--compromised` is not mentioned. The r90 proposed fix had the same slip. Flag order does not change the run, so no funds risk; a port would still print a different string than the spec shows.

**Fix:** "`… --for-spend [the run's `--compromised` and consent flags] --as policy --height <h> --time <t> [--keys MK1_PLATES] [--seeds SEEDS]`, as (1)'s rerun, every value shown filled in by `mr`, `MK1_PLATES` and `SEEDS` being capitals the reader fills in".

## Nit

### N-1. "r91 below" is a dangling forward reference again

Status entry, L3058: "all folded; r91 below;". Nothing about r91 is below (the same defect as r90 N-1, now reworded). **Fix:** "r91 pending" (or drop it until r91 is folded).

### N-2. "the default is mainnet again" against "the build's default being `main` whatever Pr's state"

L9347-9352 says `create`/`upgrade` default to `main` "whatever Pr's state", while L9366-9367 says "Once Pr is registered the default is mainnet again, with no refusal". The first sentence makes mainnet the default throughout. What changes at registration is only that the default stops being refused or read as "not given". **Fix:** "Once Pr is registered a run on the default mainnet is neither refused nor read as 'not given'".

### N-3. Another user's FIFO is refused with a text that says "file"

L12239-12242 reuses the regular-file text ("a file of another user: ... `mr` does not take another user's file over") for a FIFO. It is accurate enough and the author chose it deliberately; a reader running `--heir-file` at a FIFO may find "file" odd. Optional: have the build's message say "file or FIFO". No change needed otherwise.
