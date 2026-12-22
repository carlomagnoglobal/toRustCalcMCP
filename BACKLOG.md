# Backlog

Last updated: 2026-12-22. Goal: pass the upstream `calc` tests in `tests/upstream/`.

## Where things stand

- Upstream: **1,291 of 3,753** pass in release, 2,460 fail, 2 are skipped.
- Debug baseline (`tests/upstream/passing.txt`): 1,289 cases (slow passes are left out).
- `cargo test`, clippy and fmt were clean on 2026-12-22.
- Work is on branch `upstream-tests-and-parser`, not pushed or merged.

## Start here

1. Refresh the failure list:
   `cargo test --release --test upstream_regress` writes
   `target/upstream_failures.tsv`.
2. Diagnose "result is not 1" (517 cases): these run but give a different answer.
   `calc -p` is installed and is the reference for expected values.

## Next, in order

| # | Task | Where | Cases now failing | Done when |
|---|------|-------|-------------------|-----------|
| 1 | Triage "result is not 1" | anywhere | 517 | causes listed here |
| 2 | Triage "not a number" | `eval.rs`, `builtins.rs` | 318 | causes listed here |
| 3 | Optional arguments of builtins (`randbit(n)`, `quomod` with 5) | `builtins.rs` | 28 for `randbit`, more likely | signatures match `calc help <name>` |
| 4 | `undefine`, chained `++++x` (increments only once) | `parser.rs`, `eval.rs` | not counted | `regress.cal` 167 and 2229-2245 pass |
| 5 | `.` (last value) and member access | `lexer.rs`, `parser.rs` | 26 stop at `.` | check which of the two upstream uses first |
| 6 | `&= \|= <<= >>= %= //= ^=` | `lexer.rs`, `parser.rs` | not counted | behave as `calc help operator` |
| 7 | `mat`, `obj`, `read` | new language features | likely much of "cannot index", "size() requires a list" | design before coding |

Counts are the first error hit per case; fixing one can expose another in the same
case. Other large groups not yet diagnosed: "undefined variable" (286) and parse
errors (173 + 72 + 35).

## Open decisions

- **License:** `LICENSE` says MIT, `Cargo.toml` says LGPL-2.1. Settle this before
  publishing with the LGPL test files included.
- **"Full parity" wording** in `README.md` and `CLAUDE.md` holds for builtin names,
  not behaviour. Reword or keep.

## Behaviour changes not yet reviewed

- Functions no longer see their caller's local variables.
- `isdefined` reports functions (1 builtin, 2 user), no longer variables.
- Recursion errors after 512 calls; all binaries run on a larger stack.
- `appr` defaults to ties-to-even like `calc` (`appr(2.5,1)` was `3`, now `2`).
