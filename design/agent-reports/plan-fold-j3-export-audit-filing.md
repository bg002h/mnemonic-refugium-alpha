# J3 export-audit filing

Filed FOLLOWUPS entry `mr-fold-j3-cross-verb-local-seat-audit` (commit 13d0522b), right after `mr-fold-j3-r4-heir-page-destination`.
Source: `design/agent-reports/plan-fold-j3-mustdecide-opus.md`, "Outside the three questions" (export labels, `export.rs` L923-931, measured on RV), at commit 7e5091f2.
Owner ruling: Brian, 2026-10-16, "I accept recommendations": J3 takes the audit.
Audit scope as the report names it: `export` labels, `address` `single_key_lines` (address.rs L244, unmeasured), `create` per-shape lines (create.rs L1044-1046).
Also added the slug to the `mr-fold-j3-build` "Freeze (r4)" line.
Owning phase J3 plan, status open, tier v0.1-blocker.
Checks: `python3 scripts/trace-quote-check.py` exit 0 (0 new, 194 allowlisted, 0 stale); `git diff --stat`: design/FOLLOWUPS.md only.
